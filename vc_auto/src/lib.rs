// Core vCenter API client library
// This file contains the core functionality and re-exports generated bindings

#[rustfmt::skip]
pub mod bindings; // Generated code will go here
pub mod core; // Core HTTP client abstraction and utilities

// Re-export generated bindings
pub use bindings::*;
pub use core::*;

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Library description
pub const DESCRIPTION: &str = "Auto-generated vCenter API client with core functionality";
