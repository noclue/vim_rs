// hardware module
// Auto-generated from the vCenter OpenAPI specification

pub mod adapter;
pub mod boot;
pub mod cdrom;
pub mod cpu;
pub mod disk;
pub mod ethernet;
pub mod floppy;
pub mod memory;
pub mod parallel;
pub mod serial;

pub mod enums_;
pub use enums_::*;

pub mod data_;
pub use data_::*;

pub mod api_;
pub use api_::*;

pub mod options_;
pub use options_::*;
