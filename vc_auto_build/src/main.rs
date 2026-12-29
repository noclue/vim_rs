fn main() {
    if let Err(err) = vc_auto_build::cli::run(std::env::args()) {
        eprintln!("{err:#}");
        std::process::exit(1);
    }
}
