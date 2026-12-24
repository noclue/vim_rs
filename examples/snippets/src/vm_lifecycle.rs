//! # VM lifecycle (vSphere Automation API, blocking)
//!
//! Clones a VM as a task and waits for it, changes the clone's CPU and memory, reads its disks,
//! provokes a name conflict, then deletes the clone.
//!
//! This uses the `vc_auto` crate with the blocking `ureq` client: no async runtime.
//!
//! ## Required environment variables
//! - `VIM_SERVER`: vCenter host name (e.g. `vc.example.com`)
//! - `VIM_USERNAME`: username
//! - `VIM_PASSWORD`: password
//! - `VM_NAME`: name of the VM to clone. Pick a small one: all its disks are copied.
//!
//! ## Optional environment variables
//! - `CLONE_NAME`: name of the clone (default `<VM_NAME>-lifecycle`). The sample stops if a VM
//!   already has this name.
//! - `API_RELEASES`: comma-separated releases this program offers to `hello`, newest first
//!   (default `9.1.2.0,8.0.3.0`). vCenter picks the newest one it supports.
//!
//! ## Notes
//! - The source VM is only read. The clone goes to the same folder, host and datastore, and is
//!   never powered on.
//! - The clone is deleted at the end, also when a step fails. It stays behind if you interrupt
//!   the program, or if the program loses track of the clone task. In the second case it says so.
//! - TLS certificates aren't checked, as in the other snippets. Don't do that in production.
//! - Requires the privileges to clone, reconfigure and delete VMs.
//!
//! ## Typical uses
//!
//! Provisioning VMs from a golden image, and running any `..._task` operation to completion.

use anyhow::{Context, Result, anyhow, bail, ensure};
use miniserde::json::Value;
use std::collections::BTreeMap;
use std::env;
use std::thread::sleep;
use std::time::{Duration, Instant};
use vc_auto::api::cis::task::{Info, Status};
use vc_auto::api::cis::tasks::{GetOptions, GetSpec};
use vc_auto::api::cis::{Session, Tasks};
use vc_auto::api::vcenter::system::HelloSpec;
use vc_auto::api::vcenter::vm::hardware::{Cpu, Disk, Memory, cpu, memory};
use vc_auto::api::vcenter::vm::{self, CloneSpec};
use vc_auto::api::vcenter::{System, Vm};
use vc_auto::{ApiRelease, Auth, Error, ErrorType, UreqClient};

const POLL_INTERVAL: Duration = Duration::from_secs(2);
const TASK_TIMEOUT: Duration = Duration::from_secs(30 * 60);

fn main() -> Result<()> {
    let _ = dotenvy::dotenv();
    let server = env::var("VIM_SERVER").context("VIM_SERVER env var not set")?;
    let username = env::var("VIM_USERNAME").context("VIM_USERNAME env var not set")?;
    let password = env::var("VIM_PASSWORD").context("VIM_PASSWORD env var not set")?;
    let vm_name = env::var("VM_NAME").context("VM_NAME env var not set")?;
    let clone_name = env::var("CLONE_NAME").unwrap_or_else(|_| format!("{vm_name}-lifecycle"));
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

    let hello = System::new(&client).hello(&HelloSpec::new(offered))?;
    println!("API release {}", hello.api_release);
    let client = client.with_api_release(ApiRelease::new(&hello.api_release)?);

    let source = match find_vms(&client, &vm_name)?.as_slice() {
        [id] => id.clone(),
        [] => bail!("No VM is named '{vm_name}'"),
        found => bail!("{} VMs are named '{vm_name}'", found.len()),
    };
    if !find_vms(&client, &clone_name)?.is_empty() {
        bail!("A VM named '{clone_name}' already exists. Set CLONE_NAME to another name");
    }

    // Everything we create goes in here, and only that is deleted.
    let mut created = Vec::new();
    let outcome = exercise(&client, &source, &clone_name, &mut created);
    let mut leftovers = Vec::new();
    for id in &created {
        match delete(&client, id) {
            Ok(()) => println!("Deleted {id}"),
            Err(e) => {
                eprintln!("Could not delete {id}: {e:#}");
                leftovers.push(id.as_str());
            }
        }
    }
    outcome?;
    if !leftovers.is_empty() {
        bail!("Delete these VMs yourself: {}", leftovers.join(", "));
    }
    Ok(())
}

fn exercise(
    client: &UreqClient,
    source: &str,
    clone_name: &str,
    created: &mut Vec<String>,
) -> Result<()> {
    let spec = CloneSpec {
        power_on: Some(false),
        ..CloneSpec::new(source, clone_name)
    };

    // The `_task` twin of an operation returns a task ID at once instead of holding the
    // connection open until the work is done.
    let task = Vm::new(client).clone_task(&spec).context("clone failed")?;
    println!("Cloning {source} to '{clone_name}', task {task}");
    let clone = match wait(client, &task)
        .with_context(|| format!("lost track of task {task}, look for a VM named '{clone_name}'"))?
    {
        Outcome::Succeeded(Some(Value::String(id))) => local_id(&id),
        Outcome::Succeeded(_) => bail!("the task has no VM ID. Delete '{clone_name}' yourself"),
        Outcome::Failed(error) => bail!("clone failed: {}", error.unwrap_or_default()),
    };
    created.push(clone.clone());
    println!("Created {clone}");

    change_cpu(client, &clone)?;
    change_memory(client, &clone)?;
    read_disks(client, &clone)?;
    name_conflict(client, &spec, created)
}

/// PATCH sends only the fields that are set, so the others must keep their values.
fn change_cpu(client: &UreqClient, vm: &str) -> Result<()> {
    let cpus = Cpu::new(client);
    let before = cpus.get(vm)?;
    // The count must be a multiple of the cores per socket
    let count = before.count + before.cores_per_socket;
    cpus.update(
        vm,
        &cpu::UpdateSpec {
            count: Some(count),
            ..Default::default()
        },
    )
    .context("CPU update failed")?;
    let after = cpus.get(vm)?;
    ensure!(after.count == count, "CPU count is {}", after.count);
    ensure!(
        (
            after.cores_per_socket,
            after.hot_add_enabled,
            after.hot_remove_enabled
        ) == (
            before.cores_per_socket,
            before.hot_add_enabled,
            before.hot_remove_enabled
        ),
        "the CPU update changed more than the count"
    );
    println!("CPUs: {} -> {count}, nothing else changed", before.count);
    Ok(())
}

fn change_memory(client: &UreqClient, vm: &str) -> Result<()> {
    let memories = Memory::new(client);
    let before = memories.get(vm)?;
    let size = before.size_mib + 256;
    memories
        .update(
            vm,
            &memory::UpdateSpec {
                size_mib: Some(size),
                ..Default::default()
            },
        )
        .context("memory update failed")?;
    let after = memories.get(vm)?;
    ensure!(after.size_mib == size, "memory is {} MiB", after.size_mib);
    ensure!(
        after.hot_add_enabled == before.hot_add_enabled,
        "the memory update changed more than the size"
    );
    println!(
        "Memory: {} -> {size} MiB, nothing else changed",
        before.size_mib
    );
    Ok(())
}

fn read_disks(client: &UreqClient, vm: &str) -> Result<()> {
    let disks = Disk::new(client);
    let found = disks.list(vm)?;
    println!("{} disks", found.len());
    for summary in found {
        let disk = disks.get(vm, &summary.disk)?;
        let mib = disk.capacity.unwrap_or(0) / (1024 * 1024);
        println!(
            "  {}: {} on {:?}, {mib} MiB",
            summary.disk, disk.label, disk.r#type
        );
    }
    Ok(())
}

/// Clones to the same name again, which must fail. The plain operation reports that as an HTTP
/// error. The task can also be accepted first and fail later.
fn name_conflict(client: &UreqClient, spec: &CloneSpec, created: &mut Vec<String>) -> Result<()> {
    let vms = Vm::new(client);
    match vms.clone(spec) {
        Err(e) if e.error_type() == Some(&ErrorType::AlreadyExists) => {
            println!(
                "Same name again: AlreadyExists, HTTP {}",
                e.status().unwrap_or(0)
            );
        }
        Err(e) => return Err(e).context("expected AlreadyExists for a duplicate name"),
        Ok(id) => {
            created.push(local_id(&id));
            bail!("vCenter accepted a duplicate name");
        }
    }

    match vms.clone_task(spec) {
        Err(e) if e.error_type() == Some(&ErrorType::AlreadyExists) => {
            println!("Same name again as a task: refused at once with AlreadyExists");
        }
        Err(e) => return Err(e).context("expected AlreadyExists for a duplicate name"),
        Ok(task) => match wait(client, &task)? {
            Outcome::Failed(error) => println!(
                "Same name again as a task: accepted, then failed with {}",
                error.unwrap_or_else(|| "no error details".to_string())
            ),
            Outcome::Succeeded(id) => {
                if let Some(Value::String(id)) = id {
                    created.push(local_id(&id));
                }
                bail!("vCenter accepted a duplicate name");
            }
        },
    }
    Ok(())
}

/// Strips the vCenter GUID from a VM ID: `vm-42:<guid>` becomes `vm-42`.
///
/// Works around a vCenter bug, seen on 8.0.3: the clone task's result leaks the long form, which
/// is internal to vCenter. The public API should only show the short one, and deleting a VM by
/// its long ID fails with `NotFound`.
fn local_id(id: &str) -> String {
    id.split_once(':').map_or(id, |(id, _)| id).to_string()
}

enum Outcome {
    Succeeded(Option<Value>),
    Failed(Option<String>),
}

/// Polls a task until it ends. An error means its outcome is unknown.
fn wait(client: &UreqClient, task: &str) -> Result<Outcome> {
    let deadline = Instant::now() + TASK_TIMEOUT;
    // The result isn't needed until the task is done
    let mut info = poll(client, task, true, deadline)?;
    while !matches!(info.status, Status::Succeeded | Status::Failed) {
        if Instant::now() > deadline {
            bail!("still {:?} after {TASK_TIMEOUT:?}", info.status);
        }
        sleep(POLL_INTERVAL);
        info = poll(client, task, true, deadline)?;
    }
    if info.status == Status::Failed {
        return Ok(Outcome::Failed(info.error.as_ref().map(describe)));
    }
    // vCenter 8.0.3 accepts `exclude_result` but ignores it for this clone task, which vpxd runs.
    // Other vCenter services run tasks too, such as the content library. We haven't checked those.
    if info.result.is_some() {
        println!("Note: vCenter ignored exclude_result for this task (seen on 8.0.3)");
    }
    Ok(Outcome::Succeeded(
        poll(client, task, false, deadline)?.result,
    ))
}

/// Reads the task once. Retries while vCenter can't be reached, because giving up would leave
/// the clone behind.
fn poll(client: &UreqClient, task: &str, exclude_result: bool, deadline: Instant) -> Result<Info> {
    let options = GetOptions {
        spec: Some(GetSpec {
            exclude_result: Some(exclude_result),
            ..Default::default()
        }),
    };
    loop {
        match Tasks::new(client).get(task, &options) {
            Ok(info) => return Ok(info),
            Err(e) if Instant::now() < deadline && is_transient(&e) => {
                eprintln!("Retrying: {e}");
                sleep(POLL_INTERVAL);
            }
            Err(e) => return Err(e.into()),
        }
    }
}

fn is_transient(error: &Error) -> bool {
    matches!(error, Error::Transport(_)) || error.status() == Some(503)
}

/// A failed task carries its error as plain JSON, not as a typed `Error`.
fn describe(error: &BTreeMap<String, Value>) -> String {
    let kind = match error.get("error_type") {
        Some(Value::String(kind)) => kind.as_str(),
        _ => "an error without a type",
    };
    let message = match error.get("messages") {
        Some(Value::Array(messages)) => messages.iter().find_map(|m| match m {
            Value::Object(m) => match m.get("default_message") {
                Some(Value::String(text)) => Some(text.as_str()),
                _ => None,
            },
            _ => None,
        }),
        _ => None,
    };
    match message {
        Some(message) => format!("{kind}: {message}"),
        None => kind.to_string(),
    }
}

/// Deletes a VM and checks that it's gone.
fn delete(client: &UreqClient, id: &str) -> Result<()> {
    let vms = Vm::new(client);
    vms.delete(id)?;
    match vms.get(id) {
        Err(e) if e.error_type() == Some(&ErrorType::NotFound) => Ok(()),
        Err(e) => Err(anyhow!(e).context("deleted, but the check failed")),
        Ok(_) => bail!("it's still there"),
    }
}

/// VM names are unique only within a folder, so there can be several.
fn find_vms(client: &UreqClient, name: &str) -> Result<Vec<String>> {
    let found = Vm::new(client).list(&vm::ListOptions {
        names: vec![name.to_string()],
        ..Default::default()
    })?;
    Ok(found.into_iter().map(|vm| vm.vm).collect())
}

struct Logout(UreqClient);

impl Drop for Logout {
    fn drop(&mut self) {
        if let Err(e) = Session::new(&self.0).delete() {
            eprintln!("Logout failed: {e}");
        }
    }
}
