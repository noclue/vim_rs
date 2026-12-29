//! # One VM through both vSphere APIs, without `async`
//!
//! The same as `both_apis`, over `ureq` and without an async runtime: finds a VM by name with the
//! Automation API (`vc_auto`), and prints its live state from the VIM API (`vim_rs`) together with
//! its tags.
//!
//! The sample runs twice, to show that either API can log in first. It changes nothing.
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
use vc_auto::Credentials;
use vc_auto::api::cis::tagging::{Tag, TagAssociation};
use vc_auto::api::vapi::std::DynamicId;
use vc_auto::api::vcenter::{Vm, vm};
use vc_auto::blocking::Connection;
use vim_rs::blocking::{Client, ClientBuilder, SessionManager, VirtualMachine};
use vim_rs::core::client::TransportMode;

struct Settings {
    server: String,
    username: String,
    password: String,
    vm_name: String,
}

/// Both clients, on one connection.
struct Clients {
    vim: Client,
    auto: vc_auto::blocking::Client,
}

/// For applications that already use `vim_rs`.
fn vim_first(s: &Settings) -> Result<Clients> {
    let vim = ClientBuilder::new(&s.server)
        .insecure(true)
        // vCenter shows these in its list of sessions
        .app_details(env!("CARGO_BIN_NAME"), env!("CARGO_PKG_VERSION"))
        .basic_authn(&s.username, &s.password)
        // JSON on vCenter 8.0 U1 and newer, else SOAP
        .transport(TransportMode::Auto)
        // Logs in to the VIM API
        .build()?;
    let conn = vim.connection();
    // Logs in to the Automation API. Sends nothing from vCenter 8.0 U3, where it accepts the
    // VIM session.
    conn.login(&Credentials::password(&s.username, &s.password))?;
    let auto = vc_auto::blocking::Client::from_connection(&conn)?;
    Ok(Clients { vim, auto })
}

/// For applications that already use `vc_auto`.
fn automation_first(s: &Settings) -> Result<Clients> {
    let conn = Connection::builder(&s.server)
        .insecure(true)
        .app_details(env!("CARGO_BIN_NAME"), env!("CARGO_PKG_VERSION"))
        .build()?;
    conn.login(&Credentials::password(&s.username, &s.password))?;
    let auto = vc_auto::blocking::Client::from_connection(&conn)?;
    let vim = ClientBuilder::from_connection(&conn)
        // Used only if the server doesn't accept the Automation session here
        .basic_authn(&s.username, &s.password)
        .transport(TransportMode::Auto)
        .build()?;
    Ok(Clients { vim, auto })
}

fn show(clients: &Clients, vm_name: &str) -> Result<()> {
    let id = find_vm(&clients.auto, vm_name)?;

    // The VIM API: live state
    let summary = VirtualMachine::new(&clients.vim, &id).summary()?;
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
    for tag in associations.list_attached_tags(&vm)? {
        names.push(Tag::new(&clients.auto).get(&tag)?.name);
    }
    names.sort();
    match names.as_slice() {
        [] => println!("  tags:        none"),
        names => println!("  tags:        {}", names.join(", ")),
    }

    match count_sessions(&clients.vim) {
        Ok(count) => println!("  sessions of this program: {count}"),
        Err(e) => debug!("Can't list the sessions: {e}"),
    }
    Ok(())
}

fn find_vm(auto: &vc_auto::blocking::Client, name: &str) -> Result<String> {
    let options = vm::ListOptions {
        names: vec![name.to_string()],
        ..Default::default()
    };
    // VM names are unique only within a folder
    match Vm::new(auto).list(&options)?.as_slice() {
        [vm] => Ok(vm.vm.clone()),
        [] => bail!("No VM is named '{name}'"),
        vms => bail!("{} VMs are named '{name}'", vms.len()),
    }
}

/// Counts the sessions with our user agent, which `app_details` has set.
fn count_sessions(vim: &Client) -> Result<usize> {
    let content = vim.service_content();
    let manager = content.session_manager.as_ref();
    let manager = manager.context("no session manager")?;
    let manager = SessionManager::new(vim, &manager.value);
    let own = manager.current_session()?.context("no session")?;
    let sessions = manager.session_list()?.unwrap_or_default();
    let is_ours = |agent: &str| agent == own.user_agent;
    Ok(sessions.iter().filter(|s| is_ours(&s.user_agent)).count())
}

fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    env_logger::init();
    let settings = Settings {
        server: env::var("VIM_SERVER").context("VIM_SERVER")?,
        username: env::var("VIM_USERNAME").context("VIM_USERNAME")?,
        password: env::var("VIM_PASSWORD").context("VIM_PASSWORD")?,
        vm_name: env::var("VM_NAME").context("VM_NAME, for example 'router1'")?,
    };

    println!("VIM logs in first:");
    let clients = vim_first(&settings)?;
    let result = show(&clients, &settings.vm_name);
    // Closing one client logs out both, also if they have two sessions
    if let Err(e) = clients.vim.close() {
        warn!("Could not log out: {e}");
    }
    result?;

    println!("Automation logs in first:");
    let clients = automation_first(&settings)?;
    let result = show(&clients, &settings.vm_name);
    if let Err(e) = clients.auto.close() {
        warn!("Could not log out: {e}");
    }
    result
}
