use vc_core::{blocking::Connection, ReqwestTransport};

fn build(transport: ReqwestTransport) {
    let _ = Connection::builder("vc").transport(transport).build();
}

fn main() {
    let _ = build;
}
