//! # Watch VMs and tasks without `async`
//!
//! One [`HubPoller`](vim_rs::blocking::hub::HubPoller) keeps a cache of all VMs up to date and
//! waits for a task at the same time, with a single long poll. It has no thread of its own: the
//! `for` loop below drives it.
//!
//! The task is a search for a datastore folder that doesn't exist. It changes nothing and must
//! fail, which shows how task errors look like. Rename or power on a VM while this runs to see
//! updates.
//!
//! ## Requirements
//!
//! - `VIM_SERVER`, `VIM_USERNAME` and `VIM_PASSWORD`, for example in `.env`.
//! - `WATCH_SECONDS`: how long to watch. Default: 60.
//! - TLS certificates aren't checked, as in the other snippets. Don't do that in production.
//!
//! ## Typical uses
//!
//! Agents and integrations that react to changes and have no async runtime.

use anyhow::{Context, Result};
use std::env;
use std::time::{Duration, Instant};
use vim_rs::blocking::hub::{HubBuilder, HubPoller};
use vim_rs::blocking::{Client, ClientBuilder, HostDatastoreBrowser, ObjectRetriever};
use vim_rs::core::client::TransportMode;
use vim_rs::core::pc_cache::{CacheAction, ObjectCache, ObjectCacheListener};
use vim_rs::{vim_retrievable, vim_updatable};

vim_updatable!(
    struct Vm: VirtualMachine {
        name = "name",
        power_state = "runtime.power_state",
    }
);

vim_retrievable!(
    struct Store: Datastore {
        name = "name",
        browser = "browser",
        accessible = "summary.accessible",
    }
);

struct Print;

impl ObjectCacheListener<Vm> for Print {
    fn on_new(&mut self, vm: &Vm) -> CacheAction {
        println!("found    {:<40} {:?}", vm.name, vm.power_state);
        CacheAction::Keep
    }

    fn on_update(&mut self, vm: &Vm) -> CacheAction {
        println!("changed  {:<40} {:?}", vm.name, vm.power_state);
        CacheAction::Keep
    }

    fn on_remove(&mut self, vm: Vm) {
        println!("removed  {}", vm.name);
    }
}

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
        .transport(TransportMode::Auto)
        .build()?;
    let mut hub = HubBuilder::new(&client).poller()?;
    let result = watch(&client, &mut hub);
    // First the hub, which still needs the session
    hub.shutdown()?;
    client.close()?;
    println!("Shut down and logged out");
    result
}

fn watch(client: &Client, hub: &mut HubPoller) -> Result<()> {
    let root = &client.service_content().root_folder;
    let vms = ObjectCache::new_with_listener(Box::new(Print));
    hub.add_container_cache(Box::new(vms), root)?;

    let seconds = env::var("WATCH_SECONDS").ok().and_then(|s| s.parse().ok());
    let end = Instant::now() + Duration::from_secs(seconds.unwrap_or(60));
    hub.poll(Duration::from_secs(10))?;

    let stores: Vec<Store> = ObjectRetriever::new(client)?.retrieve_objects_from_container(root)?;
    let mut task = None;
    if let Some(store) = stores.iter().find(|store| store.accessible) {
        let browser = HostDatastoreBrowser::new(client, &store.browser.value);
        let path = format!("[{}] no-such-folder-vim-rs", store.name);
        task = Some(hub.watch(browser.search_datastore_task(&path, None)?)?);
        println!("Watching a task that will fail");
    }

    while Instant::now() < end {
        // Returns when something changed, or after 10 seconds. Keeps retrying for 5 minutes if
        // the server can't be reached.
        hub.poll(Duration::from_secs(10))?;
        match task.as_mut().and_then(|task| task.take()) {
            Some(Ok(_)) => println!("The task succeeded"),
            Some(Err(error)) => println!("The task failed: {error}"),
            None => {}
        }
    }
    Ok(())
}
