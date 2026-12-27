use std::sync::Arc;
use vim_rs::{blocking, mo};

fn folder(client: blocking::Client) -> mo::Folder {
    mo::Folder::new(Arc::new(client), "group-d1")
}

fn main() {
    let _ = folder;
}
