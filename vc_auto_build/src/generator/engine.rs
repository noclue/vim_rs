use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::generator::emit::emit_bindings;
use crate::generator::publish::{check_tree, publish_tree, validate_destination, CheckReport};

#[derive(Debug, Clone)]
pub struct GenerateOptions {
    pub spec: PathBuf,
    pub out: PathBuf,
    pub check: bool,
}

#[derive(Debug, Clone)]
pub struct GenerateReport {
    pub loaded_structs: usize,
    pub loaded_enums: usize,
    pub api_structs: usize,
    pub operations: usize,
    pub options_structs: usize,
    pub decisions: Vec<String>,
    pub enum_recoveries: usize,
    pub files: usize,
    pub source_bytes: usize,
    pub load_ms: u128,
    pub transform_ms: u128,
    pub emit_ms: u128,
    pub check: Option<CheckReport>,
}

pub fn generate(options: &GenerateOptions) -> Result<GenerateReport, anyhow::Error> {
    let generator_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = generator_root
        .parent()
        .unwrap_or(generator_root.as_path())
        .to_path_buf();

    let dest = validate_destination(&options.out, &generator_root, &repo_root)?;

    let load_start = Instant::now();
    let spec_bytes = fs::read(&options.spec)
        .map_err(|e| anyhow::anyhow!("Failed to read spec '{}': {e}", options.spec.display()))?;
    let openapi: openapi30::OpenAPI = serde_json::from_slice(&spec_bytes)?;
    let load_ms = load_start.elapsed().as_millis();

    let transform_start = Instant::now();
    let model = crate::auto_model::loader::load_validated_api_model(&openapi)?;
    let transform_ms = transform_start.elapsed().as_millis();

    let emit_start = Instant::now();
    let tree = emit_bindings(&model)?;
    let emit_ms = emit_start.elapsed().as_millis();
    let source_bytes = tree.files.values().map(|s| s.len()).sum();

    let check = if options.check {
        let report = check_tree(&dest, &tree)?;
        if !report.is_clean() {
            anyhow::bail!(
                "Drift detected: missing={:?} extra={:?} changed={:?}",
                report.missing,
                report.extra,
                report.changed
            );
        }
        Some(report)
    } else {
        publish_tree(&dest, &tree)?;
        None
    };

    Ok(GenerateReport {
        loaded_structs: model.structs.len(),
        loaded_enums: model.enums.len(),
        api_structs: model.interfaces.len(),
        operations: model
            .interfaces
            .values()
            .map(|interface| interface.operations.len())
            .sum(),
        options_structs: count_options(&model.module_tree),
        decisions: model.decisions.clone(),
        enum_recoveries: model.enum_recoveries.len(),
        files: tree.files.len() + 1,
        source_bytes,
        load_ms,
        transform_ms,
        emit_ms,
        check,
    })
}

fn count_options(module: &crate::auto_model::model::Module) -> usize {
    module.options.len() + module.submodules.values().map(count_options).sum::<usize>()
}

pub fn default_spec_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/vcenter.json")
}

pub fn default_out_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../vc_auto")
}

pub fn resolve_user_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}
