use vim_rs::blocking::UreqTransport;
use vim_rs::core::ClientBuilder;

fn builder(transport: UreqTransport) -> ClientBuilder {
    ClientBuilder::new("vc").http_transport(transport)
}

fn main() {
    let _ = builder;
}
