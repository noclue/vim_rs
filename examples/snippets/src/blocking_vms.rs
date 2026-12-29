//! # Without `async`: `vim_rs::blocking`
//!
//! Lists all VMs and the vCenter or ESXi version with the blocking API over
//! [ureq](https://docs.rs/ureq). There is no tokio in `main`, and no `.await`.
//!
//! ## Requirements
//!
//! - `VIM_SERVER`, `VIM_USERNAME` and `VIM_PASSWORD`, for example in `.env`.
//! - TLS certificates aren't checked, as in the other snippets. Don't do that in production.
//!
//! ## Typical uses
//!
//! Command line tools, scripts, and integrations that have no async runtime, also on ESXi.
//! With `default-features = false, features = ["ureq", "xml"]`, neither reqwest nor a tokio
//! runtime gets into the application.

use anyhow::{Context, Result};
use std::env;
use vim_rs::blocking::{Client, ClientBuilder, ObjectRetriever};
use vim_rs::core::client::TransportMode;
use vim_rs::vim_retrievable;

vim_retrievable!(
    struct Vm: VirtualMachine {
        name = "name",
        power_state = "runtime.power_state",
    }
);

fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    env_logger::init();
    let client = ClientBuilder::new(&env::var("VIM_SERVER").context("VIM_SERVER")?)
        .insecure(true)
        .app_details(env!("CARGO_BIN_NAME"), env!("CARGO_PKG_VERSION"))
        .basic_authn(
            &env::var("VIM_USERNAME").context("VIM_USERNAME")?,
            &env::var("VIM_PASSWORD").context("VIM_PASSWORD")?,
        )
        // JSON on vCenter 8.0 U2 and newer, else SOAP
        .transport(TransportMode::Auto)
        .build()?;
    let result = list_vms(&client);
    // Dropping the client would log out too, but can't report an error
    client.close()?;
    result
}

fn list_vms(client: &Client) -> Result<()> {
    let content = client.service_content();
    println!("{} over {:?}", content.about.full_name, client.transport());
    let retriever = ObjectRetriever::new(client)?;
    let mut vms: Vec<Vm> = retriever.retrieve_objects_from_container(&content.root_folder)?;
    vms.sort_by(|a, b| a.name.cmp(&b.name));
    for vm in vms {
        println!("{:<40} {:?}", vm.name, vm.power_state);
    }
    Ok(())
}
