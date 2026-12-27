use std::future::poll_fn;
use std::task::Poll;
use std::time::{Duration, Instant};

use tokio::sync::oneshot;

use crate::core::client::{BoxFuture, Error as ClientError, VimClientHandle};
use crate::core::error::{Error, Result};
use crate::core::pc_cache::Cache;
use crate::types::structs::{ManagedObjectReference, ObjectSpec};
use crate::types::vim_any::VimAny;

use super::calls;
use super::state::{CacheTarget, CallId, Command, Config, HubCall, HubCore, HubValue};
use super::CacheId;

type Reply = std::result::Result<HubValue, ClientError>;

/// A hub without a thread or task of its own: it works while you call it.
///
/// Create it with [`HubBuilder::poller`](super::HubBuilder::poller).
///
/// Dropping one of its futures loses nothing: the next call goes on with the open requests. But
/// dropping the `HubPoller` itself leaves its objects on the server until the session ends. Call
/// [`Self::shutdown`] to remove them.
pub struct HubPoller {
    client: VimClientHandle,
    core: HubCore,
    open: Vec<Open>,
}

struct Open {
    id: CallId,
    is_wait: bool,
    reply: BoxFuture<'static, Reply>,
}

/// What [`HubPoller::poll`] did.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Polled {
    /// Nothing to do before this time, for example because the server can't be reached. `None`:
    /// poll again at once, or, if the hub is [`idle`](Self::idle), after adding work.
    pub not_before: Option<Instant>,
    /// No caches, no tasks, and nothing left on the server.
    pub idle: bool,
}

/// The result of a task. [`HubPoller::poll`] completes it.
///
/// Dropping it stops the watch. The task itself continues on the server.
#[must_use = "dropping it stops the watch"]
pub struct TaskWatch(Option<oneshot::Receiver<Result<Option<VimAny>>>>);

impl TaskWatch {
    /// The result, once. `None`: not finished yet, or already taken.
    pub fn take(&mut self) -> Option<Result<Option<VimAny>>> {
        use oneshot::error::TryRecvError;
        let result = match self.0.as_mut()?.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Closed) => Err(gone()),
        };
        self.0 = None;
        Some(result)
    }
}

fn gone() -> Error {
    Error::internal("The hub is gone".to_string())
}

impl HubPoller {
    pub(super) fn new(client: VimClientHandle, config: Config) -> Self {
        Self {
            client,
            core: HubCore::new(config),
            open: Vec::new(),
        }
    }

    /// Keeps `cache` up to date with these objects.
    ///
    /// Returns when the server has the filter. [`Self::poll`] brings the first objects. During an
    /// outage this fails at once and doesn't retry.
    pub async fn add_cache(
        &mut self,
        cache: Box<dyn Cache + Send + Sync>,
        objects: Vec<ObjectSpec>,
    ) -> Result<CacheId> {
        let target = CacheTarget::Objects(objects);
        self.add(cache, target).await
    }

    /// Like [`Self::add_cache`], for all objects of the cache's type in `container` and below.
    pub async fn add_container_cache(
        &mut self,
        cache: Box<dyn Cache + Send + Sync>,
        container: &ManagedObjectReference,
    ) -> Result<CacheId> {
        let target = CacheTarget::Container(container.clone());
        self.add(cache, target).await
    }

    async fn add(
        &mut self,
        cache: Box<dyn Cache + Send + Sync>,
        target: CacheTarget,
    ) -> Result<CacheId> {
        let (done, result) = oneshot::channel();
        self.core.command(Command::AddCache {
            cache,
            target,
            direct: true,
            done,
        });
        self.run(result).await
    }

    /// Stops updating a cache. Does nothing if the hub doesn't have it.
    ///
    /// After an error the cache is removed too, and the hub cleans up on the server later.
    pub async fn remove_cache(&mut self, id: CacheId) -> Result<()> {
        let (done, result) = oneshot::channel();
        self.core.command(Command::RemoveCache {
            id,
            direct: true,
            done,
        });
        self.run(result).await
    }

    /// Starts watching a task. [`Self::poll`] completes the watch.
    ///
    /// Call this soon after starting the task: the server forgets finished tasks after a while,
    /// and then the result is [`ErrorKind::TaskNotFound`](crate::core::ErrorKind::TaskNotFound).
    ///
    /// This fails if the hub can't watch the task. What concerns the task itself, like
    /// `TaskNotFound`, comes from the [`TaskWatch`].
    pub async fn watch(&mut self, task: ManagedObjectReference) -> Result<TaskWatch> {
        let (done, result) = oneshot::channel();
        let (added, is_added) = oneshot::channel();
        self.core.command(Command::WatchTask {
            task,
            added: Some(added),
            done,
        });
        self.run(is_added).await?;
        Ok(TaskWatch(Some(result)))
    }

    /// Sends what is due, then waits for updates, at most `max_wait`.
    ///
    /// `max_wait` is how long the *server* waits while nothing changes. It answers a change at
    /// once, so a long `max_wait` doesn't delay updates. If your HTTP client has a timeout, stay
    /// below it: otherwise every quiet wait looks like an outage. `max_wait` is rounded up to whole
    /// seconds. With zero, the server answers after one check.
    /// Returns early when there are updates, or nothing to wait for. See [`Polled`] for when to
    /// call it again.
    ///
    /// An error means that the hub has ended, for example with the session.
    pub async fn poll(&mut self, max_wait: Duration) -> Result<Polled> {
        let seconds = max_wait
            .as_secs()
            .saturating_add(u64::from(max_wait.subsec_nanos() > 0));
        self.core
            .set_max_wait(seconds.try_into().unwrap_or(i32::MAX));
        loop {
            // A result that didn't come with a wait, but for example from reading the task.
            if self.core.is_running() && self.core.take_task_ended() {
                return Ok(Polled {
                    not_before: None,
                    idle: self.core.is_idle(),
                });
            }
            self.start_calls(true);
            if let Some(ended) = self.core.ended() {
                return Err(ended.err().unwrap_or_else(gone));
            }
            let nothing_to_do = self.open.is_empty();
            // If the reply ends the hub, the next round cleans up and reports it.
            if nothing_to_do || (self.next_reply().await && self.core.is_running()) {
                self.core.take_task_ended();
                return Ok(Polled {
                    not_before: self.core.not_before(),
                    idle: self.core.is_idle(),
                });
            }
        }
    }

    /// Cancels an open wait, removes the hub's objects from the server, and ends.
    ///
    /// Everyone who still watches a task gets an error. The tasks themselves continue.
    pub async fn shutdown(mut self) -> Result<()> {
        self.core.command(Command::Shutdown);
        loop {
            self.start_calls(false);
            if let Some(ended) = self.core.ended() {
                return ended;
            }
            self.next_reply().await;
        }
    }

    /// Makes calls until a command is done. Doesn't start a wait.
    async fn run<T>(&mut self, mut result: oneshot::Receiver<Result<T>>) -> Result<T> {
        use oneshot::error::TryRecvError;
        loop {
            match result.try_recv() {
                Ok(result) => return result,
                Err(TryRecvError::Closed) => return Err(gone()),
                Err(TryRecvError::Empty) => {}
            }
            self.start_calls(false);
            if self.open.is_empty() {
                // Only if the command is done, or the core has a bug. Don't hang.
                return result.try_recv().unwrap_or_else(|_| Err(gone()));
            }
            self.next_reply().await;
        }
    }

    /// A wait starts only after all other calls, because it blocks the thread with ureq.
    fn start_calls(&mut self, allow_wait: bool) {
        loop {
            let allow_wait = allow_wait && self.open.is_empty();
            let Some((id, call)) = self.core.next_call(Instant::now(), allow_wait) else {
                return;
            };
            self.open.push(Open {
                id,
                is_wait: matches!(call, HubCall::Wait { .. }),
                reply: Box::pin(calls::make(self.client.clone(), call)),
            });
        }
    }

    /// Hands the next reply to the core. Returns whether it answers a wait.
    async fn next_reply(&mut self) -> bool {
        let open = &mut self.open;
        let (index, reply) = poll_fn(|cx| {
            for (index, call) in open.iter_mut().enumerate() {
                if let Poll::Ready(reply) = call.reply.as_mut().poll(cx) {
                    return Poll::Ready((index, reply));
                }
            }
            Poll::Pending
        })
        .await;
        let call = self.open.swap_remove(index);
        self.core.reply(call.id, Instant::now(), reply);
        call.is_wait
    }
}
