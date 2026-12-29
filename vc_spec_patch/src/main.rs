//! Corrects the published vSphere Automation OpenAPI spec. See README.md.

mod dump;
mod patch;

use anyhow::{Result, bail};
use std::path::Path;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["dump", server, dir] => dump::run(server, Path::new(dir)),
        ["patch", spec, dir] => patch::run(Path::new(spec), Path::new(dir)),
        _ => bail!(
            "Usage:\n  vc_spec_patch dump <vCenter host> <new directory>\n  \
             vc_spec_patch patch <spec.json> <dump directory>"
        ),
    }
}
