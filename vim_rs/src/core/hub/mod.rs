//! One place that waits for updates from the server, for any number of caches and tasks.
//!
//! The PropertyCollector answers a single long poll with the changes of everything that a session
//! watches. The hub keeps that poll going: it creates views and filters as you add work, survives
//! short outages, and cleans up on the server.
//!
//! There are three ways to run it:
//!
//! | | Runs in | Needs |
//! |---|---|---|
//! | `HubBuilder::spawn` | a tokio task | the feature `reqwest` |
//! | `HubBuilder::run_in_threads` in `vim_rs::blocking::hub` | two threads | the feature `blocking` or `ureq` |
//! | [`HubBuilder::poller`] | your own loop | nothing, and any HTTP stack |
//!
//! The first two give you a `Hub`: a handle that you can clone and use from everywhere.
//! [`HubPoller`] has no thread or task of its own and works while you call it.
//! `vim_rs::blocking::hub::HubPoller` is the same without `async`.
//!
//! After an outage the server sends the updates that got lost again. The simulator `vcsim` can't do
//! that, and needs [`HubBuilder::for_vcsim`].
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
mod runner;
mod state;

use std::time::Duration;

use crate::core::client::VimClientHandle;
use crate::core::error::{Error, Result};
use crate::mo::PropertyCollector;
use crate::types::enums::MoTypesEnum;
use crate::types::structs::ManagedObjectReference;

pub use poller::{HubPoller, Polled, TaskWatch};
pub use runner::{Hub, HubChanges, HubStatus};

/// A cache in a hub.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CacheId(u64);

/// Settings of a hub.
#[must_use = "a builder does nothing until spawn() or poller()"]
pub struct HubBuilder {
    client: VimClientHandle,
    config: state::Config,
}

impl HubBuilder {
    /// Default settings. Nothing is sent before the hub has work.
    pub fn new(client: VimClientHandle) -> Self {
        Self {
            client,
            config: state::Config {
                collector: None,
                max_wait_seconds: 10,
                idle_cleanup: Duration::from_secs(30),
                give_up_after: Duration::from_secs(300),
                closing_time: Duration::from_secs(10),
                for_vcsim: false,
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

    /// How long the *server* holds a request open while nothing changes. It answers a change at
    /// once, so a longer time doesn't delay updates, it only means fewer empty answers. Rounded up
    /// to whole seconds, at least one. Default: 10 seconds.
    ///
    /// Not for [`Self::poller`]: there, [`HubPoller::poll`] says how long.
    pub fn max_wait(mut self, max_wait: Duration) -> Self {
        self.config.max_wait_seconds = whole_seconds(max_wait).max(1);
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

    /// Only for the simulator `vcsim`. Default: `false`.
    ///
    /// `vcsim` doesn't notice new filters while a wait is open, so this cancels the wait then. It
    /// also doesn't repeat updates that got lost, so after an outage the hub replaces its property
    /// collector. It can't do that with a supplied [`Self::property_collector`]: there, changes
    /// during an outage are missing.
    ///
    /// Without this, a cache that is added later stays empty on `vcsim`, and
    /// [`Cache::on_synced`](crate::core::pc_cache::Cache::on_synced) is called all the same.
    ///
    /// Don't use it with vCenter and ESXi. They don't need it (tested with 8.0.3), and objects that
    /// were removed from the inventory could stay in the caches. The program `vcsim` can be told
    /// apart by its name. A simulator that a Go test embeds has the name of a real server.
    ///
    /// ```no_run
    /// # use vim_rs::core::{client::VimClientHandle, error::Result, hub::HubBuilder};
    /// # fn example(client: VimClientHandle) -> Result<HubBuilder> {
    /// let name = &client.service_content().about.full_name;
    /// let is_vcsim = name.contains("govmomi simulator");
    /// let hub = HubBuilder::new(client).for_vcsim(is_vcsim);
    /// # Ok(hub)
    /// # }
    /// ```
    pub fn for_vcsim(mut self, enabled: bool) -> Self {
        self.config.for_vcsim = enabled;
        self
    }

    /// A hub that works while you call [`HubPoller::poll`].
    ///
    /// Fails if the server has no `ViewManager`. Sends no request.
    pub fn poller(self) -> Result<HubPoller> {
        self.check()?;
        Ok(HubPoller::new(self.client, self.config))
    }

    /// A hub that works in a tokio task.
    ///
    /// Fails outside of a tokio runtime, and if the server has no `ViewManager`. Sends no request.
    #[cfg(feature = "reqwest")]
    pub fn spawn(self) -> Result<Hub> {
        self.check()?;
        Hub::spawn(self.client, self.config)
    }

    /// For [`crate::blocking::hub`].
    #[cfg(feature = "blocking")]
    pub(crate) fn run_in_threads(self) -> Result<Hub> {
        self.check()?;
        Hub::run_in_threads(self.client, self.config)
    }

    fn check(&self) -> Result<()> {
        match self.client.service_content().view_manager {
            Some(_) => Ok(()),
            None => Err(Error::internal("ViewManager not available".to_string())),
        }
    }
}

fn gone() -> Error {
    Error::internal("The hub is gone".to_string())
}

/// Rounded up.
fn whole_seconds(time: Duration) -> i32 {
    let seconds = time.as_secs();
    let seconds = seconds.saturating_add(u64::from(time.subsec_nanos() > 0));
    seconds.try_into().unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests;
