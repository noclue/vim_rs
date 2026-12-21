//! vCenter Automation API client.

#[rustfmt::skip]
pub mod api;
pub mod core;

#[cfg(feature = "reqwest")]
pub use core::ReqwestTransport;
#[cfg(feature = "ureq")]
pub use core::UreqClient;
pub use core::{
    check_origin, ApiError, ApiRelease, Auth, BoxError, BoxFuture, Call, Client, Decoder, Error,
    ErrorDetail, ErrorType, Execute, Limits, Method, Request, Response, SansIo, Transport,
};

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Library description
pub const DESCRIPTION: &str = "Auto-generated vCenter API client with core functionality";
