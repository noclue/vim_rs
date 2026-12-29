//! Task completion tracking for async vSphere operations.
//!
//! vSphere exposes many operations as `*_Task` methods that return a `Task` managed object
//! reference. The returned task transitions through states (`queued`/`running`) and eventually
//! reaches a terminal state (`success`/`error`/`cancelled`).
//!
//! [`TaskTracker`] waits for that. It runs on the [update hub](crate::core::hub): the first task
//! starts a wait for updates, further tasks join the same one, and it stops when the last task
//! has finished. Short network outages are retried.
//!
//! When the application is done, call [`TaskTracker::shutdown`] to stop waiters, then
//! [`crate::core::client::VimClient::close`] on the session. `TaskTracker` does not close the
//! client.
//!
//! ## Results and narrowing
//!
//! `TaskInfo.result` in the vSphere API is `Option<VimAny>`:
//! - `None` means “no return value”.
//! - `Some(VimAny::Value(..))` represents primitives / boxed arrays (`ValueElements`).
//! - `Some(VimAny::Object(..))` represents a data object behind `Box<dyn VimObjectTrait>`.
//!
//! This module intentionally exposes the **zero-JSON** API:
//! - [`TaskTracker::wait_any`] → `Result<Option<VimAny>>`
//!
//! For convenience, it also provides:
//! - [`TaskTracker::wait`] which uses `miniserde` to decode the result into a user type `T`.
//!   This is helpful for cases like `T = ()`, `T = ManagedObjectReference`, etc., but it is not
//!   a zero-allocation path.
//!
//! ## Memory behavior
//!
//! Tasks can contain large payloads in `info.result` / `info.error`. The result is handed over as
//! soon as the task has finished, and nothing of it is kept.
//!
//! ## Example
//!
//! ```ignore
//! let tracker = TaskTracker::new(client.clone());
//! let task_ref = vm.rename_task("new-name").await?;
//! let result = tracker.wait_any(task_ref).await?;
//! if let Some(any) = result {
//!     match any {
//!         VimAny::Value(v) => println!("primitive/boxed result: {v:?}"),
//!         VimAny::Object(o) => println!("object result type: {:?}", o.data_type()),
//!     }
//! }
//! ```

use std::future::{poll_fn, Future};
use std::pin::pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::Poll;

use tokio::sync::{oneshot, watch};

use crate::core::client::VimClientHandle;
use crate::core::error::{Error, Result};
use crate::core::hub::{Hub, HubBuilder, HubStatus};
use crate::core::pc_helpers::Queriable;
use crate::types::enums::TaskInfoStateEnum;
use crate::types::mini_helpers::from_value;
use crate::types::structs::{
    ManagedObjectReference, MethodFault, PropertyChange, PropertySpec, TaskInfo,
};
use crate::types::vim_any::VimAny;
use vim_macros::vim_updatable;

/// Tracks vSphere `Task` objects to completion using the PropertyCollector.
///
/// Create a `TaskTracker` once per `Client` and reuse it to wait on many `*_Task` operations.
/// Clones share everything.
///
/// If your application also keeps caches up to date, let both use one [`Hub`]:
/// [`TaskTracker::with_hub`].
#[derive(Clone)]
pub struct TaskTracker {
    source: Arc<Source>,
    /// Changes when this tracker is shut down.
    shutdown: Arc<watch::Sender<()>>,
}

enum Source {
    Own {
        client: VimClientHandle,
        start: fn(HubBuilder) -> Result<Hub>,
        /// Created by the first wait, also after a shutdown or an error.
        hub: Mutex<Option<Hub>>,
    },
    Shared(Hub),
}

impl TaskTracker {
    /// Create a new tracker. Its background work starts with the first wait call, in a tokio task.
    ///
    /// Between tasks it keeps its objects on the server for 30 seconds.
    pub fn new(client: VimClientHandle) -> Self {
        #[cfg(feature = "reqwest")]
        let start = HubBuilder::spawn;
        #[cfg(not(feature = "reqwest"))]
        let start = |_| {
            let text = "TaskTracker needs tokio, from the feature `reqwest`. Without it, use \
                        `vim_rs::blocking::TaskTracker` or `HubBuilder::poller`.";
            Err(Error::internal(text.to_string()))
        };
        Self::own(client, start)
    }

    /// For [`crate::blocking`].
    #[cfg(feature = "blocking")]
    pub(crate) fn in_threads(client: VimClientHandle) -> Self {
        Self::own(client, HubBuilder::run_in_threads)
    }

    fn own(client: VimClientHandle, start: fn(HubBuilder) -> Result<Hub>) -> Self {
        let hub = Mutex::new(None);
        Self::from_source(Source::Own { client, start, hub })
    }

    /// A tracker that uses this hub, and its long poll, together with others.
    pub fn with_hub(hub: &Hub) -> Self {
        Self::from_source(Source::Shared(hub.clone()))
    }

    fn from_source(source: Source) -> Self {
        Self {
            source: Arc::new(source),
            shutdown: Arc::new(watch::channel(()).0),
        }
    }

    fn hub(&self) -> Result<Hub> {
        let (client, start, hub) = match &*self.source {
            Source::Own { client, start, hub } => (client, start, hub),
            Source::Shared(hub) => return Ok(hub.clone()),
        };
        let mut hub = hub.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(hub) = &*hub {
            if !matches!(hub.status(), HubStatus::Ended(_)) {
                return Ok(hub.clone());
            }
        }
        let new = start(HubBuilder::new(client.clone()))?;
        *hub = Some(new.clone());
        Ok(new)
    }

    /// Stops all waits of this tracker with an error. The tasks themselves continue.
    ///
    /// If the tracker has its own hub, this also removes its objects from the server, and returns
    /// when that is done. That can take 20 seconds if the server doesn't answer, and about four
    /// minutes with `blocking::TaskTracker`, see
    /// [`Hub::shutdown`](crate::core::hub::Hub::shutdown). A hub from [`Self::with_hub`] goes on.
    ///
    /// After shutdown, new `wait_any` calls start again.
    ///
    /// This does not log out of vSphere. After waiters are stopped, call
    /// [`crate::core::client::VimClient::close`] on the client.
    pub async fn shutdown(&self) {
        self.shutdown.send_replace(());
        let own = match &*self.source {
            Source::Own { hub, .. } => hub.lock().unwrap_or_else(PoisonError::into_inner).take(),
            Source::Shared(_) => None,
        };
        if let Some(hub) = own {
            hub.shutdown().await;
        }
    }

    /// Wait for a task and return its result as a `VimAny`. This is the most efficient way to get
    /// the result of a task with only one conversion from JSON to VimAny.
    ///
    /// - `Ok(None)` means the task succeeded but did not return a value.
    /// - `Ok(Some(VimAny::Value(..)))` is a primitive/boxed-array result.
    /// - `Ok(Some(VimAny::Object(..)))` is a data-object result behind `Box<dyn VimObjectTrait>`.
    ///
    /// Several callers can wait for the same task, and each gets the result. The first one gets
    /// the original, the others get a copy made through JSON.
    ///
    /// Call this soon after starting the task. vCenter removes finished tasks after a while, and
    /// then this fails with [`ErrorKind::TaskNotFound`](crate::core::error::ErrorKind::TaskNotFound),
    /// which doesn't say whether the task succeeded.
    ///
    /// While the server can't be reached, this keeps waiting, for up to 5 minutes. Then it fails
    /// with the network error.
    ///
    /// Dropping the returned future stops the wait. The task itself continues on the server.
    pub async fn wait_any(&self, task: ManagedObjectReference) -> Result<Option<VimAny>> {
        let mut shutdown = self.shutdown.subscribe();
        let hub = self.hub()?;
        let mut result = pin!(hub.wait_task(task));
        let mut stopped = pin!(shutdown.changed());
        poll_fn(|cx| {
            if let Poll::Ready(result) = result.as_mut().poll(cx) {
                return Poll::Ready(result);
            }
            stopped.as_mut().poll(cx).map(|_| {
                let text = "TaskTracker shutdown requested";
                Err(Error::internal(text.to_string()))
            })
        })
        .await
    }

    /// Convenience: wait for a task and deserialize its result into `T` via `miniserde`.
    ///
    /// This is useful when you know the expected result type (e.g. `()` for tasks that return no
    /// value), but it is not a zero-allocation path. Prefer [`TaskTracker::wait_any`] if you want
    /// to avoid JSON conversion and handle `VimAny` directly.
    pub async fn wait<T: miniserde::Deserialize + 'static>(
        &self,
        task: ManagedObjectReference,
    ) -> Result<T> {
        let val_opt = self.wait_value(task).await?;

        match val_opt {
            Some(val) => {
                let result: T = from_value(&val)?;
                Ok(result)
            }
            None => {
                let result: T = miniserde::json::from_str("null").map_err(|_| {
                    Error::internal("Failed to deserialize null into target type".to_string())
                })?;
                Ok(result)
            }
        }
    }

    async fn wait_value(
        &self,
        task: ManagedObjectReference,
    ) -> Result<Option<miniserde::json::Value>> {
        let any_opt = self.wait_any(task).await?;
        match any_opt {
            None => Ok(None),
            Some(any) => {
                let json_str = miniserde::json::to_string(&any);
                let val: miniserde::json::Value =
                    miniserde::json::from_str(&json_str).map_err(|_| {
                        Error::internal("Failed to roundtrip VimAny to json::Value".to_string())
                    })?;
                Ok(Some(val))
            }
        }
    }
}

type Waiter = oneshot::Sender<Result<Option<VimAny>>>;

/// Gives the original result to the first waiter and copies to the others.
pub(crate) fn deliver(mut waiters: Vec<Waiter>, result: Result<Option<VimAny>>) {
    waiters.retain(|tx| !tx.is_closed());
    let mut waiters = waiters.into_iter();
    let Some(first) = waiters.next() else {
        return;
    };
    for tx in waiters {
        let copy = match &result {
            Ok(None) => Ok(None),
            Ok(Some(any)) => copy_any(any).map(Some),
            Err(e) => Err(e.clone()),
        };
        let _ = tx.send(copy);
    }
    let _ = first.send(result);
}

/// `VimAny` isn't `Clone`, so copy it through JSON.
fn copy_any(any: &VimAny) -> Result<VimAny> {
    miniserde::json::from_str(&miniserde::json::to_string(any))
        .map_err(|_| Error::internal("Failed to copy the task result".to_string()))
}

/// The object that a `ManagedObjectNotFound` fault is about.
pub(crate) fn fault_object(fault: &MethodFault) -> Option<ManagedObjectReference> {
    from_value(fault.extra_fields_.get("obj")?).ok()
}

pub(crate) fn task_prop_spec() -> PropertySpec {
    TaskUpdate::prop_spec()
}

/// The value of the property `info`.
pub(crate) fn task_info(info: PropertyChange) -> Result<TaskInfo> {
    match info.val {
        Some(VimAny::Object(object)) => object
            .as_any_box()
            .downcast::<TaskInfo>()
            .map(|info| *info)
            .map_err(|_| Error::internal("The task info has an unexpected type".to_string())),
        _ => Err(Error::missing_required_field("info".to_string())),
    }
}

/// The result of a finished task. `None` while it is queued or running.
///
/// `cancelled` alone means only that someone asked for it: the task can still succeed.
pub(crate) fn task_result(info: TaskInfo) -> Option<Result<Option<VimAny>>> {
    match info.state {
        TaskInfoStateEnum::Success => Some(Ok(info.result)),
        TaskInfoStateEnum::Error if info.cancelled => Some(Err(Error::task_cancelled())),
        TaskInfoStateEnum::Error => Some(Err(match info.error {
            Some(error) => Error::task_failed(error),
            None => Error::internal("Task failed but no error detail returned".to_string()),
        })),
        _ => None,
    }
}

// Define TaskUpdate using vim_updatable!
vim_updatable!(
    struct TaskUpdate: Task {
        info = "info",
    }
);

#[cfg(all(test, feature = "xml"))]
mod soap_tests {
    use super::*;

    #[test]
    fn not_found_fault_names_its_object() {
        for (kind, id) in [("Task", "task-1"), ("ListView", "view-1")] {
            let xml = format!(
                r#"<fault xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:type="ManagedObjectNotFound"><obj type="{kind}">{id}</obj></fault>"#
            );
            let fault: MethodFault = crate::xml::de::from_xml(&xml).unwrap();
            let object = fault_object(&fault).unwrap();
            assert_eq!((object.r#type.as_str(), object.value.as_str()), (kind, id));
        }
    }
}
