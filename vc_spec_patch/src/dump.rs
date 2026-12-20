//! Saves the metamodel of a vCenter: the description it gives of its own Automation API.
//!
//! The metamodel needs no login.

use anyhow::{Context, Result, bail};
use std::fs;
use std::path::Path;
use ureq::Agent;
use ureq::tls::TlsConfig;

pub fn run(server: &str, dir: &Path) -> Result<()> {
    if dir.exists() {
        bail!("'{}' already exists", dir.display());
    }
    let agent = Agent::new_with_config(
        Agent::config_builder()
            // Lab servers often have self-signed certificates. No credentials are sent.
            .tls_config(TlsConfig::builder().disable_verification(true).build())
            .max_redirects(0)
            .build(),
    );
    let url = format!("https://{server}/api/vapi/metadata/metamodel/component");

    let components: Vec<String> =
        serde_json::from_slice(&get(&agent, &url)?).context("Unexpected component list")?;
    // The IDs become file names and parts of URLs
    if let Some(id) = components.iter().find(|id| !is_safe(id)) {
        bail!("Unexpected component ID '{id}'");
    }

    fs::create_dir(dir).with_context(|| format!("Could not create '{}'", dir.display()))?;
    for id in &components {
        let body = get(&agent, &format!("{url}/{id}"))?;
        let file = dir.join(format!("{id}.json"));
        fs::write(&file, &body).with_context(|| format!("Could not write '{}'", file.display()))?;
        println!("{} ({} KiB)", file.display(), body.len().div_ceil(1024));
    }
    println!("Saved {} components", components.len());
    Ok(())
}

fn is_safe(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('.')
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

fn get(agent: &Agent, url: &str) -> Result<Vec<u8>> {
    let mut response = agent
        .get(url)
        .call()
        .with_context(|| format!("GET {url}"))?;
    // ureq reports 4xx and 5xx as errors, but not a redirect
    if response.status() != 200 {
        bail!("GET {url}: http status: {}", response.status());
    }
    response
        .body_mut()
        .with_config()
        // A component can be larger than the default limit
        .limit(u64::MAX)
        .read_to_vec()
        .with_context(|| format!("GET {url}"))
}
