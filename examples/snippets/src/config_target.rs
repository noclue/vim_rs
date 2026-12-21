//! # Cluster config target (vSphere Automation API, blocking)
//!
//! Finds a cluster by name, negotiates an API release with vCenter, then asks the cluster's
//! environment browser which virtual hardware versions and devices a new VM can use.
//!
//! This uses the `vc_auto` crate with the blocking `ureq` client: no async runtime.
//!
//! ## Required environment variables
//! - `VIM_SERVER`: vCenter host name (e.g. `vc.example.com`)
//! - `VIM_USERNAME`: username
//! - `VIM_PASSWORD`: password
//! - `CLUSTER_NAME`: name of the cluster
//!
//! ## Optional environment variables
//! - `API_RELEASES`: comma-separated releases this program offers to `hello`, newest first
//!   (default `9.1.2.0,8.0.3.0`). vCenter picks the newest one it supports.
//!
//! ## Notes
//! - TLS certificates aren't checked, as in the other snippets. Don't do that in production.
//! - The config-target operation needs an API release, because its result is VI JSON data,
//!   which vCenter renders for the release the client can read. A newer release can show more
//!   fields.
//! - On vCenter 8.0.3 both operations also need a cluster filter. Without one, the server fails
//!   with "Missing field in compound: [params]".
//! - The config target arrives untyped: the Automation spec declares it as a plain object.
//!   This sample prints its `_typeName` and the sizes of a few lists.
//!
//! ## Typical uses
//!
//! Pre-flight checks before deploying VMs, and choosing a hardware version for a cluster.

use anyhow::{Context, Result, bail};
use miniserde::json::Value;
use std::env;
use vc_auto::api::cis::Session;
use vc_auto::api::vcenter::environment_browser::{
    ConfigOptionDescriptors, ConfigTargets, config_option_descriptors, config_targets,
};
use vc_auto::api::vcenter::system::HelloSpec;
use vc_auto::api::vcenter::{Cluster, System, cluster};
use vc_auto::{ApiRelease, Auth, UreqClient};

fn main() -> Result<()> {
    let _ = dotenvy::dotenv();
    let server = env::var("VIM_SERVER").context("VIM_SERVER env var not set")?;
    let username = env::var("VIM_USERNAME").context("VIM_USERNAME env var not set")?;
    let password = env::var("VIM_PASSWORD").context("VIM_PASSWORD env var not set")?;
    let cluster_name = env::var("CLUSTER_NAME").context("CLUSTER_NAME env var not set")?;
    let offered: Vec<String> = env::var("API_RELEASES")
        .unwrap_or_else(|_| "9.1.2.0,8.0.3.0".to_string())
        .split(',')
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty())
        .collect();

    let agent: ureq::Agent = ureq::Agent::config_builder()
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .disable_verification(true)
                .build(),
        )
        .build()
        .into();
    let origin = if server.contains("://") {
        server
    } else {
        format!("https://{server}")
    };

    let login = UreqClient::new(&origin, Auth::Login { username, password }, agent)?;
    let session = Session::new(&login).create().context("login failed")?;
    let client = login.with_auth(Auth::Session(session))?;
    // Log out however the rest ends.
    let _logout = Logout(client.clone());

    // Ask vCenter which of our releases it speaks, then send that release on every request.
    let hello = System::new(&client).hello(&HelloSpec::new(offered.clone()))?;
    println!(
        "Offered {}; vCenter chose {}",
        offered.join(", "),
        hello.api_release
    );
    let client = client.with_api_release(ApiRelease::new(&hello.api_release)?);

    let cluster = find_cluster(&client, &cluster_name)?;

    let descriptors =
        ConfigOptionDescriptors::new(&client).list(&config_option_descriptors::ListOptions {
            clusters: vec![cluster.clone()],
        })?;
    let all = &descriptors.config_options_descriptors;
    let creatable: Vec<&str> = all
        .iter()
        .filter(|d| d.create_supported)
        .map(|d| d.config_option.as_str())
        .collect();
    let default = all
        .iter()
        .find(|d| d.default_config_option)
        .map_or("none", |d| d.config_option.as_str());
    println!(
        "{} hardware versions, {} can create VMs: {}",
        all.len(),
        creatable.len(),
        creatable.join(" ")
    );
    println!("Default for new VMs: {default}");

    let target = ConfigTargets::new(&client).get(&config_targets::GetOptions {
        clusters: vec![cluster],
        ..Default::default()
    })?;
    let fields = &target.config_target;
    let type_name = fields
        .get("_typeName")
        .and_then(|v| match v {
            Value::String(s) => Some(s.as_str()),
            _ => None,
        })
        .unwrap_or("unknown");
    println!("Config target: {type_name} with {} fields", fields.len());
    for list in ["datastore", "network", "distributedVirtualPortgroup", "usb"] {
        let count = match fields.get(list) {
            Some(Value::Array(items)) => items.len(),
            _ => 0,
        };
        println!("  {list}: {count}");
    }
    Ok(())
}

fn find_cluster(client: &UreqClient, name: &str) -> Result<String> {
    let clusters = Cluster::new(client).list(&cluster::ListOptions {
        names: vec![name.to_string()],
        ..Default::default()
    })?;
    // Cluster names are unique only within a folder
    match clusters.as_slice() {
        [found] => {
            println!("Found cluster '{name}' ({})", found.cluster);
            Ok(found.cluster.clone())
        }
        [] => bail!("No cluster is named '{name}'"),
        _ => bail!("{} clusters are named '{name}'", clusters.len()),
    }
}

struct Logout(UreqClient);

impl Drop for Logout {
    fn drop(&mut self) {
        if let Err(e) = Session::new(&self.0).delete() {
            eprintln!("Logout failed: {e}");
        }
    }
}
