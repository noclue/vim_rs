//! # One VM through both vSphere APIs
//!
//! Finds a VM by name with the Automation API (`vc_auto`), and prints its live state from the VIM
//! API (`vim_rs`) together with its tags, which only the Automation API has. The ID of a VM is the
//! same in both.
//!
//! Both clients use one connection. From vCenter 8.0 U3 they also share one session. Older servers
//! need one for each API, and the same code logs in twice there.
//!
//! The sample runs twice, to show that either API can log in first. It changes nothing.
//! `blocking_both_apis` is the same without `async`.
//!
//! ## Required environment variables
//! - `VIM_SERVER`: vCenter host name (e.g. `vc.example.com`). ESXi has no Automation API.
//! - `VIM_USERNAME`: username
//! - `VIM_PASSWORD`: password
//! - `VM_NAME`: name of the VM (e.g. `router1`)
//!
//! ## Notes
//! - The number of sessions needs the privilege `Sessions.TerminateSession`. Without it, the sample
//!   leaves that line out.
//! - TLS certificates aren't checked, as in the other snippets. Don't do that in production.
//!
//! ## Typical uses
//!
//! Tools that work with the inventory and also need tags, content libraries or lifecycle
//! management.

use anyhow::{Context, Result, bail};
use log::{debug, warn};
use std::env;
use std::sync::Arc;
use vc_auto::api::cis::tagging::{Tag, TagAssociation};
use vc_auto::api::vapi::std::DynamicId;
use vc_auto::api::vcenter::{Vm, vm};
use vc_auto::{Connection, Credentials};
use vim_rs::core::client::TransportMode;
use vim_rs::core::{Client, ClientBuilder};
use vim_rs::mo::{SessionManager, VirtualMachine};

struct Settings {
    server: String,
    username: String,
    password: String,
    vm_name: String,
}

/// Both clients, on one connection.
struct Clients {
    vim: Arc<Client>,
    auto: vc_auto::Client,
}

/// For applications that already use `vim_rs`.
async fn vim_first(s: &Settings) -> Result<Clients> {
    let vim = ClientBuilder::new(&s.server)
        .insecure(true)
        // vCenter shows these in its list of sessions
        .app_details(env!("CARGO_BIN_NAME"), env!("CARGO_PKG_VERSION"))
        .basic_authn(&s.username, &s.password)
        // JSON on vCenter 8.0 U1 and newer, else SOAP
        .transport(TransportMode::Auto)
        // Logs in to the VIM API
        .build()
        .await?;
    let conn = vim.connection();
    // Logs in to the Automation API. Sends nothing from vCenter 8.0 U3, where it accepts the
    // VIM session.
    conn.login(&Credentials::password(&s.username, &s.password))
        .await?;
    let auto = vc_auto::Client::from_connection(&conn).await?;
    Ok(Clients { vim, auto })
}

/// For applications that already use `vc_auto`.
async fn automation_first(s: &Settings) -> Result<Clients> {
    let conn = Connection::builder(&s.server)
        .insecure(true)
        .app_details(env!("CARGO_BIN_NAME"), env!("CARGO_PKG_VERSION"))
        .build()?;
    conn.login(&Credentials::password(&s.username, &s.password))
        .await?;
    let auto = vc_auto::Client::from_connection(&conn).await?;
    let vim = ClientBuilder::from_connection(&conn)
        // Used only if the server doesn't accept the Automation session here
        .basic_authn(&s.username, &s.password)
        .transport(TransportMode::Auto)
        .build()
        .await?;
    Ok(Clients { vim, auto })
}

async fn show(clients: &Clients, vm_name: &str) -> Result<()> {
    let id = find_vm(&clients.auto, vm_name).await?;

    // The VIM API: live state
    let summary = VirtualMachine::new(clients.vim.clone(), &id)
        .summary()
        .await?;
    println!("{} ({id})", summary.config.name);
    println!("  power state: {:?}", summary.runtime.power_state);
    if let Some(cpu) = summary.quick_stats.overall_cpu_usage {
        println!("  CPU usage:   {cpu} MHz");
    }
    if let Some(ip) = summary.guest.and_then(|guest| guest.ip_address) {
        println!("  IP address:  {ip}");
    }

    // The Automation API: tags
    let vm = DynamicId::new("VirtualMachine", &id);
    let associations = TagAssociation::new(&clients.auto);
    let mut names = Vec::new();
    for tag in associations.list_attached_tags(&vm).await? {
        names.push(Tag::new(&clients.auto).get(&tag).await?.name);
    }
    names.sort();
    match names.as_slice() {
        [] => println!("  tags:        none"),
        names => println!("  tags:        {}", names.join(", ")),
    }

    match count_sessions(&clients.vim).await {
        Ok(count) => println!("  sessions of this program: {count}"),
        Err(e) => debug!("Can't list the sessions: {e}"),
    }
    Ok(())
}

async fn find_vm(auto: &vc_auto::Client, name: &str) -> Result<String> {
    let options = vm::ListOptions {
        names: vec![name.to_string()],
        ..Default::default()
    };
    // VM names are unique only within a folder
    match Vm::new(auto).list(&options).await?.as_slice() {
        [vm] => Ok(vm.vm.clone()),
        [] => bail!("No VM is named '{name}'"),
        vms => bail!("{} VMs are named '{name}'", vms.len()),
    }
}

/// Counts the sessions with our user agent, which `app_details` has set.
async fn count_sessions(vim: &Arc<Client>) -> Result<usize> {
    let content = vim.service_content();
    let manager = content.session_manager.as_ref();
    let manager = manager.context("no session manager")?;
    let manager = SessionManager::new(vim.clone(), &manager.value);
    let own = manager.current_session().await?.context("no session")?;
    let sessions = manager.session_list().await?.unwrap_or_default();
    let is_ours = |agent: &str| agent == own.user_agent;
    Ok(sessions.iter().filter(|s| is_ours(&s.user_agent)).count())
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    env_logger::init();
    let settings = Settings {
        server: env::var("VIM_SERVER").context("VIM_SERVER")?,
        username: env::var("VIM_USERNAME").context("VIM_USERNAME")?,
        password: env::var("VIM_PASSWORD").context("VIM_PASSWORD")?,
        vm_name: env::var("VM_NAME").context("VM_NAME, for example 'router1'")?,
    };

    println!("VIM logs in first:");
    let clients = vim_first(&settings).await?;
    let result = show(&clients, &settings.vm_name).await;
    // Closing one client logs out both, also if they have two sessions
    if let Err(e) = clients.vim.close().await {
        warn!("Could not log out: {e}");
    }
    result?;

    println!("Automation logs in first:");
    let clients = automation_first(&settings).await?;
    let result = show(&clients, &settings.vm_name).await;
    if let Err(e) = clients.auto.close().await {
        warn!("Could not log out: {e}");
    }
    result
}
