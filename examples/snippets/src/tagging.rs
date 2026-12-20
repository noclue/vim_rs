//! # Tagging (vSphere Automation API)
//!
//! Gives a VM a service tier. Creates the tag category "Service Tier" with the tags Business,
//! Pro, Gold and Platinum if they don't exist, finds the VM by name and attaches one of the tags.
//!
//! This uses the `vc_auto` crate. Tags aren't part of the VI JSON API behind `vim_rs`.
//!
//! ## Required environment variables
//! - `VIM_SERVER`: vCenter host name (e.g. `vc.example.com`)
//! - `VIM_USERNAME`: username
//! - `VIM_PASSWORD`: password
//! - `VM_NAME`: name of the VM to tag (e.g. `router1`)
//!
//! ## Optional environment variables
//! - `SERVICE_TIER`: `Business`, `Pro` (default), `Gold` or `Platinum`
//!
//! ## Notes
//! - Running it again changes nothing.
//! - A VM can have only one tier, so a different tier is detached first.
//! - The category and tags stay in vCenter. Delete the category to remove them all.
//! - Requires the privileges to create categories and tags, and to attach tags.
//!
//! ## Typical uses
//!
//! Labelling inventory for backup, placement or billing rules.

use anyhow::{Context, Result, bail};
use log::{debug, info, warn};
use std::env;
use vc_auto::bindings::cis::Session;
use vc_auto::bindings::cis::tagging::category_model::Cardinality;
use vc_auto::bindings::cis::tagging::{Category, Tag, TagAssociation, category, tag};
use vc_auto::bindings::vapi::std::DynamicId;
use vc_auto::bindings::vcenter::{Vm, vm};
use vc_auto::{Auth, Client, ReqwestTransport};

const CATEGORY: &str = "Service Tier";
const TIERS: [&str; 4] = ["Business", "Pro", "Gold", "Platinum"];

async fn login() -> Result<Client> {
    if let Err(e) = dotenvy::dotenv() {
        debug!(
            "Could not load .env file: {}. Using system environment variables.",
            e
        );
    } else {
        debug!("Loaded environment variables from .env file");
    }

    let server = env::var("VIM_SERVER").context("VIM_SERVER env var not set")?;
    let username = env::var("VIM_USERNAME").context("VIM_USERNAME env var not set")?;
    let password = env::var("VIM_PASSWORD").context("VIM_PASSWORD env var not set")?;

    let transport = ReqwestTransport::new(
        &format!("https://{server}"),
        Auth::Login { username, password },
        // Lab servers often have self-signed certificates. Don't do this in production.
        reqwest::Client::builder().danger_accept_invalid_certs(true),
    )?;
    let session = Session::new(&Client::new(transport.clone()))
        .create()
        .await?;
    info!("Logged in to {server}");
    Ok(Client::new(transport.with_auth(Auth::Session(session))?))
}

async fn tag_vm(client: &Client) -> Result<()> {
    let vm_name = env::var("VM_NAME").context("VM_NAME env var not set (e.g. 'router1')")?;
    let tier = env::var("SERVICE_TIER").unwrap_or("Pro".to_string());
    if !TIERS.contains(&tier.as_str()) {
        bail!("SERVICE_TIER must be one of {TIERS:?}, not '{tier}'");
    }

    // Find the VM first, so a wrong name creates nothing
    let vm = find_vm(client, &vm_name).await?;

    // Create what's missing
    let category_id = ensure_category(client).await?;
    let tags = ensure_tags(client, &category_id).await?;

    // Replace the VM's current tier, if it has another one
    let associations = TagAssociation::new(client);
    let attached = associations.list_attached_tags(&vm).await?;
    for (name, id) in &tags {
        if *name != tier && attached.contains(id) {
            associations.detach(id, &vm).await?;
            info!("Detached '{name}' from '{vm_name}'");
        }
    }
    for (name, id) in &tags {
        if *name == tier && !attached.contains(id) {
            associations.attach(id, &vm).await?;
            info!("Attached '{name}' to '{vm_name}'");
        }
    }

    // Read the tier back from the server
    let attached = associations.list_attached_tags(&vm).await?;
    let tiers: Vec<_> = tags
        .iter()
        .filter(|(_, id)| attached.contains(id))
        .map(|(name, _)| *name)
        .collect();
    if tiers != [tier.as_str()] {
        bail!("Expected '{vm_name}' to have the tier '{tier}', found {tiers:?}");
    }
    println!("{vm_name}: {CATEGORY} = {tier}");
    Ok(())
}

async fn find_vm(client: &Client, name: &str) -> Result<DynamicId> {
    let vms = Vm::new(client)
        .list(&vm::ListOptions {
            names: vec![name.to_string()],
            ..Default::default()
        })
        .await?;
    // VM names are unique only within a folder
    match vms.as_slice() {
        [vm] => {
            info!("Found VM '{name}' ({})", vm.vm);
            Ok(DynamicId::new("VirtualMachine", &vm.vm))
        }
        [] => bail!("No VM is named '{name}'"),
        _ => bail!("{} VMs are named '{name}'", vms.len()),
    }
}

async fn ensure_category(client: &Client) -> Result<String> {
    let categories = Category::new(client);
    // The API lists IDs only, so read each category to find one by name
    for id in categories.list().await? {
        if categories.get(&id).await?.name == CATEGORY {
            return Ok(id);
        }
    }
    let spec = category::CreateSpec::new(
        CATEGORY,
        "Service level of a virtual machine",
        Cardinality::Single,
        vec!["VirtualMachine".to_string()],
    );
    let id = categories.create(&spec).await?;
    info!("Created category '{CATEGORY}'");
    Ok(id)
}

/// Returns the name and ID of every tier.
async fn ensure_tags(client: &Client, category_id: &str) -> Result<Vec<(&'static str, String)>> {
    let tags = Tag::new(client);
    let mut existing = Vec::new();
    for id in tags.list_tags_for_category(category_id).await? {
        existing.push(tags.get(&id).await?);
    }

    let mut result = Vec::new();
    for name in TIERS {
        let id = match existing.iter().find(|tag| tag.name == name) {
            Some(tag) => tag.id.clone(),
            None => {
                let spec = tag::CreateSpec::new(name, format!("{name} service tier"), category_id);
                let id = tags.create(&spec).await?;
                info!("Created tag '{name}'");
                id
            }
        };
        result.push((name, id));
    }
    Ok(result)
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    env_logger::init();

    let client = login().await?;
    let result = tag_vm(&client).await;
    // Log out even when tagging failed
    if let Err(e) = Session::new(&client).delete().await {
        warn!("Could not log out: {e}");
    }
    result
}
