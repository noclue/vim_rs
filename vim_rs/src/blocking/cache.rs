use vc_core::__private::wait;

use super::{Client, PropertyCollector};
use crate::core::client;
use crate::core::error::Result;
use crate::core::pc_cache::{self, Cache};
use crate::mo;
use crate::types::structs::{ManagedObjectReference, ObjectSpec, PropertyFilterUpdate};

/// Like [`crate::core::pc_cache::CacheManager`], but its calls block the thread.
pub struct CacheManager(pc_cache::CacheManager);

impl CacheManager {
    /// See [`pc_cache::CacheManager::new`].
    pub fn new(client: &Client) -> Result<Self> {
        pc_cache::CacheManager::new(client.handle()).map(Self)
    }

    /// See [`pc_cache::CacheManager::new_with_property_collector`].
    pub fn new_with_property_collector(
        client: &Client,
        property_collector: PropertyCollector,
    ) -> Result<Self> {
        let property_collector = mo::PropertyCollector::new(
            property_collector.client.handle(),
            &property_collector.mo_id,
        );
        pc_cache::CacheManager::new_with_property_collector(client.handle(), property_collector)
            .map(Self)
    }

    /// See [`pc_cache::CacheManager::set_cancel_wait_on_filter_change`].
    pub fn set_cancel_wait_on_filter_change(&mut self, enabled: bool) {
        self.0.set_cancel_wait_on_filter_change(enabled);
    }

    /// See [`pc_cache::CacheManager::create_monitor`].
    pub fn create_monitor(&self) -> Result<Monitor> {
        self.0.create_monitor().map(Monitor)
    }

    /// See [`pc_cache::CacheManager::add_container_cache`].
    pub fn add_container_cache(
        &mut self,
        cache: Box<dyn Cache + Send + Sync>,
        container: &ManagedObjectReference,
    ) -> Result<ManagedObjectReference> {
        wait(self.0.add_container_cache(cache, container))
    }

    /// See [`pc_cache::CacheManager::add_list_cache`].
    pub fn add_list_cache(
        &mut self,
        cache: Box<dyn Cache + Send + Sync>,
        obj: &[ManagedObjectReference],
    ) -> Result<ManagedObjectReference> {
        wait(self.0.add_list_cache(cache, obj))
    }

    /// See [`pc_cache::CacheManager::add_cache`].
    pub fn add_cache(
        &mut self,
        cache: Box<dyn Cache + Send + Sync>,
        object_set: Vec<ObjectSpec>,
    ) -> Result<ManagedObjectReference> {
        wait(self.0.add_cache(cache, object_set))
    }

    /// See [`pc_cache::CacheManager::apply_updates`].
    pub fn apply_updates(&mut self, updates: Vec<PropertyFilterUpdate>) -> Result<()> {
        self.0.apply_updates(updates)
    }

    /// See [`pc_cache::CacheManager::remove_cache`].
    pub fn remove_cache(&mut self, filter: &ManagedObjectReference) -> Result<()> {
        wait(self.0.remove_cache(filter))
    }

    /// See [`pc_cache::CacheManager::destroy`].
    pub fn destroy(&mut self) -> Result<()> {
        wait(self.0.destroy())
    }
}

/// Like [`crate::core::pc_cache::Monitor`], but its calls block the thread.
pub struct Monitor(pc_cache::Monitor);

impl Monitor {
    /// See [`pc_cache::Monitor::cancel_wait`].
    ///
    /// [`Self::wait_updates`] borrows the monitor while it blocks. To cancel from another
    /// thread, call [`PropertyCollector::cancel_wait_for_updates`] on the same collector.
    pub fn cancel_wait(&self) -> client::Result<()> {
        wait(self.0.cancel_wait())
    }

    /// See [`pc_cache::Monitor::reset_version`].
    pub fn reset_version(&mut self) {
        self.0.reset_version();
    }

    /// See [`pc_cache::Monitor::wait_updates`]. Blocks the thread for up to `delay_s` seconds.
    pub fn wait_updates(&mut self, delay_s: i32) -> Result<Option<Vec<PropertyFilterUpdate>>> {
        wait(self.0.wait_updates(delay_s))
    }
}
