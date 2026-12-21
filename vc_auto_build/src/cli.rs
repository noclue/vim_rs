use std::path::PathBuf;

use crate::generator::engine::{
    GenerateOptions, default_out_path, default_spec_path, default_sweep_out_path, generate,
    resolve_user_path,
};

pub fn run(args: impl IntoIterator<Item = String>) -> Result<(), anyhow::Error> {
    let mut spec = None;
    let mut out = None;
    let mut sweep_out = None;
    let mut check = false;
    let mut iter = args.into_iter();
    let _argv0 = iter.next();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--spec" => {
                spec = Some(require_value(&mut iter, "--spec")?);
            }
            "--out" => {
                out = Some(require_value(&mut iter, "--out")?);
            }
            "--sweep-out" => {
                sweep_out = Some(require_value(&mut iter, "--sweep-out")?);
            }
            "--check" => check = true,
            other => anyhow::bail!("Unknown argument '{other}'"),
        }
    }

    let spec_path = match spec {
        Some(p) => resolve_user_path(&PathBuf::from(p)),
        None => default_spec_path(),
    };
    let out_path = match out {
        Some(p) => resolve_user_path(&PathBuf::from(p)),
        None => default_out_path(),
    };
    let sweep_out_path = match sweep_out {
        Some(p) => resolve_user_path(&PathBuf::from(p)),
        None => default_sweep_out_path(),
    };

    let report = generate(&GenerateOptions {
        spec: spec_path,
        out: out_path,
        sweep_out: sweep_out_path,
        check,
    })?;

    println!(
        "loaded structs={} enums={}",
        report.loaded_structs, report.loaded_enums
    );
    println!(
        "api structs={} operations={} options structs={}",
        report.api_structs, report.operations, report.options_structs
    );
    println!("enum recoveries={}", report.enum_recoveries);
    println!("decisions={}", report.decisions.len());
    for decision in &report.decisions {
        println!("  decision: {decision}");
    }
    println!(
        "files={} source_bytes={}",
        report.files, report.source_bytes
    );
    println!(
        "timings load={}ms transform={}ms emit={}ms",
        report.load_ms, report.transform_ms, report.emit_ms
    );
    if check {
        println!("check: clean");
    }
    Ok(())
}

fn require_value(
    iter: &mut impl Iterator<Item = String>,
    flag: &str,
) -> Result<String, anyhow::Error> {
    iter.next()
        .ok_or_else(|| anyhow::anyhow!("Missing value for {flag}"))
}
