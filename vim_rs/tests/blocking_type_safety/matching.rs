//! The combinations that belong together.
use std::sync::Arc;
use vim_rs::{blocking, core, mo};

fn async_name(client: Arc<core::Client>) {
    let _ = mo::Folder::new(client, "group-d1").name();
}

fn blocking_name(client: &blocking::Client) -> core::client::Result<String> {
    blocking::Folder::new(client, "group-d1").name()
}

fn main() {
    let _ = (async_name, blocking_name);
}
