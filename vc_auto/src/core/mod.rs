// Core HTTP client abstraction and utilities
// This module provides the foundation for generated proxy interfaces

pub mod client;
pub mod errors;
pub mod helpers;

// Re-export main types
pub use client::*;
pub use errors::*;
pub use helpers::*;
