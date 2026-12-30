//! Hubs that work in the background, and their handle.

// `TaskTracker` needs the handle, but without these features nothing can create one.
#![cfg_attr(
    not(any(feature = "reqwest", feature = "blocking")),
    allow(dead_code, unused_imports)
)]

use std::sync::Arc;
use std::time::{Duration, Instant};

use log::warn;
use tokio::sync::{oneshot, watch};

use crate::core::client::VimClientHandle;
use crate::core::error::{Error, Result};
use crate::core::pc_cache::Cache;
use crate::types::structs::{ManagedObjectReference, ObjectSpec};
use crate::types::vim_any::VimAny;

use super::state::{CacheTarget, Command, Config, HubCore};
use super::{gone, CacheId, HubBuilder};

/// A hub that works in the background, for any number of caches and tasks.
///
/// Create it with `Hub::builder(client).spawn()`. This is a handle: clones
/// belong to the same hub.
///
/// Dropping the last handle ends the hub. That never blocks, and the hub then removes its objects
/// from the server in the background, if there is time. To be sure, call [`Self::shutdown`], and
/// only then close the client.
///
/// A cache listener runs inside the hub. It must not wait for a method of the same hub.
#[derive(Clone)]
pub struct Hub(Arc<Handle>);

struct Handle {
    /// The command is dropped if the hub is gone.
    send: Box<dyn Fn(Command) + Send + Sync>,
    news: watch::Receiver<News>,
}

impl Drop for Handle {
    fn drop(&mut self) {
        (self.send)(Command::Shutdown);
    }
}

#[derive(Clone, PartialEq)]
struct Seen {
    updates: u64,
    failing_since: Option<Instant>,
    failure: Option<String>,
}

struct News {
    seen: Seen,
    status: HubStatus,
}

/// How a hub is doing. See [`Hub::status`].
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum HubStatus {
    /// The caches are up to date, or on their way there.
    Working,
    /// The server can't be reached, so the caches may be out of date. The hub keeps trying.
    Retrying {
        /// The first failure.
        since: Instant,
        /// The latest one.
        error: Error,
    },
    /// `Ok` after a shutdown. The caches get no more updates.
    Ended(Result<()>),
}

/// Tells when a hub has news. See [`Hub::changes`].
///
/// It doesn't keep the hub alive.
pub struct HubChanges(watch::Receiver<News>);

impl HubChanges {
    /// Waits until the hub has applied updates to a cache, or its status has changed. A cache that
    /// turns out to be empty counts too, once.
    ///
    /// The server sends changes in batches, and one batch is one change here. Changes that you
    /// haven't asked for in time count as one, so a slow reader doesn't fall behind. The first
    /// call returns at once if there were changes before.
    ///
    /// After the end of the hub it returns [`HubStatus::Ended`] each time.
    pub async fn next(&mut self) -> HubStatus {
        let _ = self.0.changed().await;
        let status = self.0.borrow_and_update().status.clone();
        ended_if_gone(&self.0, status)
    }
}

/// If the hub has panicked, or its runtime has stopped, nobody has set the last status.
fn ended_if_gone(news: &watch::Receiver<News>, status: HubStatus) -> HubStatus {
    match status {
        HubStatus::Ended(_) => status,
        _ if news.has_changed().is_err() => HubStatus::Ended(Err(gone())),
        _ => status,
    }
}

impl Hub {
    fn new(send: impl Fn(Command) + Send + Sync + 'static) -> (Self, Reporter) {
        let seen = Seen {
            updates: 0,
            failing_since: None,
            failure: None,
        };
        let status = HubStatus::Working;
        let (sender, news) = watch::channel(News { seen, status });
        let send = Box::new(send);
        (Self(Arc::new(Handle { send, news })), Reporter(sender))
    }

    /// The same as [`HubBuilder::new`].
    pub fn builder(client: VimClientHandle) -> HubBuilder {
        HubBuilder::new(client)
    }

    /// Keeps `cache` up to date with these objects.
    ///
    /// Returns when the server has the filter. The first objects follow in the background. If the
    /// server can't be reached, this waits until the hub succeeds or gives up.
    ///
    /// Dropping the future removes the cache again.
    pub async fn add_cache(
        &self,
        cache: Box<dyn Cache + Send + Sync>,
        objects: Vec<ObjectSpec>,
    ) -> Result<CacheId> {
        self.add(cache, CacheTarget::Objects(objects)).await
    }

    /// Like [`Self::add_cache`], for all objects of the cache's type in `container` and below.
    pub async fn add_container_cache(
        &self,
        cache: Box<dyn Cache + Send + Sync>,
        container: &ManagedObjectReference,
    ) -> Result<CacheId> {
        let target = CacheTarget::Container(container.clone());
        self.add(cache, target).await
    }

    /// Like [`Self::add_cache`], for exactly these objects.
    pub async fn add_list_cache(
        &self,
        cache: Box<dyn Cache + Send + Sync>,
        objects: &[ManagedObjectReference],
    ) -> Result<CacheId> {
        let target = CacheTarget::List(objects.to_vec());
        self.add(cache, target).await
    }

    async fn add(
        &self,
        cache: Box<dyn Cache + Send + Sync>,
        target: CacheTarget,
    ) -> Result<CacheId> {
        let (done, result) = oneshot::channel();
        (self.0.send)(Command::AddCache {
            cache,
            target,
            direct: false,
            done,
        });
        let mut added = Added { hub: self, result };
        let result = (&mut added.result).await;
        self.answer(result)
    }

    /// Stops updating a cache. Does nothing if the hub doesn't have it.
    ///
    /// The cache gets no more updates once this returns.
    pub async fn remove_cache(&self, id: CacheId) -> Result<()> {
        let direct = false;
        self.ask(|done| Command::RemoveCache { id, direct, done })
            .await
    }

    /// Waits until a task ends, and returns its result.
    ///
    /// Several callers can wait for the same task. Call this soon after starting it: the server
    /// forgets finished tasks after a while, and then this fails with
    /// [`ErrorKind::TaskNotFound`](crate::core::ErrorKind::TaskNotFound).
    ///
    /// Dropping the future stops the wait. The task itself continues on the server.
    pub async fn wait_task(&self, task: ManagedObjectReference) -> Result<Option<VimAny>> {
        let added = None;
        self.ask(|done| Command::WatchTask { task, added, done })
            .await
    }

    async fn ask<T>(
        &self,
        command: impl FnOnce(oneshot::Sender<Result<T>>) -> Command,
    ) -> Result<T> {
        let (done, result) = oneshot::channel();
        (self.0.send)(command(done));
        self.answer(result.await)
    }

    fn answer<T>(
        &self,
        result: std::result::Result<Result<T>, oneshot::error::RecvError>,
    ) -> Result<T> {
        match result {
            Ok(result) => result,
            // The hub had ended before it got the command.
            Err(_) => Err(match self.status() {
                HubStatus::Ended(Err(error)) => error,
                HubStatus::Ended(Ok(())) => super::state::shutdown_requested(),
                _ => gone(),
            }),
        }
    }

    /// Ends the hub, and removes its objects from the server.
    ///
    /// Everyone who waits for a task or a cache gets an error at once. The tasks themselves
    /// continue. This returns when the cleanup is done, at most 10 seconds after an open wait has
    /// reached its [`max_wait`](super::HubBuilder::max_wait).
    ///
    /// A hub that runs in threads can take longer if the server goes silent. Its thread makes one
    /// request at a time and does nothing else meanwhile, and a request fails only after two
    /// minutes. So waiters can get their error up to two minutes late, and this can take about
    /// four minutes. Other calls to the hub are delayed in the same way.
    ///
    /// Dropping the future doesn't stop the shutdown.
    pub async fn shutdown(&self) {
        (self.0.send)(Command::Shutdown);
        let _ = self.ended().await;
    }

    /// Returns when the hub has ended: `Ok` after a shutdown, otherwise the reason.
    pub async fn ended(&self) -> Result<()> {
        let mut changes = self.changes();
        loop {
            if let HubStatus::Ended(result) = self.status() {
                return result;
            }
            changes.next().await;
        }
    }

    /// How the hub is doing now.
    pub fn status(&self) -> HubStatus {
        let status = self.0.news.borrow().status.clone();
        ended_if_gone(&self.0.news, status)
    }

    /// Tells when caches have changed, for example to draw a screen again.
    pub fn changes(&self) -> HubChanges {
        HubChanges(self.0.news.clone())
    }
}

/// Waits for the ID of a new cache. If the caller gives up when the hub has already sent it, nobody
/// else knows the ID, so this removes the cache.
struct Added<'a> {
    hub: &'a Hub,
    result: oneshot::Receiver<Result<CacheId>>,
}

impl Drop for Added<'_> {
    fn drop(&mut self) {
        // From now on the hub notices by itself.
        self.result.close();
        if let Ok(Ok(id)) = self.result.try_recv() {
            let (done, _) = oneshot::channel();
            let direct = false;
            (self.hub.0.send)(Command::RemoveCache { id, direct, done });
        }
    }
}

/// The runner's side of [`Hub::status`] and [`Hub::changes`].
struct Reporter(watch::Sender<News>);

impl Reporter {
    /// Returns whether the hub has ended.
    fn report(&self, core: &HubCore) -> bool {
        let ended = core.ended();
        if !core.is_running() && ended.is_none() {
            // Cleaning up. The last status stands until the end.
            return false;
        }
        let failing = core.failing();
        let seen = Seen {
            updates: core.updates(),
            failing_since: failing.map(|(since, _)| *since),
            failure: failing.map(|(_, error)| error.to_string()),
        };
        let has_ended = ended.is_some();
        self.0.send_if_modified(|news| {
            if news.seen == seen && !has_ended {
                return false;
            }
            news.status = match (ended, failing) {
                (Some(result), _) => HubStatus::Ended(result),
                (None, Some((since, error))) => HubStatus::Retrying {
                    since: *since,
                    error: error.clone(),
                },
                (None, None) => HubStatus::Working,
            };
            news.seen = seen;
            true
        });
        has_ended
    }
}

/// How long a runner waits for the open calls after the end.
struct Closing {
    limit: Duration,
    until: Option<Instant>,
}

impl Closing {
    fn new(config: &Config) -> Self {
        let wait = u64::try_from(config.max_wait_seconds).unwrap_or(0);
        Self {
            limit: Duration::from_secs(wait) + config.closing_time,
            until: None,
        }
    }

    /// Starts the time when the hub begins to clean up, and ends the hub when it is over.
    fn check(&mut self, core: &mut HubCore) {
        if core.is_running() || core.ended().is_some() {
            return;
        }
        let now = Instant::now();
        if self.until.is_none() {
            self.until = now.checked_add(self.limit);
        }
        if self.until.is_some_and(|until| until <= now) {
            warn!("The hub ends without an answer to its last requests");
            core.abandon();
        }
    }

    /// When to look at the core again if nothing happens.
    fn wake(&self, core: &HubCore) -> Option<Instant> {
        self.until.or_else(|| core.deadline())
    }
}

#[cfg(feature = "reqwest")]
impl Hub {
    pub(super) fn spawn(client: VimClientHandle, config: Config) -> Result<Self> {
        let runtime = tokio::runtime::Handle::try_current()
            .map_err(|_| Error::internal("The hub needs a tokio runtime to run in".to_string()))?;
        let (sender, commands) = tokio::sync::mpsc::unbounded_channel();
        let (hub, reporter) = Self::new(move |command| drop(sender.send(command)));
        runtime.spawn(run(client, config, commands, reporter));
        Ok(hub)
    }
}

#[cfg(feature = "reqwest")]
async fn run(
    client: VimClientHandle,
    config: Config,
    mut commands: tokio::sync::mpsc::UnboundedReceiver<Command>,
    reporter: Reporter,
) {
    let mut closing = Closing::new(&config);
    let mut core = HubCore::new(config);
    let mut open = super::calls::Calls::new(client);
    loop {
        closing.check(&mut core);
        while let Some((id, call)) = core.next_call(Instant::now(), true) {
            open.start(id, call);
        }
        if reporter.report(&core) {
            return;
        }
        let wake = closing.wake(&core);
        let timer = async {
            match wake {
                Some(at) => tokio::time::sleep_until(at.into()).await,
                None => std::future::pending().await,
            }
        };
        let has_calls = !open.is_empty();
        tokio::select! {
            // The last handle sends a shutdown before it goes.
            Some(command) = commands.recv() => core.command(command),
            (id, _, reply) = open.next(), if has_calls => core.reply(id, Instant::now(), reply),
            () = timer => {}
        }
    }
}

#[cfg(feature = "blocking")]
mod threads {
    use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
    use std::thread;

    use vc_core::__private::wait;

    use super::super::calls::{make, Reply};
    use super::super::state::{CallId, HubCall};
    use super::*;

    enum Message {
        Command(Command),
        /// To a wait
        Reply(CallId, Reply),
    }

    impl Hub {
        /// One thread decides and makes the short calls. The other one makes the waits, which
        /// block it.
        pub(in crate::core::hub) fn run_in_threads(
            client: VimClientHandle,
            config: Config,
        ) -> Result<Self> {
            let (sender, messages) = channel();
            let (waits, open_waits) = channel::<(CallId, HubCall)>();
            let replies = sender.clone();
            let (hub, reporter) =
                Self::new(move |command| drop(sender.send(Message::Command(command))));

            let wait_client = client.clone();
            start("vim_rs hub wait", move || {
                for (id, call) in open_waits {
                    let reply = wait(make(wait_client.clone(), call));
                    if replies.send(Message::Reply(id, reply)).is_err() {
                        return;
                    }
                }
            })?;
            start("vim_rs hub", move || {
                run(client, config, messages, waits, reporter);
            })?;
            Ok(hub)
        }
    }

    fn start(name: &str, work: impl FnOnce() + Send + 'static) -> Result<()> {
        let thread = thread::Builder::new().name(name.to_string()).spawn(work);
        thread
            .map(drop)
            .map_err(|e| Error::internal(format!("Can't start a thread for the hub: {e}")))
    }

    fn run(
        client: VimClientHandle,
        config: Config,
        messages: Receiver<Message>,
        waits: Sender<(CallId, HubCall)>,
        reporter: Reporter,
    ) {
        let mut closing = Closing::new(&config);
        let mut core = HubCore::new(config);
        let handle = |core: &mut HubCore, message| match message {
            Message::Command(command) => core.command(command),
            Message::Reply(id, reply) => core.reply(id, Instant::now(), reply),
        };
        loop {
            // First what has arrived, so that a shutdown doesn't wait behind other work.
            while let Ok(message) = messages.try_recv() {
                handle(&mut core, message);
            }
            closing.check(&mut core);
            let next = core.next_call(Instant::now(), true);
            if reporter.report(&core) {
                return;
            }
            match next {
                Some((id, call @ HubCall::Wait { .. })) => {
                    // Fails only if that thread has panicked, and then we hang until a shutdown.
                    let _ = waits.send((id, call));
                    continue;
                }
                Some((id, call)) => {
                    let reply = wait(make(client.clone(), call));
                    core.reply(id, Instant::now(), reply);
                    continue;
                }
                None => {}
            }
            let message = match closing.wake(&core) {
                Some(at) => {
                    let time = at.saturating_duration_since(Instant::now());
                    messages.recv_timeout(time)
                }
                None => messages.recv().map_err(RecvTimeoutError::from),
            };
            match message {
                Ok(message) => handle(&mut core, message),
                Err(RecvTimeoutError::Timeout) => {}
                // The last handle has sent a shutdown, so there is nothing left to come.
                Err(RecvTimeoutError::Disconnected) => core.abandon(),
            }
        }
    }
}

#[cfg(all(test, any(feature = "reqwest", feature = "blocking")))]
mod tests {
    use bytes::Bytes;

    use std::future::Future;

    use super::*;
    use crate::core::client::{self, BoxFuture, PropertyValue, Transport, VimClient};
    use crate::types::structs::ServiceContent;

    /// Every call that removes something takes `SLOW`. Each wait fails.
    struct SlowServer(ServiceContent);

    const SLOW: Duration = Duration::from_millis(300);
    const CONTENT: &str = r#"{"_typeName":"ServiceContent",
        "rootFolder":{"_typeName":"ManagedObjectReference","type":"Folder","value":"root"},
        "propertyCollector":{"_typeName":"ManagedObjectReference","type":"PropertyCollector","value":"default"},
        "viewManager":{"_typeName":"ManagedObjectReference","type":"ViewManager","value":"vmgr"},
        "about":{"_typeName":"AboutInfo","name":"n","fullName":"f","vendor":"v","version":"8","build":"b",
            "osType":"o","productLineId":"p","apiType":"VirtualCenter","apiVersion":"8"}}"#;

    type Params<'a> = Option<&'a (dyn miniserde::Serialize + Send + Sync)>;

    impl VimClient for SlowServer {
        fn service_content(&self) -> &ServiceContent {
            &self.0
        }

        fn transport(&self) -> Transport {
            Transport::Json
        }

        fn api_release(&self) -> String {
            "8".into()
        }

        fn invoke<'a>(
            &'a self,
            _: &'a str,
            _: &'a str,
            _: &'a str,
            method: &'a str,
            _: Params<'a>,
        ) -> BoxFuture<'a, client::Result<Bytes>> {
            let kind = match method {
                "CreatePropertyCollector" => "PropertyCollector",
                "CreateListView" => "ListView",
                _ => "PropertyFilter",
            };
            let object = format!(
                r#"{{"_typeName":"ManagedObjectReference","type":"{kind}","value":"{kind}"}}"#
            );
            Box::pin(async { Ok(Bytes::from(object)) })
        }

        fn invoke_optional<'a>(
            &'a self,
            _: &'a str,
            _: &'a str,
            _: &'a str,
            method: &'a str,
            _: Params<'a>,
        ) -> BoxFuture<'a, client::Result<Option<Bytes>>> {
            Box::pin(async move {
                if method == "WaitForUpdatesEx" {
                    let kind = vc_core::TransportErrorKind::Connect;
                    return Err(vc_core::TransportError::new(kind, false, "refused").into());
                }
                Ok(None)
            })
        }

        fn invoke_void<'a>(
            &'a self,
            _: &'a str,
            _: &'a str,
            _: &'a str,
            _: &'a str,
            _: Params<'a>,
        ) -> BoxFuture<'a, client::Result<()>> {
            Box::pin(async {
                std::thread::sleep(SLOW);
                Ok(())
            })
        }

        fn fetch_property_raw<'a>(
            &'a self,
            _: &'a str,
            _: &'a str,
            _: &'a str,
            _: &'a str,
        ) -> BoxFuture<'a, client::Result<Option<PropertyValue>>> {
            Box::pin(async { Ok(None) })
        }
    }

    fn setup() -> (VimClientHandle, Config) {
        let content = miniserde::json::from_str(CONTENT).unwrap();
        let config = Config {
            collector: None,
            max_wait_seconds: 0,
            idle_cleanup: SLOW,
            give_up_after: Duration::from_secs(60),
            closing_time: SLOW / 2,
            for_vcsim: false,
        };
        (Arc::new(SlowServer(content)), config)
    }

    /// There are three objects to remove, but time for only one.
    async fn a_slow_shutdown(hub: Hub) {
        let task = ManagedObjectReference {
            r#type: crate::types::enums::MoTypesEnum::Task,
            value: "t".into(),
        };
        let mut changes = hub.changes();
        let mut task = Box::pin(hub.wait_task(task));
        let mut change = Box::pin(changes.next());
        let status = std::future::poll_fn(|cx| {
            let _ = task.as_mut().poll(cx);
            change.as_mut().poll(cx)
        });
        let status = status.await;
        drop(change);
        assert!(matches!(status, HubStatus::Retrying { .. }), "{status:?}");

        let started = Instant::now();
        (hub.0.send)(Command::Shutdown);
        // It never says that it works again.
        let status = changes.next().await;
        assert!(matches!(status, HubStatus::Ended(Ok(()))), "{status:?}");
        let took = started.elapsed();
        assert!(took < SLOW * 2, "{took:?}");
    }

    #[cfg(feature = "blocking")]
    #[test]
    fn a_slow_shutdown_in_threads() {
        let (client, config) = setup();
        let hub = Hub::run_in_threads(client, config).unwrap();
        vc_core::__private::wait(a_slow_shutdown(hub));
    }

    #[cfg(feature = "reqwest")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_slow_shutdown_on_tokio() {
        let (client, config) = setup();
        a_slow_shutdown(Hub::spawn(client, config).unwrap()).await;
    }
}
