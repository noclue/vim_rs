//! vCenter Automation API client.
//!
//! A [`Client`] sends its calls through a [`Connection`], which holds the server, the HTTP
//! stack and the session. `vim_rs` can use the same connection.
//!
//! ```no_run
//! # #[cfg(feature = "default-client")]
//! # async fn run() -> Result<(), vc_auto::Error> {
//! use vc_auto::api::cis::tagging::Category;
//! use vc_auto::{Client, Connection, Credentials};
//!
//! let conn = Connection::builder("vc.example.com")
//!     .app_details(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
//!     .build()?;
//! conn.login(&Credentials::password("user", "password")).await?;
//! let client = Client::from_connection(&conn).await?;
//! for id in Category::new(&client).list().await? {
//!     println!("{id}");
//! }
//! client.close().await?;
//! # Ok(())
//! # }
//! ```
//!
//! With the feature `ureq`, `vc_auto::blocking` has the same without `async`.

/// The operations and their types, generated from the specification.
#[rustfmt::skip]
pub mod api;
#[cfg(feature = "blocking")]
pub mod blocking;
pub mod core;

pub use core::{ApiError, Call, Client, Decoder, Error, ErrorDetail, ErrorType, Execute, SansIo};
pub use vc_core;
#[cfg(feature = "reqwest")]
pub use vc_core::ReqwestTransport;
#[cfg(feature = "ureq")]
pub use vc_core::UreqTransport;
pub use vc_core::{
    check_origin, Api, ApiRelease, BoxError, BoxFuture, Connection, Credentials, HttpError, Limits,
    Method, Request, Response, Transport, TransportError, TransportErrorKind,
};

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Library description
pub const DESCRIPTION: &str = "Auto-generated vCenter API client with core functionality";
