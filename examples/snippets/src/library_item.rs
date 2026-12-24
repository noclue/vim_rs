//! # Idempotent create (vSphere Automation API)
//!
//! Creates an empty content library item and sends the same request again with the same client
//! token, as a program would when the first reply gets lost. vCenter returns the same item both
//! times instead of creating a second one. The item is then deleted.
//!
//! This uses the `vc_auto` crate. The token travels in the `Client-Token` HTTP header.
//!
//! ## Required environment variables
//! - `VIM_SERVER`: vCenter host name (e.g. `vc.example.com`)
//! - `VIM_USERNAME`: username
//! - `VIM_PASSWORD`: password
//!
//! ## Optional environment variables
//! - `LIBRARY_NAME`: name of an existing local library (default `local_lib`, which the
//!   `content_library` snippet creates)
//! - `ITEM_NAME`: name of the temporary item (default `vc-auto-idempotent`). The sample stops if
//!   the library already has an item with this name.
//!
//! ## Notes
//! - The item has no files, so nothing is uploaded.
//! - The token must be a UUID. Use a new one for each item, and the same one for each retry.
//! - Requires the privileges to add and delete library items.
//!
//! ## Typical uses
//!
//! Retrying a create after a timeout or a broken connection, without making duplicates.

use anyhow::{Context, Result, bail, ensure};
use log::{debug, info, warn};
use std::env;
use uuid::Uuid;
use vc_auto::api::cis::Session;
use vc_auto::api::content::Library;
use vc_auto::api::content::library::{FindSpec, Item, ItemModel, item};
use vc_auto::api::content::library_model::LibraryType;
use vc_auto::{Auth, Client, ErrorType, ReqwestTransport};

async fn login() -> Result<Client> {
    let server = env::var("VIM_SERVER").context("VIM_SERVER env var not set")?;
    let username = env::var("VIM_USERNAME").context("VIM_USERNAME env var not set")?;
    let password = env::var("VIM_PASSWORD").context("VIM_PASSWORD env var not set")?;
    let origin = if server.contains("://") {
        server
    } else {
        format!("https://{server}")
    };

    let transport = ReqwestTransport::new(
        &origin,
        Auth::Login { username, password },
        // Lab servers often have self-signed certificates. Don't do this in production.
        reqwest::Client::builder().danger_accept_invalid_certs(true),
    )?;
    let session = Session::new(&Client::new(transport.clone()))
        .create()
        .await?;
    info!("Logged in to {origin}");
    Ok(Client::new(transport.with_auth(Auth::Session(session))?))
}

async fn run(client: &Client) -> Result<()> {
    let library_name = env::var("LIBRARY_NAME").unwrap_or("local_lib".to_string());
    let item_name = env::var("ITEM_NAME").unwrap_or("vc-auto-idempotent".to_string());

    let library = find_library(client, &library_name).await?;
    if !find_items(client, &library, &item_name).await?.is_empty() {
        bail!("'{library_name}' already has an item '{item_name}'. Set ITEM_NAME to another name");
    }

    // Everything we create goes in here, and only that is deleted.
    let mut created = Vec::new();
    let outcome = create_twice(client, &library, &item_name, &mut created).await;
    let mut leftovers = Vec::new();
    for id in &created {
        match delete(client, id).await {
            Ok(()) => println!("Deleted {id}"),
            Err(e) => {
                eprintln!("Could not delete {id}: {e:#}");
                leftovers.push(id.as_str());
            }
        }
    }
    outcome?;
    if !leftovers.is_empty() {
        bail!(
            "Delete these library items yourself: {}",
            leftovers.join(", ")
        );
    }
    Ok(())
}

async fn create_twice(
    client: &Client,
    library: &str,
    name: &str,
    created: &mut Vec<String>,
) -> Result<()> {
    let items = Item::new(client);
    let spec = ItemModel {
        library_id: Some(library.to_string()),
        name: Some(name.to_string()),
        description: Some("Created by the library_item snippet".to_string()),
        ..Default::default()
    };
    let options = item::CreateOptions {
        client_token: Some(Uuid::new_v4().to_string()),
    };

    let first = items.create(&spec, &options).await?;
    created.push(first.clone());
    println!("Created '{name}': {first}");

    let second = items
        .create(&spec, &options)
        .await
        .context("vCenter refused to repeat a create with the same token")?;
    if second != first {
        created.push(second.clone());
        bail!("the same token created a second item, {second}");
    }
    println!("Same request, same token: {second}");

    let found = find_items(client, library, name).await?;
    ensure!(
        found == [first],
        "expected one item named '{name}', found {}",
        found.len()
    );
    println!("The library has one item named '{name}'");
    Ok(())
}

/// Deletes an item and checks that it's gone.
async fn delete(client: &Client, id: &str) -> Result<()> {
    let items = Item::new(client);
    items.delete(id).await?;
    match items.get(id).await {
        Err(e) if e.error_type() == Some(&ErrorType::NotFound) => Ok(()),
        Err(e) => Err(e).context("deleted, but the check failed"),
        Ok(_) => bail!("it's still there"),
    }
}

async fn find_library(client: &Client, name: &str) -> Result<String> {
    let found = Library::new(client)
        .find(&FindSpec {
            name: Some(name.to_string()),
            r#type: Some(LibraryType::Local),
            ..Default::default()
        })
        .await?;
    match found.as_slice() {
        [id] => Ok(id.clone()),
        [] => bail!("No local library is named '{name}'"),
        _ => bail!("{} local libraries are named '{name}'", found.len()),
    }
}

async fn find_items(client: &Client, library: &str, name: &str) -> Result<Vec<String>> {
    Ok(Item::new(client)
        .find(&item::FindSpec {
            name: Some(name.to_string()),
            library_id: Some(library.to_string()),
            ..Default::default()
        })
        .await?)
}

#[tokio::main]
async fn main() -> Result<()> {
    if let Err(e) = dotenvy::dotenv() {
        debug!("Could not load .env file: {e}");
    }
    env_logger::init();

    let client = login().await?;
    let result = run(&client).await;
    // Log out even when a step failed
    if let Err(e) = Session::new(&client).delete().await {
        warn!("Could not log out: {e}");
    }
    result
}
