use vc_core::{Connection, UreqTransport};

fn main() {
    let ureq = UreqTransport::new(ureq::Agent::new_with_defaults());
    let _ = Connection::builder("vc").transport(ureq).build();
}
