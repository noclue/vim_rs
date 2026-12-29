//! [`vim_rs::perf`](crate::perf) without `async`.
//!
//! The query builders are the same types, on a blocking [`PerfClient`]. Metrics, intervals,
//! units and results come from [`vim_rs::perf`](crate::perf).
//!
//! ```no_run
//! use vim_rs::blocking::perf::PerfClient;
//! use vim_rs::perf::metrics::by_entity::virtual_machine;
//! use vim_rs::perf::Interval;
//!
//! # fn run(client: vim_rs::blocking::Client, vms: Vec<vim_rs::types::structs::ManagedObjectReference>)
//! # -> Result<(), vim_rs::perf::PerfError> {
//! let result = PerfClient::new(&client)?
//!     .query()
//!     .entities(&vms)
//!     .metric(virtual_machine::cpu::USAGE_AVERAGE)
//!     .interval(Interval::Realtime)
//!     .latest(1)
//!     .fetch()?;
//! # Ok(())
//! # }
//! ```
//!
//! A fetch sends one request after the other, so `concurrency` has no effect. For parallel
//! requests, clone the client and fetch on several threads.

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use vc_core::__private::wait;

use super::{Client, PerformanceManager};
use crate::perf;
use crate::perf::engine::Handle;
use crate::perf::typed::EntityKind;
use crate::perf::{CompositePerfResult, CounterRegistry, PerfError, PerfResult, SampleWatermark};
use crate::types::structs::ManagedObjectReference;
use crate::types::traits::PerfEntityMetricBaseTrait;

/// See [`perf::PerfQuery`].
pub type PerfQuery = perf::PerfQuery<PerfClient>;
/// See [`perf::TypedPerfQuery`].
pub type TypedPerfQuery<K> = perf::TypedPerfQuery<K, PerfClient>;
/// See [`perf::PreparedQueryBuilder`].
pub type PreparedQueryBuilder = perf::PreparedQueryBuilder<PerfClient>;
/// See [`perf::PreparedQuery`].
pub type PreparedQuery = perf::PreparedQuery<PerfClient>;
/// See [`perf::CompositeQuery`].
pub type CompositeQuery = perf::CompositeQuery<PerfClient>;
/// See [`perf::PerfBatch`].
pub type PerfBatch = perf::PerfBatch<PerfClient>;

/// Like [`crate::perf::PerfClient`], but its calls block the thread. Clones share the caches.
#[derive(Clone)]
pub struct PerfClient {
    inner: perf::PerfClient,
    manager: PerformanceManager,
}

impl Handle for PerfClient {
    fn shared(&self) -> &perf::PerfClient {
        &self.inner
    }
}

impl PerfClient {
    /// See [`perf::PerfClient::new`].
    pub fn new(client: &Client) -> Result<Self, PerfError> {
        let inner = perf::PerfClient::new(client.handle())?;
        let manager = PerformanceManager::new(client, &inner.raw().mo_id);
        Ok(Self { inner, manager })
    }

    /// See [`perf::PerfClient::query`].
    pub fn query(&self) -> PerfQuery {
        PerfQuery::new(self.clone())
    }

    /// See [`perf::PerfClient::prepare`].
    pub fn prepare(&self) -> PreparedQueryBuilder {
        PreparedQueryBuilder::new(self.clone())
    }

    /// See [`perf::PerfClient::batch`].
    pub fn batch(&self) -> PerfBatch {
        PerfBatch::new(self.clone())
    }

    /// See [`perf::PerfClient::composite`].
    pub fn composite(&self, host: &ManagedObjectReference) -> CompositeQuery {
        CompositeQuery::new(self.clone(), host.clone())
    }

    /// See [`perf::PerfClient::registry`].
    pub fn registry(&self) -> Result<Arc<CounterRegistry>, PerfError> {
        wait(self.inner.registry())
    }

    /// See [`perf::PerfClient::refresh_registry`].
    pub fn refresh_registry(&self) -> Result<Arc<CounterRegistry>, PerfError> {
        wait(self.inner.refresh_registry())
    }

    /// See [`perf::PerfClient::realtime_refresh_rate`].
    pub fn realtime_refresh_rate(
        &self,
        entity: &ManagedObjectReference,
    ) -> Result<Duration, PerfError> {
        wait(self.inner.realtime_refresh_rate(entity))
    }

    /// See [`perf::PerfClient::raw`].
    pub fn raw(&self) -> &PerformanceManager {
        &self.manager
    }

    /// See [`perf::PerfClient::decode`].
    pub fn decode(
        &self,
        raw: Vec<Box<dyn PerfEntityMetricBaseTrait>>,
    ) -> Result<PerfResult, PerfError> {
        wait(self.inner.decode(raw))
    }

    #[doc(hidden)]
    pub fn set_clock(&self, now: SystemTime) {
        self.inner.set_clock(now);
    }
}

impl perf::PerfQuery<PerfClient> {
    /// Like the async `fetch`, but blocks the thread.
    pub fn fetch(self) -> Result<PerfResult, PerfError> {
        wait(self.run())
    }
}

impl<K: EntityKind> perf::TypedPerfQuery<K, PerfClient> {
    /// Like the async `fetch`, but blocks the thread.
    pub fn fetch(self) -> Result<PerfResult, PerfError> {
        wait(self.run())
    }
}

impl perf::PreparedQuery<PerfClient> {
    /// Like the async `fetch`, but blocks the thread.
    pub fn fetch(&self, entities: &[ManagedObjectReference]) -> Result<PerfResult, PerfError> {
        wait(self.run(entities))
    }

    /// Like the async `fetch_since`, but blocks the thread.
    pub fn fetch_since(
        &self,
        entities: &[ManagedObjectReference],
        since: SystemTime,
    ) -> Result<PerfResult, PerfError> {
        wait(self.run_since(entities, since))
    }

    /// Like the async `fetch_incremental`, but blocks the thread.
    pub fn fetch_incremental(
        &self,
        entities: &[ManagedObjectReference],
        watermark: &SampleWatermark,
    ) -> Result<PerfResult, PerfError> {
        wait(self.run_incremental(entities, watermark))
    }
}

impl perf::CompositeQuery<PerfClient> {
    /// Like the async `fetch`, but blocks the thread.
    pub fn fetch(self) -> Result<CompositePerfResult, PerfError> {
        wait(self.run())
    }
}

impl perf::PerfBatch<PerfClient> {
    /// Like the async `fetch`, but blocks the thread.
    pub fn fetch(self) -> Result<PerfResult, PerfError> {
        wait(self.run())
    }
}
