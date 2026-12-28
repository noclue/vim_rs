//! Compiles the Rust code in the READMEs the migration guide and the starter guide of the MCP server, so that it can't get out of date.
//! `cargo check` is the whole test: nothing runs.
//!
//! The READMEs show parts of programs. What they leave out is here: [`names`] has the imports,
//! and `VALUES` in `build.rs` the variables. rustdoc could do this only with hidden lines, which GitHub and
//! crates.io would show.
//!
//! An error in the module `vim_rs_readme_md_line_57` is in `vim_rs/README.md`, in the block that
//! starts at line 57.
#![allow(dead_code, unused, clippy::all)]

mod names {
    pub use std::collections::HashMap;
    pub use std::fmt::{Display, Formatter};
    pub use std::sync::Arc;
    pub use std::time::Instant;

    pub use log::info;
    pub use miniserde::json::Value;
    pub use vim_rs::core::client::Client;
    pub use vim_rs::core::error::Error;
    pub use vim_rs::core::pc_cache::{
        CacheAction, CacheManager, ObjectCache, ObjectCacheListener, ReadWriteCacheProxy,
    };
    pub use vim_rs::core::pc_retrieve::ObjectRetriever;
    pub use vim_rs::core::tasks::TaskTracker;
    pub use vim_rs::mo::{ContainerView, EventHistoryCollector, PropertyCollector, VirtualMachine};
    pub use vim_rs::perf::{PerfClient, PreparedQuery, SampleWatermark};
    pub use vim_rs::types::convert::CastInto;
    pub use vim_rs::types::struct_enum::StructType;
    pub use vim_rs::types::structs::{
        Event, ManagedObjectReference, VirtualE1000, VirtualMachineConfigSpec,
    };
    pub use vim_rs::types::traits::{
        VirtualDeviceConfigSpecTrait, VirtualDeviceTrait, VirtualEthernetCardTrait,
    };
    pub use vim_rs::types::vim_any::VimAny;
    pub use vim_rs::{vim_retrievable, vim_updatable};

    pub type Result<T, E = Box<dyn std::error::Error + Send + Sync>> = std::result::Result<T, E>;

    vim_retrievable!(
        struct Host: HostSystem {
            name = "name",
        }
    );

    /// The function from Step 1 of the starter guide.
    pub async fn connect(_: &str, _: &str) -> anyhow::Result<Arc<Client>> {
        unimplemented!()
    }

    /// Stands for the sending code of the reader.
    pub fn send(
        _: &vc_core::sans_io::Outgoing,
    ) -> Result<vc_core::Response, vc_core::TransportError> {
        unimplemented!()
    }

    /// Stands for a value that a README doesn't create.
    pub fn some<T>() -> T {
        unimplemented!()
    }
}

include!(concat!(env!("OUT_DIR"), "/blocks.rs"));
