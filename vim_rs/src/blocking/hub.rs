//! [`vim_rs::core::hub`](crate::core::hub) without `async`.
//!
//! ```no_run
//! # use std::time::Duration;
//! # use vim_rs::types::structs::ManagedObjectReference;
//! use vim_rs::blocking::hub::HubBuilder;
//!
//! # fn run(client: vim_rs::blocking::Client, task: ManagedObjectReference) -> vim_rs::core::Result<()> {
//! // In the background, usable from all threads:
//! let hub = HubBuilder::new(&client).run_in_threads()?;
//! let result = hub.wait_task(task.clone())?;
//! hub.shutdown();
//!
//! // Without a thread:
//! let mut hub = HubBuilder::new(&client).poller()?;
//! let result = hub.wait_task(task)?;
//! hub.shutdown()?;
//! # Ok(())
//! # }
//! ```

use std::thread::sleep;
use std::time::{Duration, Instant};

use vc_core::__private::wait;

use super::{Client, PropertyCollector};
use crate::core::error::Result;
use crate::core::hub;
use crate::core::pc_cache::Cache;
use crate::mo;
use crate::types::structs::{ManagedObjectReference, ObjectSpec};
use crate::types::vim_any::VimAny;

pub use crate::core::hub::{CacheId, HubStatus, Polled, TaskWatch};

/// Like [`crate::core::hub::HubBuilder`], for a blocking [`Client`].
#[must_use = "a builder does nothing until run_in_threads() or poller()"]
pub struct HubBuilder(hub::HubBuilder);

impl HubBuilder {
    /// Default settings. Nothing is sent before the hub has work.
    pub fn new(client: &Client) -> Self {
        Self(hub::HubBuilder::new(client.handle()))
    }

    /// See [`hub::HubBuilder::property_collector`].
    pub fn property_collector(self, collector: PropertyCollector) -> Self {
        let client = collector.client.handle();
        let collector = mo::PropertyCollector::new(client, &collector.mo_id);
        Self(self.0.property_collector(collector))
    }

    /// See [`hub::HubBuilder::max_wait`].
    pub fn max_wait(self, max_wait: Duration) -> Self {
        Self(self.0.max_wait(max_wait))
    }

    /// See [`hub::HubBuilder::idle_cleanup`].
    pub fn idle_cleanup(self, after: Duration) -> Self {
        Self(self.0.idle_cleanup(after))
    }

    /// See [`hub::HubBuilder::give_up_after`].
    pub fn give_up_after(self, outage: Duration) -> Self {
        Self(self.0.give_up_after(outage))
    }

    /// See [`hub::HubBuilder::cancel_wait_on_filter_change`].
    pub fn cancel_wait_on_filter_change(self, enabled: bool) -> Self {
        Self(self.0.cancel_wait_on_filter_change(enabled))
    }

    /// A hub that works in two threads of its own.
    ///
    /// Fails if the server has no `ViewManager`, or the threads can't be started. Sends no request.
    pub fn run_in_threads(self) -> Result<Hub> {
        self.0.run_in_threads().map(Hub)
    }

    /// See [`hub::HubBuilder::poller`].
    pub fn poller(self) -> Result<HubPoller> {
        self.0.poller().map(HubPoller)
    }
}

/// Like [`crate::core::hub::Hub`], but its methods block the thread.
///
/// Dropping the last handle ends the hub, and doesn't block. Its threads then clean up on the
/// server, if the program doesn't end first. To be sure, call [`Self::shutdown`].
#[derive(Clone)]
pub struct Hub(pub(super) hub::Hub);

impl Hub {
    /// The same as [`HubBuilder::new`].
    pub fn builder(client: &Client) -> HubBuilder {
        HubBuilder::new(client)
    }

    /// See [`hub::Hub::add_cache`].
    pub fn add_cache(
        &self,
        cache: Box<dyn Cache + Send + Sync>,
        objects: Vec<ObjectSpec>,
    ) -> Result<CacheId> {
        wait(self.0.add_cache(cache, objects))
    }

    /// See [`hub::Hub::add_container_cache`].
    pub fn add_container_cache(
        &self,
        cache: Box<dyn Cache + Send + Sync>,
        container: &ManagedObjectReference,
    ) -> Result<CacheId> {
        wait(self.0.add_container_cache(cache, container))
    }

    /// See [`hub::Hub::add_list_cache`].
    pub fn add_list_cache(
        &self,
        cache: Box<dyn Cache + Send + Sync>,
        objects: &[ManagedObjectReference],
    ) -> Result<CacheId> {
        wait(self.0.add_list_cache(cache, objects))
    }

    /// See [`hub::Hub::remove_cache`].
    pub fn remove_cache(&self, id: CacheId) -> Result<()> {
        wait(self.0.remove_cache(id))
    }

    /// See [`hub::Hub::wait_task`].
    pub fn wait_task(&self, task: ManagedObjectReference) -> Result<Option<VimAny>> {
        wait(self.0.wait_task(task))
    }

    /// See [`hub::Hub::shutdown`].
    pub fn shutdown(&self) {
        wait(self.0.shutdown())
    }

    /// See [`hub::Hub::ended`].
    pub fn ended(&self) -> Result<()> {
        wait(self.0.ended())
    }

    /// See [`hub::Hub::status`].
    pub fn status(&self) -> HubStatus {
        self.0.status()
    }

    /// See [`hub::Hub::changes`].
    pub fn changes(&self) -> HubChanges {
        HubChanges(self.0.changes())
    }
}

/// Like [`crate::core::hub::HubChanges`], but it blocks the thread.
pub struct HubChanges(hub::HubChanges);

impl HubChanges {
    /// See [`hub::HubChanges::next`].
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> HubStatus {
        wait(self.0.next())
    }
}

/// Like [`crate::core::hub::HubPoller`], but its calls block the thread.
pub struct HubPoller(hub::HubPoller);

impl HubPoller {
    /// See [`hub::HubPoller::add_cache`].
    pub fn add_cache(
        &mut self,
        cache: Box<dyn Cache + Send + Sync>,
        objects: Vec<ObjectSpec>,
    ) -> Result<CacheId> {
        wait(self.0.add_cache(cache, objects))
    }

    /// See [`hub::HubPoller::add_container_cache`].
    pub fn add_container_cache(
        &mut self,
        cache: Box<dyn Cache + Send + Sync>,
        container: &ManagedObjectReference,
    ) -> Result<CacheId> {
        wait(self.0.add_container_cache(cache, container))
    }

    /// See [`hub::HubPoller::add_list_cache`].
    pub fn add_list_cache(
        &mut self,
        cache: Box<dyn Cache + Send + Sync>,
        objects: &[ManagedObjectReference],
    ) -> Result<CacheId> {
        wait(self.0.add_list_cache(cache, objects))
    }

    /// See [`hub::HubPoller::remove_cache`].
    pub fn remove_cache(&mut self, id: CacheId) -> Result<()> {
        wait(self.0.remove_cache(id))
    }

    /// See [`hub::HubPoller::watch`].
    pub fn watch(&mut self, task: ManagedObjectReference) -> Result<TaskWatch> {
        wait(self.0.watch(task))
    }

    /// See [`hub::HubPoller::poll`].
    ///
    /// If there is nothing to do before some later time, for example while the server can't be
    /// reached, this sleeps, but not longer than `max_wait`. So it can be called in a loop. It
    /// returns at once if the hub is [`idle`](Polled::idle).
    pub fn poll(&mut self, max_wait: Duration) -> Result<Polled> {
        // `None`: beyond what `Instant` can hold
        let end = Instant::now().checked_add(max_wait);
        let polled = wait(self.0.poll(max_wait))?;
        if let Some(time) = polled.not_before {
            let time = end.map_or(time, |end| time.min(end));
            sleep(time.saturating_duration_since(Instant::now()));
        }
        Ok(polled)
    }

    /// Waits until a task ends, and returns its result. Caches are kept up to date meanwhile.
    pub fn wait_task(&mut self, task: ManagedObjectReference) -> Result<Option<VimAny>> {
        let mut watch = self.watch(task)?;
        loop {
            if let Some(result) = watch.take() {
                return result;
            }
            self.poll(Duration::from_secs(10))?;
        }
    }

    /// See [`hub::HubPoller::shutdown`].
    pub fn shutdown(self) -> Result<()> {
        wait(self.0.shutdown())
    }
}
