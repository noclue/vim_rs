//! Async and blocking types don't mix: that must not compile.
//!
//! Like `vim_rs/tests/perf_scope_fail.rs`, this checks only the parts of the compiler's
//! output that don't change between releases.
#![cfg(all(feature = "reqwest", feature = "ureq"))]

use std::path::PathBuf;
use std::process::{Command, Output};

#[test]
fn async_and_blocking_do_not_mix() {
    let output = cargo_check("matching");
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{text}");

    for (bin, code, names) in [
        ("ureq_in_async", "E0277", ["UreqTransport", "Transport"]),
        (
            "reqwest_in_blocking",
            "E0277",
            ["ReqwestTransport", "BlockingTransport"],
        ),
        (
            "async_as_blocking",
            "E0308",
            ["blocking::Connection", "vc_core::Connection"],
        ),
        (
            "blocking_as_async",
            "E0308",
            ["blocking::Connection", "vc_core::Connection"],
        ),
    ] {
        let output = cargo_check(bin);
        let text = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{bin} compiled");
        assert!(text.contains(&format!("error[{code}]")), "{bin}:\n{text}");
        assert!(names.iter().all(|n| text.contains(n)), "{bin}:\n{text}");
    }
}

fn cargo_check(bin: &str) -> Output {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    Command::new(env!("CARGO"))
        .args(["check", "--offline", "--color", "never", "--manifest-path"])
        .arg(root.join("tests/type_safety/Cargo.toml"))
        .args(["--bin", bin])
        // The `cargo test` that runs this holds the lock of its own target directory.
        .env("CARGO_TARGET_DIR", target.join("type-safety"))
        .output()
        .unwrap()
}
