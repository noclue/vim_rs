use std::fs;
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_vc_auto_build"))
}

const SMALL_SPEC: &str = r##"{
  "openapi": "3.0.0",
  "info": { "title": "t", "version": "1" },
  "paths": {},
  "components": {
    "schemas": {
      "Test.Kind": { "type": "string", "enum": ["A", "B"] },
      "Test.Holder": {
        "type": "object",
        "properties": {
          "kind": { "$ref": "#/components/schemas/Test.Kind" },
          "name": { "type": "string" }
        },
        "required": ["kind"]
      }
    }
  }
}"##;

#[test]
fn unknown_argument_exits_nonzero() {
    let output = bin().args(["--nope"]).output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Unknown argument"), "{stderr}");
}

#[test]
fn interface_flag_is_unknown() {
    let output = bin()
        .args(["--interface", "Cis.Tagging.Category"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Unknown argument '--interface'"),
        "{stderr}"
    );
}

#[test]
fn missing_flag_value_exits_nonzero() {
    let output = bin().args(["--spec"]).output().unwrap();
    assert!(!output.status.success());
}

#[test]
fn check_missing_output_exits_nonzero_without_creating() {
    let tmp = tempfile::tempdir().unwrap();
    let spec = tmp.path().join("spec.json");
    fs::write(&spec, SMALL_SPEC).unwrap();
    fs::create_dir(tmp.path().join("src")).unwrap();
    let output = bin()
        .args([
            "--spec",
            spec.to_str().unwrap(),
            "--out",
            tmp.path().to_str().unwrap(),
            "--check",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!tmp.path().join("src/bindings").exists());
}
