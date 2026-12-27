//! # One VM through both vSphere APIs, with I/O of your own
//!
//! Shows the same VM as `both_apis`, but the libraries do no I/O here. They put their requests into
//! an [`Outbox`], and the loop in [`drive`] sends them. There is no async runtime.
//!
//! This is for programs that can't use reqwest, `ureq` through `vim_rs::blocking`, or a
//! `Transport` of their own: simulators, plugins that must send through their host, or an event
//! loop that already exists. The sample sends with plain `ureq` calls, in [`send`]. Replace that
//! function with your own way to send a request.
//!
//! The requests for the state and for the tags of the VM go out at the same time, because the loop
//! gets both at once.
//!
//! ## Required environment variables
//! - `VIM_SERVER`: vCenter host name (e.g. `vc.example.com`). ESXi has no Automation API.
//! - `VIM_USERNAME`: username
//! - `VIM_PASSWORD`: password
//! - `VM_NAME`: name of the VM (e.g. `router1`)
//!
//! ## Notes
//! - It changes nothing, and prints each request that it sends.
//! - TLS certificates aren't checked, as in the other snippets. Don't do that in production.
//! - Only for operations that wait for nothing but requests. `TaskTracker` and `Hub::spawn` need
//!   tokio. Use `HubBuilder::poller` here to wait for tasks and updates.

use anyhow::{Context, Result, bail};
use std::env;
use std::future::Future;
use std::io::Read;
use std::sync::Arc;
use std::thread;
use ureq::RequestExt;
use vc_auto::api::cis::tagging::{Tag, TagAssociation};
use vc_auto::api::vapi::std::DynamicId;
use vc_auto::api::vcenter::{Vm, vm};
use vc_auto::{Connection, Credentials, Method, Response, TransportError, TransportErrorKind};
use vim_rs::core::client::TransportMode;
use vim_rs::core::{Client, ClientBuilder};
use vim_rs::mo::VirtualMachine;
use vim_rs::vc_core::sans_io::{Flow, Outbox, Outgoing};

/// Runs an async operation, and does its I/O.
fn drive<T>(outbox: &Outbox, agent: &ureq::Agent, operation: impl Future<Output = T> + Send) -> T {
    let mut flow = Flow::new(operation);
    loop {
        // Runs until the operation needs an answer
        if let Some(result) = flow.step() {
            return result;
        }
        let requests = outbox.take_requests();
        assert!(!requests.is_empty(), "waits for something else than I/O");
        thread::scope(|scope| {
            for out in &requests {
                // Answers may come in any order
                scope.spawn(move || outbox.reply(out.id, send(agent, out)));
            }
        });
    }
}

/// Sends one request. The documentation of `vc_core::Transport` lists what this must do.
fn send(agent: &ureq::Agent, out: &Outgoing) -> Result<Response, TransportError> {
    // Session and user agent are already in the headers. Don't print those: they are secret.
    println!("  > {:?} {}", out.request.method, out.request.target);
    exchange(agent, out).map_err(|error| {
        // `true`: we don't know whether the server got the request. That is always safe to say.
        TransportError::new(TransportErrorKind::Other, true, error)
    })
}

fn exchange(agent: &ureq::Agent, out: &Outgoing) -> Result<Response, ureq::Error> {
    let mut request = ureq::http::Request::builder()
        .method(match out.request.method {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Patch => "PATCH",
            Method::Delete => "DELETE",
        })
        .uri(format!("{}{}", out.origin, out.request.target));
    for (name, value) in &out.request.headers {
        request = request.header(*name, value);
    }
    let timeout = out.limits.timeout;
    let mut response = match (&out.request.body, out.request.method) {
        (None, Method::Get | Method::Delete) => request
            .body(())?
            .with_agent(agent)
            .configure()
            .timeout_global(timeout)
            .run()?,
        // The others need a body, even if it is empty
        (body, _) => request
            .body(body.as_deref().unwrap_or_default())?
            .with_agent(agent)
            .configure()
            .timeout_global(timeout)
            .run()?,
    };

    let mut headers = Vec::new();
    for (name, value) in response.headers() {
        // The session ID of a VIM login is in a header
        if let Ok(value) = value.to_str() {
            headers.push((name.to_string(), value.to_string()));
        }
    }
    let mut answer = Response::new(response.status().as_u16(), headers, out.limits);
    let mut reader = response.body_mut().as_reader();
    let mut chunk = [0; 8192];
    loop {
        let length = reader.read(&mut chunk)?;
        // `push` returns false when the answer is longer than the limit
        if length == 0 || !answer.push(&chunk[..length]) {
            return Ok(answer);
        }
    }
}

fn new_agent() -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .disable_verification(true)
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        // A redirect could carry the session to another host
        .max_redirects(0)
        // The libraries read the server's errors themselves
        .http_status_as_error(false)
        .build()
        .new_agent()
}

/// From here on it is the same code as with any other HTTP stack.
async fn show(conn: &Connection, username: &str, password: &str, vm_name: &str) -> Result<()> {
    conn.login(&Credentials::password(username, password))
        .await?;
    let auto = vc_auto::Client::from_connection(conn).await?;
    let vim = ClientBuilder::from_connection(conn)
        // Used only before vCenter 8.0 U3, which needs a second login
        .basic_authn(username, password)
        .transport(TransportMode::Auto)
        .build()
        .await?;

    let id = find_vm(&auto, vm_name).await?;
    // Both at the same time. `try_join!` needs no runtime.
    let (state, tags) = tokio::try_join!(state(&vim, &id), tags(&auto, &id))?;
    println!("{vm_name} ({id})");
    println!("  power state: {state}");
    println!("  tags:        {tags}");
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

/// From the VIM API.
async fn state(vim: &Arc<Client>, id: &str) -> Result<String> {
    let runtime = VirtualMachine::new(vim.clone(), id).runtime().await?;
    Ok(format!("{:?}", runtime.power_state))
}

/// From the Automation API.
async fn tags(auto: &vc_auto::Client, id: &str) -> Result<String> {
    let vm = DynamicId::new("VirtualMachine", id);
    let mut names = Vec::new();
    for tag in TagAssociation::new(auto).list_attached_tags(&vm).await? {
        names.push(Tag::new(auto).get(&tag).await?.name);
    }
    names.sort();
    Ok(if names.is_empty() {
        "none".to_string()
    } else {
        names.join(", ")
    })
}

fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    env_logger::init();
    let server = env::var("VIM_SERVER").context("VIM_SERVER")?;
    let username = env::var("VIM_USERNAME").context("VIM_USERNAME")?;
    let password = env::var("VIM_PASSWORD").context("VIM_PASSWORD")?;
    let vm_name = env::var("VM_NAME").context("VM_NAME, for example 'router1'")?;

    let agent = new_agent();
    let outbox = Outbox::new();
    let conn = Connection::builder(&server)
        .transport(outbox.clone())
        .app_details(env!("CARGO_BIN_NAME"), env!("CARGO_PKG_VERSION"))
        .build()?;

    let result = drive(&outbox, &agent, show(&conn, &username, &password, &vm_name));
    // Always close: dropping the connection can't log out, because nobody would send the request
    drive(&outbox, &agent, conn.close())?;
    result
}
