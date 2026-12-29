use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::generator::emit::EmittedTree;

pub const MANIFEST_NAME: &str = "manifest.json";
pub const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BindingsManifest {
    pub format_version: u32,
    pub files: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CheckReport {
    pub missing: Vec<String>,
    pub extra: Vec<String>,
    pub changed: Vec<String>,
}

impl CheckReport {
    pub fn is_clean(&self) -> bool {
        self.missing.is_empty() && self.extra.is_empty() && self.changed.is_empty()
    }
}

pub fn manifest_for(tree: &EmittedTree) -> BindingsManifest {
    let mut files: Vec<String> = tree.files.keys().cloned().collect();
    files.sort();
    BindingsManifest {
        format_version: FORMAT_VERSION,
        files,
    }
}

pub fn manifest_bytes(manifest: &BindingsManifest) -> Result<Vec<u8>, anyhow::Error> {
    let mut bytes = serde_json::to_vec_pretty(manifest)?;
    bytes.push(b'\n');
    Ok(bytes)
}

pub fn validate_destination(
    out: &Path,
    generator_root: &Path,
    repo_root: &Path,
    tree_folder: &str,
) -> Result<PathBuf, anyhow::Error> {
    if !out.exists() {
        anyhow::bail!(
            "Output crate root '{}' does not exist. Create the crate first; the generator writes only {tree_folder}/.",
            out.display()
        );
    }
    if !out.is_dir() {
        anyhow::bail!("Output '{}' is not a directory", out.display());
    }
    let canon = fs::canonicalize(out)?;
    if canon.parent().is_none() {
        anyhow::bail!("Refusing filesystem root as output");
    }
    if canon == fs::canonicalize(repo_root).unwrap_or_else(|_| repo_root.to_path_buf()) {
        anyhow::bail!("Refusing repository root as output");
    }
    if canon == fs::canonicalize(generator_root).unwrap_or_else(|_| generator_root.to_path_buf()) {
        anyhow::bail!("Refusing generator root as output");
    }
    Ok(canon)
}

pub(crate) fn publish_tree(
    crate_root: &Path,
    tree: &EmittedTree,
    tree_folder: &str,
) -> Result<(), anyhow::Error> {
    let live = crate_root.join(tree_folder);
    let parent = live.parent().ok_or_else(|| {
        anyhow::anyhow!("Generated tree folder '{tree_folder}' has no parent directory")
    })?;
    if parent.exists() {
        if !parent.is_dir() {
            anyhow::bail!("Output '{}' is not a directory", parent.display());
        }
    } else {
        fs::create_dir_all(parent)?;
    }

    refuse_unmarked_tree(&live)?;

    let stage = tempfile::Builder::new()
        .prefix(".bindings-stage-")
        .tempdir_in(parent)?;
    write_tree(stage.path(), tree)?;
    let staged = stage.keep();
    if live.exists() {
        fs::remove_dir_all(&live)?;
    }
    fs::rename(&staged, &live).map_err(|e| {
        let _ = fs::remove_dir_all(&staged);
        anyhow::anyhow!("Failed to publish staged bindings: {e}")
    })?;
    Ok(())
}

pub fn check_tree(
    crate_root: &Path,
    tree: &EmittedTree,
    tree_folder: &str,
) -> Result<CheckReport, anyhow::Error> {
    let live = crate_root.join(tree_folder);
    if !live.exists() {
        anyhow::bail!(
            "Check failed: '{}' is missing. --check does not create output.",
            live.display()
        );
    }

    let expected = expected_bytes(tree)?;
    let actual = read_tree_bytes(&live)?;
    let mut report = CheckReport {
        missing: Vec::new(),
        extra: Vec::new(),
        changed: Vec::new(),
    };
    let expected_keys: BTreeSet<_> = expected.keys().cloned().collect();
    let actual_keys: BTreeSet<_> = actual.keys().cloned().collect();
    for key in expected_keys.difference(&actual_keys) {
        report.missing.push(key.clone());
    }
    for key in actual_keys.difference(&expected_keys) {
        report.extra.push(key.clone());
    }
    for key in expected_keys.intersection(&actual_keys) {
        if expected[key] != actual[key] {
            report.changed.push(key.clone());
        }
    }
    Ok(report)
}

fn refuse_unmarked_tree(live: &Path) -> Result<(), anyhow::Error> {
    if !live.exists() {
        return Ok(());
    }
    if !live.is_dir() {
        anyhow::bail!("Bindings path '{}' is not a directory", live.display());
    }
    let entries = list_relative_files(live)?;
    if entries.is_empty() {
        return Ok(());
    }
    let manifest_path = live.join(MANIFEST_NAME);
    if !manifest_path.exists() {
        anyhow::bail!(
            "Refusing to replace unmarked nonempty bindings at '{}'. Move or delete that tree, then regenerate.",
            live.display()
        );
    }
    let manifest: BindingsManifest = serde_json::from_slice(&fs::read(&manifest_path)?)?;
    if manifest.format_version != FORMAT_VERSION {
        anyhow::bail!(
            "Unsupported bindings manifest version {}. Move the tree aside before regenerating.",
            manifest.format_version
        );
    }
    Ok(())
}

fn write_tree(stage: &Path, tree: &EmittedTree) -> Result<(), anyhow::Error> {
    fs::create_dir_all(stage)?;
    for (rel, contents) in &tree.files {
        if !Path::new(rel)
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
        {
            anyhow::bail!("Invalid generated file path '{rel}'");
        }
        let path = stage.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, contents)?;
    }
    fs::write(
        stage.join(MANIFEST_NAME),
        manifest_bytes(&manifest_for(tree))?,
    )?;
    Ok(())
}

fn expected_bytes(tree: &EmittedTree) -> Result<BTreeMap<String, Vec<u8>>, anyhow::Error> {
    let mut out = BTreeMap::new();
    for (rel, contents) in &tree.files {
        out.insert(rel.clone(), contents.as_bytes().to_vec());
    }
    out.insert(MANIFEST_NAME.into(), manifest_bytes(&manifest_for(tree))?);
    Ok(out)
}

fn read_tree_bytes(root: &Path) -> Result<BTreeMap<String, Vec<u8>>, anyhow::Error> {
    let mut out = BTreeMap::new();
    for rel in list_relative_files(root)? {
        out.insert(rel.clone(), fs::read(root.join(&rel))?);
    }
    Ok(out)
}

pub fn list_relative_files(root: &Path) -> Result<Vec<String>, anyhow::Error> {
    let mut files = Vec::new();
    walk(root, root, &mut files)?;
    files.sort();
    Ok(files)
}

fn walk(root: &Path, current: &Path, files: &mut Vec<String>) -> Result<(), anyhow::Error> {
    for entry in fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            walk(root, &path, files)?;
        } else if path.is_file() {
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            files.push(rel);
        }
    }
    Ok(())
}
