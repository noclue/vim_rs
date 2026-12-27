//! One place that waits for updates from the server, for any number of caches and tasks.
//!
//! The PropertyCollector answers a single long poll with the changes of everything that a session
//! watches. The hub keeps that poll going: it creates views and filters as you add work, survives
//! short outages, and cleans up on the server.
//!
//! [`HubPoller`] has no thread or task of its own. Your loop calls [`HubPoller::poll`], so it
//! runs on any HTTP stack and without an async runtime. `vim_rs::blocking::hub::HubPoller` is the
//! same without `async`.
//!
//! After an outage the server sends the updates that got lost again. The simulator `vcsim` can't do
//! that: there, changes during an outage are missing.
//!
//! ```no_run
//! # use std::sync::{Arc, RwLock};
//! # use std::time::Duration;
//! use vim_rs::core::hub::HubBuilder;
//! use vim_rs::core::pc_cache::{ObjectCache, ReadWriteCacheProxy};
//! use vim_rs::vim_updatable;
//!
//! vim_updatable!(
//!     struct Vm: VirtualMachine {
//!         name = "name",
//!     }
//! );
//!
//! # async fn run(client: Arc<vim_rs::core::Client>) -> vim_rs::core::Result<()> {
//! let vms = Arc::new(RwLock::new(ObjectCache::<Vm>::new()));
//! let mut hub = HubBuilder::new(client.clone()).poller()?;
//! let root = &client.service_content().root_folder;
//! hub.add_container_cache(Box::new(ReadWriteCacheProxy::new(vms.clone())), root).await?;
//! for _ in 0..10 {
//!     let polled = hub.poll(Duration::from_secs(10)).await?;
//!     println!("{} VMs", vms.read().unwrap().len());
//!     if let Some(time) = polled.not_before {
//!         // The server can't be reached. Sleep until then.
//!         # let _ = time;
//!     }
//! }
//! hub.shutdown().await?;
//! # Ok(())
//! # }
//! ```

mod calls;
mod poller;
mod state;

use std::time::Duration;

use crate::core::client::VimClientHandle;
use crate::core::error::{Error, Result};
use crate::mo::PropertyCollector;
use crate::types::enums::MoTypesEnum;
use crate::types::structs::ManagedObjectReference;

pub use poller::{HubPoller, Polled, TaskWatch};

/// A cache in a hub.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CacheId(u64);

/// Settings of a hub.
#[must_use = "a builder does nothing until poller()"]
pub struct HubBuilder {
    client: VimClientHandle,
    config: state::Config,
}

impl HubBuilder {
    pub fn new(client: VimClientHandle) -> Self {
        Self {
            client,
            config: state::Config {
                collector: None,
                max_wait_seconds: 10,
                idle_cleanup: Duration::from_secs(30),
                give_up_after: Duration::from_secs(300),
                cancel_wait_on_filter_change: false,
            },
        }
    }

    /// Use this collector instead of creating one. The hub never destroys it.
    ///
    /// Nobody else may wait for updates on it, because each update goes only to whoever asks
    /// first. That includes a [`CacheManager`](crate::core::pc_cache::CacheManager) on the
    /// session's default collector.
    pub fn property_collector(mut self, collector: PropertyCollector) -> Self {
        self.config.collector = Some(ManagedObjectReference {
            r#type: MoTypesEnum::PropertyCollector,
            value: collector.mo_id,
        });
        self
    }

    /// How long a hub without caches and tasks keeps its objects on the server. Default: 30
    /// seconds.
    ///
    /// Until then the next task needs one request instead of four. After that the hub still works,
    /// and creates them again. With a [`HubPoller`] this happens in [`HubPoller::poll`].
    pub fn idle_cleanup(mut self, after: Duration) -> Self {
        self.config.idle_cleanup = after;
        self
    }

    /// How long the server may be unreachable before the hub ends with an error. Default: 5
    /// minutes.
    ///
    /// Counted from the first failure, and every successful request starts it again. In between,
    /// the hub retries after 1, 2, 4, 8, 16, and then every 30 seconds. A lost session ends the
    /// hub at once.
    ///
    /// Stay well below 15 minutes: the server forgets finished tasks after a while.
    pub fn give_up_after(mut self, outage: Duration) -> Self {
        self.config.give_up_after = outage;
        self
    }

    /// For the simulator `vcsim`, which doesn't notice new filters while a wait is open: cancel
    /// the wait then. vCenter and ESXi don't need this. Default: `false`.
    pub fn cancel_wait_on_filter_change(mut self, enabled: bool) -> Self {
        self.config.cancel_wait_on_filter_change = enabled;
        self
    }

    /// A hub that works while you call [`HubPoller::poll`].
    ///
    /// Fails if the server has no `ViewManager`. Sends no request.
    pub fn poller(self) -> Result<HubPoller> {
        if self.client.service_content().view_manager.is_none() {
            return Err(Error::internal("ViewManager not available".to_string()));
        }
        Ok(HubPoller::new(self.client, self.config))
    }
}

#[cfg(test)]
mod tests;
