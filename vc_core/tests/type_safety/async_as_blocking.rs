fn blocking_client(_: &vc_core::blocking::Connection) {}

fn attach(conn: &vc_core::Connection) {
    blocking_client(conn);
}

fn main() {
    let _ = attach;
}
