use vc_core::__private::wait;

use super::{hub::Hub, Client};
use crate::core::error::Result;
use crate::core::tasks;
use crate::types::structs::ManagedObjectReference;
use crate::types::vim_any::VimAny;

/// Like [`crate::core::tasks::TaskTracker`], but its methods block the thread.
///
/// The background work runs in two threads, which start with the first wait. Clones share
/// everything, so several threads can wait at the same time.
#[derive(Clone)]
pub struct TaskTracker(tasks::TaskTracker);

impl TaskTracker {
    /// See [`tasks::TaskTracker::new`].
    pub fn new(client: &Client) -> Self {
        Self(tasks::TaskTracker::in_threads(client.handle()))
    }

    /// See [`tasks::TaskTracker::with_hub`].
    pub fn with_hub(hub: &Hub) -> Self {
        Self(tasks::TaskTracker::with_hub(&hub.0))
    }

    /// See [`tasks::TaskTracker::wait_any`].
    pub fn wait_any(&self, task: ManagedObjectReference) -> Result<Option<VimAny>> {
        wait(self.0.wait_any(task))
    }

    /// See [`tasks::TaskTracker::wait`].
    pub fn wait<T: miniserde::Deserialize + 'static>(
        &self,
        task: ManagedObjectReference,
    ) -> Result<T> {
        wait(self.0.wait(task))
    }

    /// See [`tasks::TaskTracker::shutdown`].
    pub fn shutdown(&self) {
        wait(self.0.shutdown())
    }
}
