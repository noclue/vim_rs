//! # Content library (vSphere Automation API)
//!
//! Creates a local content library on a datastore if it doesn't exist, then captures a VM into it
//! as a VM template.
//!
//! This uses the `vc_auto` crate. Content libraries aren't part of the VI JSON API behind `vim_rs`.
//!
//! ## Required environment variables
//! - `VIM_SERVER`: vCenter host name (e.g. `vc.example.com`)
//! - `VIM_USERNAME`: username
//! - `VIM_PASSWORD`: password
//! - `VM_NAME`: name of the VM to capture (e.g. `bsd2`). It must be in a cluster.
//! - `DATASTORE_NAME`: name of the datastore for the library (e.g. `nfs`)
//!
//! ## Optional environment variables
//! - `LIBRARY_NAME`: name of the library (default `local_lib`)
//! - `ITEM_NAME`: name of the library item (default `<VM_NAME>-template`)
//! - `RUST_LOG=content_library=trace`: log every request and response after the login
//!
//! ## Notes
//! - Capturing copies the VM's disks and can take minutes. The API has no task for it: the request
//!   stays open until the copy is done.
//! - If the connection breaks meanwhile, vCenter may still finish. Check the library before
//!   running this again.
//! - If the item exists, nothing is captured again.
//! - The template goes into the VM's folder, so it can't have the same name as the VM.
//! - The VM itself isn't changed. The library and template stay in vCenter.
//!
//! ## Typical uses
//!
//! Golden images that every host in a cluster can deploy from shared storage.

use anyhow::{Context, Result, bail};
use log::{debug, info, trace, warn};
use std::env;
use std::time::Instant;
use vc_auto::api::content::library::storage_backing::Type as BackingType;
use vc_auto::api::content::library::{FindSpec, Item, StorageBacking, item};
use vc_auto::api::content::library_model::LibraryType;
use vc_auto::api::content::{Library, LibraryModel, LocalLibrary};
use vc_auto::api::vcenter::vm_template::LibraryItems;
use vc_auto::api::vcenter::vm_template::library_items::{CreatePlacementSpec, CreateSpec};
use vc_auto::api::vcenter::{Cluster, Datastore, Vm, datastore, vm};
use vc_auto::{
    BoxFuture, Client, Connection, Credentials, Limits, Request, ReqwestTransport, Response,
    Transport, TransportError,
};

/// Logs requests and responses at trace level. Bodies can contain private data.
struct WireLog(ReqwestTransport);

impl Transport for WireLog {
    fn send(
        &self,
        origin: &str,
        request: Request,
        limits: Limits,
    ) -> BoxFuture<'_, Result<Response, TransportError>> {
        let origin = origin.to_string();
        Box::pin(async move {
            // The answer to a login contains the session ID
            if request.target.starts_with("/api/session") {
                return self.0.send(&origin, request, limits).await;
            }
            let body = request.body.as_deref().unwrap_or_default();
            trace!(
                "> {:?} {} {}",
                request.method,
                request.target,
                String::from_utf8_lossy(body)
            );
            let response = self.0.send(&origin, request, limits).await?;
            trace!(
                "< {} {}",
                response.status(),
                String::from_utf8_lossy(response.body())
            );
            Ok(response)
        })
    }
}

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

    // Lab servers often have self-signed certificates. Don't do this in production.
    let http = reqwest::Client::builder().danger_accept_invalid_certs(true);
    let conn = Connection::builder(&server)
        .transport(WireLog(ReqwestTransport::new(http)?))
        // vCenter shows these in its list of sessions
        .app_details(env!("CARGO_BIN_NAME"), env!("CARGO_PKG_VERSION"))
        .build()?;
    conn.login(&Credentials::password(username, password))
        .await
        .context("login failed")?;
    info!("Logged in to {server}");
    Ok(Client::from_connection(&conn).await?)
}

async fn capture_vm(client: &Client) -> Result<()> {
    let vm_name = env::var("VM_NAME").context("VM_NAME env var not set (e.g. 'bsd2')")?;
    let datastore_name =
        env::var("DATASTORE_NAME").context("DATASTORE_NAME env var not set (e.g. 'nfs')")?;
    let library_name = env::var("LIBRARY_NAME").unwrap_or("local_lib".to_string());
    let item_name = env::var("ITEM_NAME").unwrap_or(format!("{vm_name}-template"));

    // Look everything up first, so a wrong name creates nothing
    let vm = find_vm(client, &vm_name).await?;
    let cluster = find_cluster(client, &vm).await?;
    let datastore = find_datastore(client, &datastore_name).await?;

    let library = ensure_library(client, &library_name, &datastore).await?;

    let found = Item::new(client)
        .find(&item::FindSpec {
            name: Some(item_name.clone()),
            library_id: Some(library.clone()),
            ..Default::default()
        })
        .await?;
    let templates = LibraryItems::new(client);
    let item = match found.into_iter().next() {
        Some(id) => {
            info!("'{item_name}' is already in '{library_name}'");
            id
        }
        None => {
            info!("Capturing '{vm_name}' as '{item_name}'. This can take minutes.");
            let start = Instant::now();
            // The disks go to the library's datastore unless the spec says otherwise
            let id = templates
                .create(&CreateSpec {
                    description: Some(format!("Captured from {vm_name}")),
                    placement: Some(CreatePlacementSpec {
                        cluster: Some(cluster),
                        ..Default::default()
                    }),
                    ..CreateSpec::new(vm, &item_name, library)
                })
                .await?;
            info!("Captured in {} seconds", start.elapsed().as_secs());
            id
        }
    };

    // Read the template back from the server
    let template = templates
        .get(&item)
        .await?
        .with_context(|| format!("Library item '{item_name}' has no VM template"))?;
    println!(
        "{library_name}/{item_name}: {:?}, {} CPUs, {} MiB memory, {} disks",
        template.guest_os,
        template.cpu.count,
        template.memory.size_mib,
        template.disks.len()
    );
    Ok(())
}

async fn find_vm(client: &Client, name: &str) -> Result<String> {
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
            Ok(vm.vm.clone())
        }
        [] => bail!("No VM is named '{name}'"),
        _ => bail!("{} VMs are named '{name}'", vms.len()),
    }
}

/// The VM doesn't tell its cluster, so ask each cluster for the VM.
async fn find_cluster(client: &Client, vm: &str) -> Result<String> {
    let vms = Vm::new(client);
    for cluster in Cluster::new(client).list(&Default::default()).await? {
        let found = vms
            .list(&vm::ListOptions {
                vms: vec![vm.to_string()],
                clusters: vec![cluster.cluster.clone()],
                ..Default::default()
            })
            .await?;
        if !found.is_empty() {
            info!("The VM is in cluster '{}'", cluster.name);
            return Ok(cluster.cluster);
        }
    }
    bail!("The VM isn't in a cluster")
}

async fn find_datastore(client: &Client, name: &str) -> Result<String> {
    let datastores = Datastore::new(client);
    let found = datastores
        .list(&datastore::ListOptions {
            names: vec![name.to_string()],
            ..Default::default()
        })
        .await?;
    let id = match found.as_slice() {
        [datastore] => datastore.datastore.clone(),
        [] => bail!("No datastore is named '{name}'"),
        _ => bail!("{} datastores are named '{name}'", found.len()),
    };
    if !datastores.get(&id).await?.multiple_host_access {
        warn!("Only one host can access datastore '{name}'");
    }
    info!("Found datastore '{name}' ({id})");
    Ok(id)
}

async fn ensure_library(client: &Client, name: &str, datastore: &str) -> Result<String> {
    let libraries = LocalLibrary::new(client);
    let found = Library::new(client)
        .find(&FindSpec {
            name: Some(name.to_string()),
            r#type: Some(LibraryType::Local),
            ..Default::default()
        })
        .await?;
    match found.as_slice() {
        [id] => {
            let backings = libraries
                .get(id)
                .await?
                .storage_backings
                .unwrap_or_default();
            if !backings
                .iter()
                .any(|b| b.datastore_id.as_deref() == Some(datastore))
            {
                bail!("Library '{name}' exists on another datastore");
            }
            info!("Found library '{name}'");
            Ok(id.clone())
        }
        [] => {
            let spec = LibraryModel {
                name: Some(name.to_string()),
                description: Some("Created by the content_library snippet".to_string()),
                storage_backings: Some(vec![StorageBacking {
                    r#type: Some(BackingType::Datastore),
                    datastore_id: Some(datastore.to_string()),
                    ..Default::default()
                }]),
                ..Default::default()
            };
            let id = libraries.create(&spec, &Default::default()).await?;
            info!("Created library '{name}'");
            Ok(id)
        }
        _ => bail!("{} local libraries are named '{name}'", found.len()),
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    env_logger::init();

    let client = login().await?;
    let result = capture_vm(&client).await;
    // Log out even when capturing failed
    if let Err(e) = client.close().await {
        warn!("Could not log out: {e}");
    }
    result
}
