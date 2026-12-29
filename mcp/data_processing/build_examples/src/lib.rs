use anyhow::{Context, Result};
use serde::Serialize;
use std::fs;
use std::path::Path;
use tracing::info;
use walkdir::WalkDir;

// Re-export CodeExample for external use
pub use api_database::CodeExample;

#[derive(Debug, Serialize)]
struct ExamplesOutput {
    examples: Vec<CodeExample>,
}

/// Collect examples from the examples directory and return them in memory (no file I/O).
/// This is the primary function for the unified binary pipeline.
pub fn collect_examples(examples_dir: &Path) -> Result<Vec<CodeExample>> {
    info!("Scanning examples directory: {}", examples_dir.display());

    let manifest = examples_dir.join("snippets/Cargo.toml");
    let manifest = fs::read_to_string(&manifest)
        .with_context(|| format!("Failed to read {}", manifest.display()))?;

    let mut examples = Vec::new();

    // Scan for all .rs files in examples subdirectories
    for entry in WalkDir::new(examples_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map_or(false, |ext| ext == "rs"))
    {
        let path = entry.path();

        // Skip snippets library root (connection helper only), build artifacts
        let p = path.to_string_lossy().replace('\\', "/");
        if p.contains("/snippets/src/lib.rs")
            || p.contains("/perf-catalog/")
            || p.contains("/target/")
        {
            continue;
        }

        info!("Processing: {}", path.display());

        let source_code = fs::read_to_string(path)
            .with_context(|| format!("Failed to read {}", path.display()))?;

        // Extract module doc comments (lines starting with //!)
        let doc_lines: Vec<&str> = source_code
            .lines()
            .take_while(|line| line.trim().starts_with("//!") || line.trim().is_empty())
            .filter(|line| line.trim().starts_with("//!"))
            .map(|line| line.trim_start_matches("//!").trim())
            .collect();

        // First line is the title, rest is description
        let title = doc_lines.first()
            .unwrap_or(&"Example")
            .trim_start_matches('#')
            .trim()
            .to_string();

        let description = if doc_lines.len() > 1 {
            doc_lines[1..].join("\n").trim().to_string()
        } else {
            "No description available".to_string()
        };

        // Extract file name as the example name
        let name = path
            .file_stem()
            .unwrap()
            .to_string_lossy()
            .to_string();

        // Determine category based on path and content
        let category = if matches!(
            name.as_str(),
            "retrieve_host_info"
                | "retrieve_ds_hosts"
                | "print_vm_addresses"
                | "retrieve_recent_task"
                | "vm_events"
        ) {
            "macro_usage"
        } else if name.contains("perf") || name.contains("metric") {
            "performance"
        } else if source_code.contains("vc_auto::") {
            "automation"
        } else if name.contains("property_collector") || source_code.contains("PropertyCollector") {
            "property_collector"
        } else if name.contains("event") {
            "events"
        } else if name == "root_objects" || source_code.contains("ClientBuilder") {
            "connection"
        } else {
            "general"
        };

        let dependencies = dependencies(&source_code, &manifest)?;

        let relative_path = path.strip_prefix(examples_dir)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string();

        examples.push(CodeExample {
            name: name.clone(),
            title: if title.is_empty() { name.clone() } else { title },
            description,
            category: category.to_string(),
            source_code,
            file_path: relative_path,
            dependencies,
        });
    }

    info!("Found {} examples", examples.len());

    // Sort by category then name
    examples.sort_by(|a, b| {
        a.category.cmp(&b.category)
            .then(a.name.cmp(&b.name))
    });

    Ok(examples)
}

/// The `[dependencies]` that a program with just this example needs.
///
/// Versions come from the manifest of the snippets, which must build, so they can't get out of date.
fn dependencies(source_code: &str, manifest: &str) -> Result<String> {
    let code: String = source_code
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(|line| [line, "\n"])
        .collect();
    let uses = |krate: &str| {
        let is_name = |c: char| c.is_alphanumeric() || c == '_' || c == ':';
        code.match_indices(&format!("{krate}::"))
            .any(|(start, _)| !code[..start].ends_with(is_name))
    };
    let connects = uses("snippets");
    let sans_io = code.contains("sans_io::");

    let mut out = String::from("[dependencies]\n");
    let lines = manifest
        .split("[dependencies]")
        .nth(1)
        .context("The manifest of the snippets has no [dependencies]")?
        .lines()
        .take_while(|line| !line.starts_with('['));
    for line in lines {
        let Some((krate, spec)) = line.split_once(" = ") else {
            continue;
        };
        let is_ours = krate == "vim_rs" || krate == "vc_auto";
        if !uses(krate) && !(krate == "vim_rs" && connects) {
            continue;
        }
        if !is_ours {
            out += line;
            out.push('\n');
            continue;
        }
        let version = spec
            .split('"')
            .nth(1)
            .and_then(|version| version.rsplit_once('.'))
            .with_context(|| format!("No version in '{line}'"))?
            .0;
        let blocking = code.contains(&format!("{krate}::blocking"));
        let mut features = Vec::new();
        if blocking {
            features.push("ureq");
        }
        if krate == "vim_rs" {
            if code.contains("TransportMode::Auto") || code.contains("TransportMode::Soap") {
                features.push("xml");
            }
            if uses("vim_rs::perf") || uses("vim_rs::blocking::perf") {
                features.push("perf");
            }
            if code.contains("Default::default()") && uses("vim_rs::types::structs") {
                features.push("defaults");
            }
        }
        out += &format!("{krate} = ");
        if !blocking && !sans_io && features.is_empty() {
            out += &format!("\"{version}\"\n");
            continue;
        }
        out += &format!("{{ version = \"{version}\"");
        if blocking || sans_io {
            out += ", default-features = false";
        }
        if !features.is_empty() {
            out += &format!(", features = {features:?}");
        }
        out += " }\n";
    }
    if connects {
        out += "\n# `snippets::connect` is not a crate: write a function like `connect` in Step 1 of the\n\
                # starter guide, and call that.\n";
    }
    Ok(out)
}

/// Collect examples and write to JSON file (for debugging).
pub fn build_examples(examples_dir: &Path, output_dir: &Path) -> Result<()> {
    let examples = collect_examples(examples_dir)?;

    fs::create_dir_all(output_dir)?;

    let output_path = output_dir.join("examples.json");
    let output = ExamplesOutput { examples };
    let json = serde_json::to_string_pretty(&output)?;
    fs::write(&output_path, json)?;

    info!("Wrote examples to {}", output_path.display());
    info!("Example indexing complete!");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn indexes_examples_without_unindexed_trees() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let previous = std::env::current_dir().unwrap();
        std::env::set_current_dir(&repo).unwrap();
        let examples = collect_examples(Path::new("examples")).unwrap();
        std::env::set_current_dir(previous).unwrap();

        assert!(examples.iter().all(|example| {
            let path = example.file_path.replace('\\', "/");
            !path.contains("perf-catalog/")
        }));

        let by_name: BTreeMap<_, _> = examples
            .iter()
            .map(|example| (example.name.as_str(), example))
            .collect();
        for name in [
            "perf_metrics",
            "perf_metrics_manual",
            "perf_vm_usage",
            "perf_historical",
            "perf_export",
            "perf_host_disks",
            "perf_memory",
        ] {
            assert_eq!(by_name[name].category, "performance", "{name}");
        }
        for name in [
            "perf_metrics",
            "perf_vm_usage",
            "perf_historical",
            "perf_export",
            "perf_host_disks",
            "perf_memory",
        ] {
            assert!(
                by_name[name].dependencies.contains("\"perf\""),
                "{name}"
            );
        }
        assert!(!by_name["perf_metrics_manual"]
            .dependencies
            .contains("\"perf\""));

        let expected = [
            ("retrieve_host_info", "macro_usage"),
            ("retrieve_ds_hosts", "macro_usage"),
            ("print_vm_addresses", "macro_usage"),
            ("retrieve_recent_task", "macro_usage"),
            ("vm_events", "macro_usage"),
            ("property_collector", "property_collector"),
            ("inventory_path", "property_collector"),
            ("mac_monitor", "property_collector"),
            ("env_browser", "property_collector"),
            ("vm_toggle_wol", "property_collector"),
            ("vm_disabled_method_len", "property_collector"),
            ("eventster", "events"),
            ("root_objects", "connection"),
            ("vm_ip", "general"),
            ("vm_rename", "general"),
            ("dynamic_property_fetch", "general"),
        ];
        assert_eq!(expected.len(), 16);
        for (name, category) in expected {
            assert_eq!(by_name[name].category, category, "{name}");
            assert!(
                !by_name[name].dependencies.contains("\"perf\""),
                "{name}"
            );
        }

        let lines = |name: &str| -> Vec<&str> {
            let ours = |line: &&str| line.starts_with("vim_rs") || line.starts_with("vc_auto");
            by_name[name].dependencies.lines().filter(ours).collect()
        };
        assert_eq!(lines("retrieve_host_info"), [r#"vim_rs = "0.8""#]);
        assert_eq!(
            lines("vm_toggle_wol"),
            [r#"vim_rs = { version = "0.8", features = ["defaults"] }"#]
        );
        assert_eq!(
            lines("blocking_perf"),
            [r#"vim_rs = { version = "0.8", default-features = false, features = ["ureq", "xml", "perf"] }"#]
        );
        assert_eq!(lines("tagging"), [r#"vc_auto = "0.8""#]);
        assert_eq!(
            lines("sans_io_both_apis"),
            [
                r#"vim_rs = { version = "0.8", default-features = false, features = ["xml"] }"#,
                r#"vc_auto = { version = "0.8", default-features = false }"#,
            ]
        );
        assert_eq!(by_name["tagging"].category, "automation");
        // No runtime where there is no async code.
        assert!(!by_name["blocking_vms"].dependencies.contains("tokio"));
        assert!(by_name["eventster"].dependencies.contains("chrono = "));
        assert!(by_name["eventster"].dependencies.contains("starter guide"));
    }
}
