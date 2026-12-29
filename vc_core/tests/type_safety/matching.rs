//! The combinations that belong together.
use vc_core::{blocking, Connection, ReqwestTransport, UreqTransport};

fn reqwest(transport: ReqwestTransport) -> Result<Connection, vc_core::Error> {
    Connection::builder("vc").transport(transport).build()
}

fn main() {
    let _ = reqwest;
    let ureq = UreqTransport::new(ureq::Agent::new_with_defaults());
    let _ = blocking::Connection::builder("vc").transport(ureq).build();
}
