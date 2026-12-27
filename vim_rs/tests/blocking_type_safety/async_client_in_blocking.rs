use std::sync::Arc;
use vim_rs::{blocking, core};

fn folder(client: Arc<core::Client>) -> blocking::Folder {
    blocking::Folder::new(&client, "group-d1")
}

fn main() {
    let _ = folder;
}
