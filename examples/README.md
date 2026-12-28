# vim_rs usage examples

This workspace contains runnable examples for the `vim_rs` crate and the generated vSphere Automation API client, `vc_auto`. The **`snippets`** package holds many small binaries. For a complete application, see [vtui](https://github.com/noclue/vtui).

Build everything from this directory:

```bash
cargo build
```

Run a specific example:

```bash
cargo run -p snippets --bin <example_name>
```

## Environment variables

Most snippets expect:

| Variable | Purpose |
|----------|---------|
| `VIM_SERVER` | vCenter or ESXi hostname or URL (passed to `ClientBuilder`) |
| `VIM_USERNAME` | Login user |
| `VIM_PASSWORD` | Login password |
| `RUST_LOG` | Log level (`info`, `debug`, `trace`, …). Use `trace` for full wire-level `vim_rs` logs. |
| `VIM_PROTOCOL` | Communication protocol. Valid values are 'auto', 'json', or 'soap'. Default is 'auto'. |

Optional / example-specific:

| Variable | Used by |
|----------|---------|
| `COMPUTE_RESOURCE` | `env_browser` — display name of a cluster or standalone host (`ComputeResource`) |
| `DATASTORE` | `retrieve_ds_hosts` — datastore id (e.g. `datastore-107001`) |
| `VM_INVENTORY_PATH` | `vm_ip`, `vm_rename`, `vm_toggle_wol` — inventory path to a VM |
| `NEW_VM_NAME` | `vm_rename` — new display name |
| `MO_REF` | `inventory_path`, `vm_disabled_method_len` — managed object as `Type:id` (only the first `:` separates type from id; e.g. `VirtualMachine:vm-42`) |
| `VM_NAME` | `tagging` — name of the VM to tag; `content_library` — name of the VM to capture; `vm_lifecycle` — name of the VM to clone; `both_apis`, `blocking_both_apis`, `sans_io_both_apis` — name of the VM to show |
| `CLONE_NAME` | `vm_lifecycle` — name of the temporary clone (default `<VM_NAME>-lifecycle`) |
| `DATASTORE_NAME` | `content_library` — name of the datastore for a new library |
| `LIBRARY_NAME` | `content_library`, `library_item` — name of the local library (default `local_lib`) |
| `ITEM_NAME` | `content_library` — name of the library item (default `<VM_NAME>-template`); `library_item` — name of the temporary item (default `vc-auto-idempotent`) |
| `SERVICE_TIER` | `tagging` — `Business`, `Pro` (default), `Gold` or `Platinum` |
| `CLUSTER_NAME` | `config_target` — name of the cluster |
| `API_RELEASES` | `config_target`, `vm_lifecycle` — releases offered to `hello`, newest first (default `9.1.2.0,8.0.3.0`) |
| `PERF_TICKS` | `perf_export`, `perf_vm_usage` — number of realtime ticks (default 3) |

A `.env` file in the working directory is loaded automatically by the shared `snippets::connect` helper when present.

`tagging`, `content_library`, `config_target`, `library_item`, `vm_lifecycle`, `both_apis`, `blocking_both_apis` and `sans_io_both_apis` use the Automation API bindings, which aren't in git yet. Generate them first, or no snippet compiles: run `cargo run --release -- --spec data/vcenter.json --out ../vc_auto` in `vc_auto_build`.

## Snippets (`cargo run -p snippets --bin …`)

| Binary | Summary |
|--------|---------|
| `both_apis` | `vim_rs` and `vc_auto` on one connection: the live state of a VM and its tags. Logs in through either API first. |
| `blocking_both_apis` | The same over `ureq`, without `async`. |
| `sans_io_both_apis` | The same with I/O of your own: the libraries hand out their requests, and a small loop sends them. For simulators, plugins and existing event loops. |
| `blocking_hub` | `vim_rs::blocking::hub` over `ureq`: watch all VMs and a task with one long poll, in a plain loop. |
| `blocking_perf` | `vim_rs::blocking::perf` over `ureq`: CPU and memory usage of all powered-on VMs, repeated in a plain loop. |
| `blocking_vms` | `vim_rs::blocking` over `ureq`: all VMs with their power state, without `async` or tokio. JSON or SOAP. |
| `dynamic_property_fetch` | `Client::fetch_property` for arbitrary properties (here: root folder `permission` as JSON). |
| `env_browser` | `EnvironmentBrowser` / config descriptors for a named `ComputeResource`. |
| `eventster` | `EventManager` + `EventHistoryCollector`: recent events with filtering. |
| `inventory_path` | Resolve inventory path from `MO_REF`. Uses **One** `RetrievePropertiesEx` (govmomi `mo.Ancestors` shape). Prints path to stdout. |
| `config_target` | `vc_auto` with the blocking `ureq` client: find a cluster by name, negotiate an API release, and list the cluster's hardware versions and config target. |
| `content_library` | `vc_auto`: create a local content library on a datastore and capture a VM into it as a template. |
| `tagging` | `vc_auto`: create a "Service Tier" tag category and its tags, find a VM by name and tag it. |
| `vm_disabled_method_len` | Generated `VirtualMachine::disabled_method` for `MO_REF`: single-property fetch without PropertyCollector; **JSON** or **SOAP** (`VIM_PROTOCOL`). |
| `library_item` | `vc_auto`: create a content library item twice with the same client token, get one item, and delete it. |
| `mac_monitor` | `WaitForUpdates`-style cache: track VM NIC MACs and guest IPs (~30s demo). |
| `perf_batch` | One `QueryPerf` batch: virtual-machine CPU and host memory, each kind in its own typed group. |
| `perf_export` | Incremental realtime VM export with a per-entity watermark. Refreshes inventory every other tick. |
| `perf_historical` | Past-day 5-minute `cpu.usage.average` and `mem.consumed.average` for every VM, printed as CSV rows. |
| `perf_host_disks` | Latest realtime throughput, IOPS, and latency for every disk on every host. |
| `perf_memory` | `QueryPerfComposite` per host: host memory plus the virtual machines on that host. |
| `perf_metrics` | `vim_rs::perf`: `vim_retrievable!` list of VMs, latest realtime sample of every available counter. |
| `perf_metrics_manual` | The same walk written against `PerformanceManager` directly (counter map, per-VM provider summary, downcasts). Compare with `perf_metrics`. |
| `perf_vm_usage` | Typed query of `cpu.usage.average` and `mem.consumed.average` for every VM in a container view. Prints a 15-character column table. |
| `print_vm_addresses` | All VMs: guest net vs hardware NICs (`vim_retrievable!`). |
| `property_collector` | Manual `PropertyCollector` + `ContainerView` for VM names; optional `AlarmManager` sample. |
| `retrieve_ds_hosts` | Hosts mounted on a datastore (`vim_retrievable!`). |
| `retrieve_host_info` | All hosts under root: health, version, CPU/memory/uptime (`vim_retrievable!`). |
| `retrieve_recent_task` | Custom traversal from `TaskManager` to `recentTask` (`vim_retrievable!`). |
| `root_objects` | `RootObjects`: VIM + EAM/PBM/VSLM/SMS “about” style probes. |
| `vm_events` | `vim_updatable!` + property cache: VM create/update/remove for 60s. |
| `vm_ip` | `SearchIndex` + `vim_retrievable!` for `guest.ip_address` on one VM path. |
| `vm_lifecycle` | `vc_auto` with the blocking `ureq` client: clone a VM as a task and wait for it, change the clone's CPU and memory, read its disks, and delete it. |
| `vm_rename` | Rename VM display name via `rename_task` + `TaskTracker`. |
| `vm_toggle_wol` | Toggle Wake-on-LAN on all vNICs: devices, reconfig task, `TaskTracker`. |

Source files live under `snippets/src/`; each file’s module docs describe APIs and env vars in more detail.

## A complete application

[vtui](https://github.com/noclue/vtui) is a terminal UI for browsing the inventory, built on `vim_rs`: live tables, properties, events, tasks and performance.
