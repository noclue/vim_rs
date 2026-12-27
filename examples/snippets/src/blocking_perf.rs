//! # Performance counters without `async`
//!
//! Prints CPU and memory usage of all powered-on VMs with
//! [`vim_rs::blocking::perf`](vim_rs::blocking::perf), a few times in a row. The loop is a plain
//! `for` with `std::thread::sleep`.
//!
//! ## Requirements
//!
//! - `VIM_SERVER`, `VIM_USERNAME` and `VIM_PASSWORD`, for example in `.env`.
//! - `PERF_TICKS` is the number of rounds. Default: 2, about 20 seconds apart.
//! - TLS certificates aren't checked, as in the other snippets. Don't do that in production.
//!
//! ## Typical uses
//!
//! Collectors and monitoring plugins that have no async runtime.

use anyhow::{Context, Result};
use std::env;
use std::thread::sleep;
use vim_rs::blocking::perf::PerfClient;
use vim_rs::blocking::{Client, ClientBuilder, ObjectRetriever};
use vim_rs::core::client::TransportMode;
use vim_rs::perf::Interval;
use vim_rs::perf::metrics::by_entity::virtual_machine::{cpu, mem};
use vim_rs::types::enums::VirtualMachinePowerStateEnum::PoweredOn;
use vim_rs::types::structs::ManagedObjectReference;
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
        .transport(TransportMode::Auto)
        .build()?;
    let result = print_usage(&client);
    client.close()?;
    result
}

fn print_usage(client: &Client) -> Result<()> {
    let root = &client.service_content().root_folder;
    let mut vms: Vec<Vm> = ObjectRetriever::new(client)?.retrieve_objects_from_container(root)?;
    vms.retain(|vm| vm.power_state == PoweredOn);
    let ids: Vec<ManagedObjectReference> = vms.iter().map(|vm| vm.id.clone()).collect();
    let Some(first) = ids.first() else {
        println!("No VM is powered on");
        return Ok(());
    };

    let perf = PerfClient::new(client)?;
    let period = perf.realtime_refresh_rate(first)?;
    // Counter names are looked up once, and the query can be sent again and again
    let query = perf
        .prepare()
        .metric(cpu::USAGE_AVERAGE)
        .metric(mem::USAGE_AVERAGE)
        .interval(Interval::Realtime)
        .latest(1)
        .build();
    let ticks = env::var("PERF_TICKS").ok().and_then(|n| n.parse().ok());
    for tick in 0..ticks.unwrap_or(2) {
        if tick > 0 {
            sleep(period);
        }
        let result = query.fetch(&ids)?;
        println!("{:<40} {:>10} {:>10}", "VM", "CPU", "Memory");
        for vm in &vms {
            // A VM without samples has no values
            let entity = result.entity(&vm.id);
            let cpu = entity
                .and_then(|e| e.series(cpu::USAGE_AVERAGE)?.scaled().last())
                .map_or("-".to_string(), |sample| sample.value.to_string());
            let mem = entity
                .and_then(|e| e.series(mem::USAGE_AVERAGE)?.scaled().last())
                .map_or("-".to_string(), |sample| sample.value.to_string());
            println!("{:<40} {cpu:>10} {mem:>10}", vm.name);
        }
    }
    Ok(())
}
