# VMware vSphere API client for Rust

`vim_rs` is a type-safe client for the VMware vSphere VI JSON API: async, [blocking](#without-async), or [sans I/O](#sans-io), where your own code sends the requests. SOAP/XML is an optional experimental transport for direct ESXi connectivity. Types are generated from the vSphere 9.1 OpenAPI spec, and the original VIM documentation is rendered as rustdoc.

This page is the user guide. The project overview and the EuroRust 2025 talk are in the [repository README](https://github.com/noclue/vim_rs/blob/main/README.md). Why the types look the way they do is in [vim_rs/docs](https://github.com/noclue/vim_rs/tree/main/vim_rs/docs). Release notes are in [CHANGELOG.md](https://github.com/noclue/vim_rs/blob/main/CHANGELOG.md), and there is a [migration guide from 0.7](https://github.com/noclue/vim_rs/blob/main/docs/MIGRATION_0.7_TO_0.8.md).

```toml
vim_rs = "0.8"
```

## Connect

```rust
use vim_rs::core::ClientBuilder;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = ClientBuilder::new("vcenter.example.com")
        .basic_authn("administrator@vsphere.local", "password")
        .app_details(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
        .insecure(true) // self-signed certificates
        .build()
        .await?;

    // client: Arc<Client> — clone it to share the session
    client.close().await?;
    Ok(())
}
```

`.app_details` names your application so sessions can be identified in the vCenter UI and through SessionManager.

`build()` returns `Arc<Client>` with a live session and service content already loaded. Clone the `Arc` to pass it around. The `vim_rs` handle is cheap to clone. To reuse one `reqwest::Client` for several sessions, see [below](#tls-and-your-own-http-client).

### Session lifetime

Call `client.close().await` when the session should end. `close` is non-consuming and idempotent: other `Arc` clones may still exist, and a second `close` returns `Ok` without sending another Logout.

If `close` was never called, dropping the last user of the connection still logs out on a multi-thread Tokio runtime. On a `current_thread` runtime it logs a warning and does not log out. Stop PropertyCollector waiters and destroy caches before `close`. Details: [CLIENT.md](https://github.com/noclue/vim_rs/blob/main/vim_rs/docs/CLIENT.md).

## TLS and your own HTTP client

By default the **`default-client`** feature is on. It enables `reqwest/default`, which on reqwest 0.13 means **rustls** (not OpenSSL), plus `charset`, `http2`, and `system-proxy`.

To pick a TLS stack yourself — native-tls / OpenSSL, or rustls with the **ring** provider — disable default features, enable **`reqwest`**, and pass a `reqwest::Client` to `ClientBuilder::http_client`. `insecure()` isn't available then. For self-signed certificates, set `danger_accept_invalid_certs` and `danger_accept_invalid_hostnames` on the reqwest builder (the same effect as `.insecure(true)`).

```toml
vim_rs = { version = "0.8", default-features = false, features = ["reqwest"] }
reqwest = { version = "0.13", default-features = false, features = ["rustls"] }
# Often useful, and present when default-client is on: "charset", "http2", "system-proxy"
```

```rust
use vim_rs::core::ClientBuilder;

let http = reqwest::Client::builder().build()?;
let client = ClientBuilder::new("vcenter.example.com")
    .http_client(http)
    .basic_authn("administrator@vsphere.local", "password")
    .app_details(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
    .build()
    .await?;
```

The same client works for SOAP/XML, with the `vim_rs` feature **`xml`** and `.transport(TransportMode::Soap)`. It needs no cookie store.

For another HTTP library, leave out the feature `reqwest`, implement [`vim_rs::vc_core::Transport`](https://github.com/noclue/vim_rs/blob/main/vc_core/README.md#your-own-http-stack), and pass it to `ClientBuilder::http_transport`. `TaskTracker` needs the feature `reqwest`.

[`tls_rustls_only`](https://github.com/noclue/vim_rs/tree/main/tls_rustls_only) is an OpenSSL-free graph: `rustls-no-provider` plus a separate `rustls` crate with the **ring** provider, instead of `features = ["rustls"]` alone.

To confirm OpenSSL is absent, run `cargo tree -i openssl-sys` from your crate. Cargo then prints `error: package ID specification 'openssl-sys' did not match any packages` and exits 101. That message means the inverse query found nothing. If `openssl-sys` were present, the command would print a tree rooted at that package.

## Without async

With the feature **`ureq`**, `vim_rs::blocking` has the same types and methods without `async`:

```toml
vim_rs = { version = "0.8", default-features = false, features = ["ureq"] }
```

```rust
use vim_rs::blocking::{ClientBuilder, ObjectRetriever, VirtualMachine};
use vim_rs::vim_retrievable;

vim_retrievable!(
    struct Vm: VirtualMachine {
        name = "name",
        power_state = "runtime.power_state",
    }
);

let client = ClientBuilder::new("vcenter.example.com")
    .app_details(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
    .basic_authn("administrator@vsphere.local", "password")
    .build()?;
println!("{}", VirtualMachine::new(&client, "vm-42").name()?);

let root = &client.service_content().root_folder;
let vms: Vec<Vm> = ObjectRetriever::new(&client)?.retrieve_objects_from_container(root)?;
for vm in vms {
    println!("{} is {:?}", vm.name, vm.power_state);
}
client.close()?;
```

- Structs from `vim_retrievable!` and `vim_updatable!` work with both APIs.
- `ureq` trusts Mozilla's certificates, not the system's. For a private CA, set `root_certs` on your own agent and pass it to `ClientBuilder::agent`.
- For another HTTP library, use the feature `blocking` and implement `BlockingTransport`.
- Don't call it inside an `async fn`: it blocks the thread.
- `TaskTracker` and the [update hub](#update-hub) do their background work in threads.
- With the feature `perf`, performance queries are in `vim_rs::blocking::perf`.

## Sans I/O

`vim_rs` also works without any HTTP library. It puts its requests into an `Outbox`, and your code sends them and passes in the answers. That suits simulators, plugins that must send through their host, and event loops that already exist.

```toml
vim_rs = { version = "0.8", default-features = false }
```

```rust
use vim_rs::core::ClientBuilder;
use vim_rs::vc_core::sans_io::{Flow, Outbox};

let outbox = Outbox::new();
let mut flow = Flow::new(
    ClientBuilder::new("vcenter.example.com")
        .http_transport(outbox.clone())
        .basic_authn("administrator@vsphere.local", "password")
        .build(),
);
let client = loop {
    if let Some(result) = flow.step() {
        break result?;
    }
    for out in outbox.take_requests() {
        // Your code: sends `out.request` to `out.origin`.
        let answer = send(&out);
        outbox.reply(out.id, answer);
    }
};
```

- Run every other call in a `Flow` the same way. The types and methods are those of the async API, and no runtime is needed.
- `TaskTracker` and `Hub::spawn` need tokio. For tasks and updates, use `HubBuilder::poller`.
- Close the client yourself: dropping it can't log out.

A complete program is [`sans_io_both_apis.rs`](https://github.com/noclue/vim_rs/blob/main/examples/snippets/src/sans_io_both_apis.rs).

## One connection for both APIs

[`vc_auto`](https://github.com/noclue/vim_rs/blob/main/vc_auto/README.md), the client for the vSphere Automation API, can share the connection. From vCenter 8.0 U3 both then use one session, and closing either client closes both.

```rust
// VIM first
let auto = vc_auto::Client::from_connection(&client.connection()).await?;

// Automation first
let conn = vim_rs::vc_core::Connection::builder("vcenter.example.com").build()?;
conn.login(&credentials).await?;
let client = vim_rs::core::Client::from_connection(&conn).await?;
```

Older servers need a second session: `ClientBuilder::from_connection(&conn).basic_authn(user, password)` logs in only if needed. The programs [`both_apis.rs`](https://github.com/noclue/vim_rs/blob/main/examples/snippets/src/both_apis.rs) and `blocking_both_apis.rs` show both orders, for all versions.

## Wire logging

Wire logging is off by default. It uses its own log targets so transport lines can be filtered separately from the rest of the application.

```rust
use vim_rs::core::ClientBuilder;
use vim_rs::WireLoggingMode;

let client = ClientBuilder::new("vcenter.example.com")
    .basic_authn("administrator@vsphere.local", "password")
    .app_details(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
    .wire_logging(WireLoggingMode::Summary)
    .build()
    .await?;
```

- **`Off`** — no dedicated wire lines (default).
- **`Summary`** — method, path, size, HTTP status, and duration at `log::Level::Debug`. Start here when a call fails.
- **`Detailed`** — may include bodies at `log::Level::Trace` for non-session traffic. **`SessionManager`** calls (login, logout, session APIs) stay summary-only. Credentials are never logged.

Targets are **`vim_rs::wire::json`** and **`vim_rs::wire::soap`**. Prefer a target filter over a global `trace`:

- `RUST_LOG=vim_rs::wire::json=debug`
- `RUST_LOG=vim_rs::wire::soap=debug`
- `RUST_LOG=vim_rs::wire::json=trace` for JSON bodies, where they are allowed

Detailed logs get large. Use them for a short debugging session.

## Managed objects

VIM is a remote object API. A stub needs the session, the managed-object type, and an id. Root objects live on service content. `PropertyCollector` is always present; other references are optional.

```rust
let content = client.service_content();
let property_collector = PropertyCollector::new(client.clone(), &content.property_collector.value);
```

Stubs in `vim_rs::mo` store `Arc<dyn VimClient>`. `Client` implements that trait, so `client.clone()` is the usual argument. The facade itself is described in [CLIENT.md](https://github.com/noclue/vim_rs/blob/main/vim_rs/docs/CLIENT.md).

Properties and methods are both remote calls. Properties take no parameters.

```rust
let events = collector.read_next_events(10).await?;
let vms = view.view().await?;
```

## Property retrieval

`vim_retrievable!` and `vim_updatable!` are exported from `vim_rs`. You do not need a direct `vim_macros` dependency.

### One-shot retrieval

`vim_retrievable!` declares a struct whose fields are property paths, then loads every matching object in one call:

```rust
use vim_rs::vim_retrievable;
use vim_rs::core::pc_retrieve::ObjectRetriever;

vim_retrievable!(
    struct Host: HostSystem {
        name = "name",
        power_state = "runtime.power_state",
        connected = "runtime.connection_state",
        cpu_usage = "summary.quick_stats.overall_cpu_usage",
        memory_usage = "summary.quick_stats.overall_memory_usage",
        uptime = "summary.quick_stats.uptime",
    }
);

async fn print_hosts(client: &Arc<Client>) -> Result<()> {
    let retriever = ObjectRetriever::new(client.clone())?;

    let hosts: Vec<Host> = retriever
        .retrieve_objects_from_container(&client.service_content().root_folder)
        .await?;

    for host in hosts {
        println!("Host {} is {:?}", host.name, host.power_state);
    }
    Ok(())
}
```

[`retrieve_object`](https://docs.rs/vim_rs/latest/vim_rs/core/pc_retrieve/struct.ObjectRetriever.html#method.retrieve_object) loads one managed object by reference and does not create a `ContainerView` or `ListView`:

```rust
let one: Option<Host> = retriever.retrieve_object(&host_moref).await?;
```

`retrieve_objects_from_list` loads an explicit list of ids.

A trailing `?` on a path forces `Option<T>` even when the spec marks the property required, for example `effective_cpu = "summary.effective_cpu"?`. Simulators, and occasionally real hosts, omit fields the spec calls mandatory. Without `?`, `TryFrom` fails and the whole row is skipped. More on that under [vcsim](#govc-vcsim).

### Continuous monitoring

`vim_updatable!` plus `CacheManager` keeps a local replica through `PropertyCollector::wait_for_updates_ex`:

```rust
vim_updatable!(
    struct VmDetails: VirtualMachine {
        name = "name",
        power_state = "runtime.power_state",
    }
);

impl Display for VmDetails {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "VM ({}): {} with power state: {:?}", self.id.value, self.name, self.power_state
        )
    }
}

struct ChangeListener {}

impl ObjectCacheListener<VmDetails> for ChangeListener {
    fn on_new(&mut self, obj: &VmDetails) -> CacheAction {
        info!("New VM: {}", obj);
        CacheAction::Keep
    }

    fn on_update(&mut self, obj: &VmDetails) -> CacheAction {
        info!("VM updated: {}", obj);
        CacheAction::Keep
    }

    fn on_remove(&mut self, obj: VmDetails) {
        info!("VM removed: {}", obj);
    }
}

async fn monitor_vms(client: &Arc<Client>) -> Result<(), Error> {
    let cache = Box::new(ObjectCache::new_with_listener(Box::new(ChangeListener {})));
    let mut manager = CacheManager::new(client.clone())?;
    let mut monitor = manager.create_monitor()?;

    manager.add_container_cache(cache, &client.service_content().root_folder).await?;

    let start = Instant::now();
    loop {
        let updates = monitor.wait_updates(10).await?;
        if let Some(updates) = updates {
            manager.apply_updates(updates)?;
        }
        if start.elapsed().as_secs() > 60 {
            break;
        }
    }

    manager.destroy().await?;
    Ok(())
}
```

`CacheManager::add_list_cache` watches a fixed set of objects. For govc vcsim, call `manager.set_cancel_wait_on_filter_change(true)` before the loop when caches are added or removed during a long poll. See [vcsim](#govc-vcsim).

Destroy the cache manager before `client.close()`.

## Update hub

`core::hub` does the same with less code of yours: one long poll for any number of caches and tasks. It retries during short outages, starts over when the server lost track, and removes its objects at the end.

```rust
use std::sync::RwLock;
use vim_rs::core::hub::{Hub, HubStatus};
use vim_rs::core::tasks::TaskTracker;

vim_updatable!(
    struct Vm: VirtualMachine {
        name = "name",
    }
);

let root = &client.service_content().root_folder;
let hub = Hub::builder(client.clone()).spawn()?;               // a tokio task
let vms = Arc::new(RwLock::new(ObjectCache::<Vm>::new()));
hub.add_container_cache(Box::new(ReadWriteCacheProxy::new(vms.clone())), root).await?;
let task_tracker = TaskTracker::with_hub(&hub);              // shares the poll

let mut changes = hub.changes();
loop {
    match changes.next().await {                             // once per batch of updates
        HubStatus::Working => println!("{} VMs", vms.read().unwrap().len()),
        HubStatus::Retrying { since, error } => println!("offline since {since:?}: {error}"),
        HubStatus::Ended(result) => break result?,
        _ => {}
    }
}
```

- `vim_rs::blocking::hub` has the same without `async`: `run_in_threads()` in place of `spawn()`.
- `poller()` gives you a hub without a task or thread, which works while you call `poll`. See [`blocking_hub.rs`](https://github.com/noclue/vim_rs/blob/main/examples/snippets/src/blocking_hub.rs).
- `Cache::on_synced` tells when the first complete state has arrived, so you can tell "loading" from "empty".
- For the simulator, set [`for_vcsim`](#govc-vcsim).
- Call `hub.shutdown()` before `client.close()`.

## Tasks

Methods named `*_Task` return a `Task` managed object. `TaskTracker` waits for them through PropertyCollector. Create one tracker per client and reuse it.

```rust
use vim_rs::core::tasks::TaskTracker;
use vim_rs::mo::VirtualMachine;

async fn rename_vm(client: Arc<Client>, vm_ref: ManagedObjectReference, new_name: &str) -> Result<()> {
    let task_tracker = TaskTracker::new(client.clone());

    let vm = VirtualMachine::new(client.clone(), &vm_ref.value);
    let task_ref = vm.rename_task(new_name).await?;

    task_tracker.wait::<()>(task_ref).await?;
    Ok(())
}
```

**`wait::<T>()`** deserializes the task result with the active transport (`miniserde` for JSON, SOAP when XML is selected):

```rust
task_tracker.wait::<()>(rename_task).await?;

let new_vm: ManagedObjectReference = task_tracker.wait(clone_task).await?;
```

**`wait_any()`** returns the raw `VimAny` and skips a typed conversion:

```rust
let result: Option<VimAny> = task_tracker.wait_any(task_ref).await?;
match result {
    None => println!("Task completed with no return value"),
    Some(VimAny::Value(v)) => println!("Primitive result: {:?}", v),
    Some(VimAny::Object(o)) => println!("Object result: {:?}", o.data_type()),
}
```

- The first wait starts the background work, and further tasks join the same request. It stops when every task has finished. The tracker's objects stay on the server for another 30 seconds, for the next task.
- Short network outages are retried for up to 5 minutes.
- Wait soon after you start a task: vCenter forgets finished ones after a while, and then you get `ErrorKind::TaskNotFound`.
- A failed task is `Error::TaskFailed` and carries the `MethodFault`.
- Shut the tracker down before `client.close()`.

A full program: [`examples/snippets/src/vm_rename.rs`](https://github.com/noclue/vim_rs/blob/main/examples/snippets/src/vm_rename.rs).

## Optional XML transport

The default transport is VI JSON. XML is off unless you enable it and select it on the builder.

```toml
vim_rs = { version = "0.8", features = ["xml"] }
```

`TransportMode::Auto` probes and works for either vCenter or ESXi:

```rust
use vim_rs::core::ClientBuilder;
use vim_rs::core::client::TransportMode;

let client = ClientBuilder::new("vc-or-esxi.example.com")
    .basic_authn("root", "password")
    .app_details(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
    .insecure(true)
    .transport(TransportMode::Auto)
    .build()
    .await?;
```

`TransportMode::Soap` forces SOAP/XML, which is what standalone ESXi requires:

```rust
use vim_rs::core::ClientBuilder;
use vim_rs::core::client::TransportMode;

let client = ClientBuilder::new("esxi.example.com")
    .basic_authn("root", "password")
    .app_details(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
    .insecure(true)
    .transport(TransportMode::Soap)
    .build()
    .await?;
```

Caveats:

- XML currently serves the core VIM API. VSAN, SPBM/PBM, SMS, VSLM, and EAM return errors over XML.
- The feature is experimental. When a call fails, turn on [wire logging](#wire-logging) and filter `vim_rs::wire::soap` or `vim_rs::wire::json`.
- Enabling `xml` increases release binary size by about 500 KB and debug build time by about 30–40%.
- Leaving `xml` off keeps VI/JSON build time and binary size.

XML does not use the Hello System API to negotiate the release. It starts from the release `vim_rs` was built against.

- An older server is used at that server's newest release.
- A newer server falls back to the `vim_rs` release.
- `client.api_release()` is therefore not a capability probe on XML. Use `client.service_content().about.api_version`.

One JSON caveat appears when `xml` is enabled, including for JSON payloads: if you deserialize polymorphic JSON yourself, the `_typeName` key must appear before subtype-specific fields.

Managed-object property reads over SOAP use `RetrievePropertiesEx`. The response is parsed once into `VimAny`, and generated getters (for example `VirtualMachine::disabled_method`) narrow to the concrete Rust type without a second XML round trip.

When you hold a `VimAny` or `ValueElements` yourself, recover `T` with `VimAny::into_any()` or `ValueElements::into_any()` and `downcast`.

The SOAP client and the schema-guided deserializer are described in [CLIENT.md](https://github.com/noclue/vim_rs/blob/main/vim_rs/docs/CLIENT.md) and [METADATA_DRIVEN_XML_DE.md](https://github.com/noclue/vim_rs/blob/main/vim_rs/docs/METADATA_DRIVEN_XML_DE.md).

## govc vcsim

[govc vcsim](https://github.com/vmware/govmomi) is useful for local tests. Its SOAP output differs from vCenter and ESXi. The following only matter when the target is vcsim over XML.

1. **`vcsim_compat`** (requires `xml`) drops malformed or incomplete elements during client SOAP unmarshalling instead of failing the whole response — for example `HostConfigInfo.optionDef` without `optionType`. Newer versions of vcsim send types and fields that `vim_rs` doesn't know: an unknown subtype is read as the declared type, for example `VirtualDevice`, and the rest is left out. For a single parse, `vim_rs::xml::de::from_xml_with` and the helpers next to it do the same without the feature.

   ```toml
   vim_rs = { version = "0.8", features = ["xml", "vcsim_compat"] }
   ```

2. **Path suffix `?`** on `vim_retrievable!` / `vim_updatable!` forces `Option<T>` for a property the spec marks required. See [one-shot retrieval](#one-shot-retrieval).

3. **`CacheManager::set_cancel_wait_on_filter_change(true)`**. vcsim often does not push a newly registered filter into an in-flight `WaitForUpdatesEx` poll, so `add_cache` / `remove_cache` looks stuck until the wait times out. With this set, a filter change sends `CancelWaitForUpdates` and the next `Monitor::wait_updates` observes the new filters. The default is `false`. Production vCenter and ESXi generally do not need it.

4. **`HubBuilder::for_vcsim(true)`** does the same for the update hub (`core::hub`), and also gets the changes that vcsim loses during an outage. Use it only for vcsim: on a real server, objects that were removed from the inventory could stay in the caches.

5. **Removed folders can stay visible.** vcsim sometimes loses the removal of a folder when another one is created soon after. No setting helps against that.

## `defaults`

```toml
vim_rs = { version = "0.8", features = ["defaults"] }
```

This generates `Default` for structs, enums, and trait objects, which makes update specs writable with struct-update syntax:

```rust
let config_spec = VirtualMachineConfigSpec {
    device_change: Some(device_changes),
    ..Default::default()
};
```

The feature adds a large amount of generated code and compile time. A full example is [`examples/snippets/src/vm_toggle_wol.rs`](https://github.com/noclue/vim_rs/blob/main/examples/snippets/src/vm_toggle_wol.rs). Why `Default` is opt-in is in [TYPE_SYSTEM.md](https://github.com/noclue/vim_rs/blob/main/vim_rs/docs/TYPE_SYSTEM.md#defaults).

## Performance metrics (`perf`)

```toml
vim_rs = { version = "0.8", features = ["perf"] }
```

`vim_rs::perf` queries `PerformanceManager` by counter name instead of numeric counter id, which differs between vCenter and ESXi. Values come back scaled to typed units such as `Percent`, `Bytes`, and `Frequency`. Generated constants in [`vim_rs::perf::metrics`](https://docs.rs/vim_rs/latest/vim_rs/perf/metrics/index.html) cover the vCenter 8.0.3 and ESXi 8.0.3 catalogs. `metrics::by_entity` lists only the counters that apply to one managed-object type.

```rust
use vim_rs::perf::metrics::by_entity::virtual_machine;
use vim_rs::perf::{Interval, PerfClient};

let perf = PerfClient::new(client.clone())?;
let result = perf
    .query()
    .entities(&vm_morefs)
    .metric(virtual_machine::cpu::USAGE_AVERAGE)
    .metric(virtual_machine::mem::CONSUMED_AVERAGE)
    .interval(Interval::Realtime)
    .latest(1)
    .fetch()
    .await?;
for entity in result.entities() {
    if let Some(cpu) = entity
        .series(virtual_machine::cpu::USAGE_AVERAGE)
        .and_then(|series| series.scaled().last())
    {
        println!("{} cpu {}", entity.entity.value, cpu.value);
    }
}
```

- **Entity status.** Every requested object is in the result, so a row can be cleared. A powered-off VM or a deleted object comes back as `EntityStatus::NoSamples`, not as an error.
- **Intervals.** `Interval::Realtime` is the 20-second, roughly one-hour realtime window. `Interval::PAST_DAY`, `PAST_WEEK`, `PAST_MONTH`, and `PAST_YEAR` are historical rollups. `Interval::Auto` picks one per object from its provider summary and the requested start time.
- **Compile-time scopes.** `perf.query().typed_entities(&vms)`, with `vms` as `Entity<VirtualMachine>` values, returns a `TypedPerfQuery<VirtualMachine>` whose `metric` accepts only counters that apply to virtual machines.
- **Polling.** `perf.prepare()` builds a `PreparedQuery` that resolves counters once and is fetched on every tick. The caller owns the timer. `fetch_incremental` with a `SampleWatermark` exports only new samples.
- **Refreshing metadata.** The client caches the counter catalog, provider capabilities and the per-object availability lists behind `groups()` and `all_available()`. A long-running poller calls `perf.refresh_registry()` on the same schedule as its inventory refresh, so new disks, NICs and counters show up. The availability list is the object's current one, not that of the query window.
- **Batching.** `perf.batch()` packs groups with different objects, counters, or intervals into as few `QueryPerf` calls as the 256-metric-id budget allows. An object in several groups must resolve to one interval.

| Feature | Adds |
|---|---|
| `perf` | `vim_rs::perf` and the generated counter catalog. No new dependencies. |
| `perf-chrono` | `Timestamp` ↔ `chrono::DateTime<Utc>`. Enables `perf`. |
| `perf-polars` | `PerfResult::to_dataframe`. Enables `perf`. Polars is pinned to 0.55 and is outside the `vim_rs` semver. |

Runnable examples are the `perf_*` programs in [examples/README.md](https://github.com/noclue/vim_rs/blob/main/examples/README.md). Testing a result or a query without a live server is in [PERF_TESTING.md](https://github.com/noclue/vim_rs/blob/main/vim_rs/docs/PERF_TESTING.md).

## Working with polymorphic values

VIM inheritance is modeled with traits where the tree is deep, and with enums where the alternatives are a flat list. The rationale, the `Deref` parent-field layout, and the pruned `MethodFault` / `Event` trees are [TYPE_SYSTEM.md](https://github.com/noclue/vim_rs/blob/main/vim_rs/docs/TYPE_SYSTEM.md). The operations below are the ones application code actually performs.

**Downcast a trait object to a struct** (`AsAny`):

```rust
let e1000 = device.as_any_ref().downcast_ref::<VirtualE1000>().unwrap();
```

**Cast one trait to another** (`CastInto`, import `vim_rs::types::convert::CastInto`):

```rust
let eth: &dyn VirtualEthernetCardTrait = device.as_ref().into_ref().unwrap();
let eth: Box<dyn VirtualEthernetCardTrait> = device.into_box().unwrap();
```

Inherited fields on a concrete struct are reached through `Deref`. A `VirtualE1000` derefs to `VirtualEthernetCard`, which derefs to `VirtualDevice`, so `device.key` and `eth_card.mac_address` compile as field access.

**Faults and events** do not have generated subtypes. The base struct carries `type_: Option<StructType>` and `extra_fields_`, whose keys are the API's camelCase names:

```rust
use miniserde::json::Value;

fn get_event_type_id(event: &Event) -> String {
    let Some(type_) = event.type_ else {
        return "Event".to_string();
    };
    if type_.child_of(StructType::EventEx) || type_.child_of(StructType::ExtendedEvent) {
        if let Some(Value::String(event_type_id)) = event.extra_fields_.get("eventTypeId") {
            return event_type_id.clone();
        }
    }
    type_.as_str().to_string()
}
```

Turn one dynamic field into a generated type with `from_value`:

```rust
use vim_rs::types::mini_helpers::from_value;

let value = &event.extra_fields_["managedObject"];
let managed_object: ManagedObjectReference = from_value(value)?;
```

`ValueElements::as_str()` returns the VIM type name (`"string"`, `"ArrayOfManagedObjectReference"`) when you need to log or branch on a dynamic property-collector value.

## Examples

Runnable programs, including the environment variables they expect, are listed in [examples/README.md](https://github.com/noclue/vim_rs/blob/main/examples/README.md). From `examples/`:

```bash
cargo run -p snippets --bin retrieve_host_info
```

A complete application on top of `vim_rs` is [vtui](https://github.com/noclue/vtui), a terminal UI for vSphere.

## Further reading

- [Type system](https://github.com/noclue/vim_rs/blob/main/vim_rs/docs/TYPE_SYSTEM.md) — traits, enums, compositional inheritance, pruned faults and events
- [Client architecture](https://github.com/noclue/vim_rs/blob/main/vim_rs/docs/CLIENT.md) — facade, transports, `close`
- [Repository and code generation](https://github.com/noclue/vim_rs/blob/main/vim_rs/docs/REPOSITORY.md) — regenerating bindings from the OpenAPI spec
- [EuroRust 2025 talk](https://www.youtube.com/watch?v=C87GIl1n8v4) — *How to Fit an Elephant in a Rusty Refrigerator*
