fn async_client(_: &vc_core::Connection) {}

fn attach(conn: &vc_core::blocking::Connection) {
    async_client(conn);
}

fn main() {
    let _ = attach;
}
