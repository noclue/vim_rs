//! Turns every ```rust block of the documents into a function or module of its own. Blocks marked
//! `rust,ignore` are left out.

use std::fmt::Write;
use std::{env, fs, path::Path};

const DOCUMENTS: [&str; 6] = [
    "README.md",
    "vim_rs/README.md",
    "vc_core/README.md",
    "vc_auto/README.md",
    "docs/MIGRATION_0.7_TO_0.8.md",
    "mcp/server/guides/VIM_RS_STARTER_GUIDE.md",
];

/// The variables that async blocks use without creating them.
const VALUES: &str = r#"
let client: Arc<Client> = some();
let collector: EventHistoryCollector = some();
let view: ContainerView = some();
let retriever: ObjectRetriever = some();
let host_moref: ManagedObjectReference = some();
let vm_morefs: Vec<ManagedObjectReference> = some();
let task_tracker: TaskTracker = some();
let task_ref: ManagedObjectReference = some();
let rename_task: ManagedObjectReference = some();
let clone_task: ManagedObjectReference = some();
let credentials: vc_core::Credentials = some();
let error: vim_rs::core::client::Error = some();
let event: Event = some();
let vm: VirtualMachine = some();
let vm_ref: ManagedObjectReference = some();
let my_device: Box<dyn VirtualDeviceTrait> = some();
let vms: Vec<ManagedObjectReference> = some();
let perf: PerfClient = some();
let query: PreparedQuery = some();
let watermark: SampleWatermark = some();
let device: Box<dyn VirtualDeviceTrait> = some();
let device_changes: Vec<Box<dyn VirtualDeviceConfigSpecTrait>> = some();
#[cfg(feature = "vc_auto")]
let auto: vc_auto::Client = some();
"#;

fn main() {
    let mut out = String::new();
    for document in DOCUMENTS {
        let path = Path::new("..").join(document);
        println!("cargo::rerun-if-changed={}", path.display());
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{document}: {e}"));
        let mut count = 0;
        let mut block: Option<(usize, String)> = None;
        for (index, line) in text.lines().enumerate() {
            match &mut block {
                Some((start, code)) if line == "```" => {
                    add(&mut out, document, *start, code);
                    count += 1;
                    block = None;
                }
                Some((_, code)) => writeln!(code, "{line}").unwrap(),
                None if line == "```rust" => block = Some((index + 2, String::new())),
                None => {}
            }
        }
        assert!(block.is_none(), "{document}: a block has no end");
        assert!(count > 0, "{document}: no code found");
    }
    let dir = env::var("OUT_DIR").unwrap();
    fs::write(Path::new(&dir).join("blocks.rs"), out).unwrap();
}

fn add(out: &mut String, document: &str, line: usize, code: &str) {
    let name: String = document
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    if code.contains("vc_auto::") || code.contains("&auto") {
        writeln!(out, "#[cfg(feature = \"vc_auto\")]").unwrap();
    }
    // The name leads from a compiler error to the document and line.
    writeln!(out, "mod {name}_line_{line} {{").unwrap();
    if code.contains("fn main()") {
        if code.contains("connect(") && !code.contains("fn connect(") {
            writeln!(out, "use crate::names::connect;").unwrap();
        }
        writeln!(out, "{code}}}").unwrap();
        return;
    }
    let blocking = code.contains("::blocking::") || code.contains("blocking::{");
    let (start, values) = if blocking {
        ("fn", "")
    } else {
        ("async fn", VALUES)
    };
    writeln!(
        out,
        "use crate::names::*;\n{start} block() -> Result<()> {{\n{values}\n{code}\nOk(())\n}}\n}}"
    )
    .unwrap();
}
