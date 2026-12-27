//! The VIM API without `async`, for [ureq](https://docs.rs/ureq) or an HTTP stack of your own.
//!
//! The types have the same names and methods as the async ones, but return their results
//! directly. No async runtime is needed.
//!
//! ```no_run
//! use vim_rs::blocking::{ClientBuilder, Folder, ObjectRetriever};
//! use vim_rs::vim_retrievable;
//!
//! vim_retrievable!(
//!     struct Vm: VirtualMachine {
//!         name = "name",
//!     }
//! );
//!
//! # fn run() -> Result<(), Box<dyn std::error::Error>> {
//! let client = ClientBuilder::new("vcenter.example.com")
//!     .app_details(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
//!     .basic_authn("user", "password")
//!     .build()?;
//! let root = &client.service_content().root_folder;
//! println!("{}", Folder::new(&client, &root.value).name()?);
//! let vms: Vec<Vm> = ObjectRetriever::new(&client)?.retrieve_objects_from_container(root)?;
//! client.close()?;
//! # Ok(())
//! # }
//! ```
//!
//! Types of the async API don't fit in here, or the other way round: that doesn't compile.
//! Types can't stop you from calling this API inside an `async fn`, where it blocks a thread of
//! the runtime. Use tokio's `spawn_blocking` there.
//!
//! `TaskTracker` and `vim_rs::perf` have no blocking version yet.

// How it works: the managed objects are plain code. The client calls below them, and helpers with
// several steps such as `ObjectRetriever`, run the async code of `core` with `wait`. The HTTP stack
// blocks when it is polled, so such a future is ready at the first poll. That only holds as long
// as the shared code has no timers and doesn't wait for another task.

mod cache;
mod client;
#[rustfmt::skip]
pub mod mo;
mod retrieve;
mod root_objects;

pub use cache::{CacheManager, Monitor};
pub use client::{Client, ClientBuilder};
pub use mo::*;
pub use retrieve::ObjectRetriever;
pub use root_objects::{RootObjects, VsanObjectCatalog};
pub use vc_core::blocking::{Connection, ConnectionBuilder};
pub use vc_core::BlockingTransport;
#[cfg(feature = "ureq")]
pub use vc_core::UreqTransport;
