# vim-rs

Type-safe Rust clients for the VMware vSphere APIs. Use them async, blocking, or sans I/O, where your own code sends the requests:

- **[`vim_rs`](vim_rs/README.md)** for the VIM API: inventory, live state, tasks, events and performance. Over VI JSON, or SOAP/XML when you need to talk to ESXi directly.
- **[`vc_auto`](vc_auto/README.md)** for the vSphere Automation API: tags, content libraries, lifecycle management and more.

Both can share one connection. From vCenter 8.0 U3 they also share one session.

The vSphere API is huge: a deep object model, thousands of types, and a property collector that expects you to name every field you want back. `vim_rs` turns that surface into a Rust library — generated types with the original VIM documentation in rustdoc, a small session client, and macros that turn property paths into structs.

[![How to Fit an Elephant in a Rusty Refrigerator — EuroRust 2025](https://img.youtube.com/vi/C87GIl1n8v4/hqdefault.jpg)](https://www.youtube.com/watch?v=C87GIl1n8v4)

**[How to Fit an Elephant in a Rusty Refrigerator](https://www.youtube.com/watch?v=C87GIl1n8v4)** — Kiril Karaatanasov, EuroRust 2025. How this binding is generated, and the compromises that keep a model this large compilable.

## Start here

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

    client.close().await?;
    Ok(())
}
```

The [crate guide](vim_rs/README.md) is the developer walkthrough: your own TLS stack, property retrieval and monitoring, tasks, and the XML transport. API reference is on [docs.rs](https://docs.rs/vim_rs). Release notes are in [`CHANGELOG.md`](CHANGELOG.md), and [what to change when you come from 0.7](docs/MIGRATION_0.7_TO_0.8.md) has its own page. Runnable programs are in [`examples/`](examples/README.md).

## Which HTTP stack?

| Your program | Use | Features |
|---|---|---|
| uses tokio, or you have no preference | [reqwest](https://docs.rs/reqwest) | the default |
| has no async code: command line tools, agents, programs for ESXi | [ureq](https://docs.rs/ureq), through `vim_rs::blocking` and `vc_auto::blocking` | `default-features = false, features = ["ureq"]` |
| needs another TLS library, or settings of its own | your own `reqwest::Client` | `default-features = false, features = ["reqwest"]` |
| has another HTTP library | your own [transport](vc_core/README.md#your-own-http-stack) | `default-features = false`, plus `blocking` for the blocking API |
| must do all I/O itself: simulators, plugins, an existing event loop | [sans I/O](vc_core/README.md#no-http-stack-at-all): you get the requests and pass in the answers | `default-features = false` |

The features have the same names in `vim_rs` and `vc_auto`. The async and the blocking API have the same types and methods, and mixing them up doesn't compile.

## What you get

- **Async** client on Tokio, shared as `Arc<Client>`, or a **blocking** one without a runtime, or **sans I/O**
- **Generated types** for the vSphere 9.1 VI JSON API, with VIM docs rendered as rustdoc
- **`vim_retrievable!` and `vim_updatable!`** for one-shot reads and a local inventory cache
- **`TaskTracker`** for `*_Task` methods, via PropertyCollector
- **Update hub** that keeps any number of caches and tasks up to date with one long poll, also through short outages
- **Hybrid type system** — traits where the inheritance is deep, enums where the branching is wide
- **MCP server** so a coding agent can search the API instead of guessing property paths

## Features of `vim_rs`

| Feature | Default | Cost |
|---------|---------|------|
| `default-client` | on | Builds a `reqwest` client with **rustls** (reqwest 0.13). Turn it off to bring your own TLS stack. |
| `ureq` | off | `vim_rs::blocking`: the API without `async`, over [ureq](https://docs.rs/ureq). Needs no async runtime. |
| `blocking` | off | `vim_rs::blocking` for an HTTP stack of your own. |
| `reqwest` | on | `ClientBuilder::http_client` for your own `reqwest` client, and `TaskTracker` and the update hub in a tokio task. |
| `xml` | off | Experimental SOAP/XML transport. About **+500 KB** on a release binary and about **+30–40%** debug build time. |
| `defaults` | off | `Default` for generated types, so struct-update syntax works. Adds a large amount of generated code and compile time. |
| `vcsim_compat` | off | Tolerant SOAP parsing for [govc vcsim](https://github.com/vmware/govmomi). Requires `xml`. |
| `perf` | off | `vim_rs::perf`: named performance queries and the generated counter catalog. Leave it off to skip that compile. |
| `perf-chrono` | off | `Timestamp` ↔ `chrono::DateTime<Utc>`. Enables `perf`. |
| `perf-polars` | off | `PerfResult::to_dataframe`. Enables `perf`. Polars stays on 0.55 and is outside the `vim_rs` semver. |

How to enable each one, and the XML and vcsim caveats, is in the [crate guide](vim_rs/README.md).

SOAP/XML covers the core VIM API. VSAN, SPBM/PBM, SMS, VSLM, and EAM stay on VI/JSON. XML does not negotiate the API release through the Hello call; use `client.service_content().about.api_version` when the server’s capabilities matter. Full write-up: [XML transport](vim_rs/README.md#optional-xml-transport).

## MCP server

> Sonnet 4.5: "The MCP server doesn't just provide documentation—it provides understanding as a service. Semantic search + complete examples + common mistakes = AI that writes correct code on the first try."

> Gemini 3.0 Pro: "The tools ... solved the hardest problem in vSphere development: Discovery. ... With them, I got the structure right on the second try."

The API is deeply nested. The [MCP server](mcp/README.md) gives agents such as Claude Desktop and Cursor a semantic index of `vim_rs`:

- **Search** in natural language ("How do I power on a VM?")
- **Walk property paths** such as `summary.quick_stats.overall_cpu_usage` without inventing fields
- **Pull examples** for a specific type

Build it from source: [mcp/README.md](mcp/README.md).

## Layout

| Path | Role |
|------|------|
| [`vim_rs`](vim_rs/README.md) | Client for the VIM API. |
| [`vc_auto`](vc_auto/README.md) | Client for the Automation API. Its bindings aren't in git: [generate them](vc_auto/README.md#working-on-this-crate) first. |
| [`vc_core`](vc_core/README.md) | Connection, sessions and HTTP stacks, shared by both. |
| [`vim_macros`](vim_macros/README.md) | `vim_retrievable!` and `vim_updatable!`. Re-exported by `vim_rs`. |
| [`vim_build`](vim_rs/docs/REPOSITORY.md#generating-bindings) | Generates `vim_rs` from the VI JSON OpenAPI spec. |
| `vc_auto_build` | Generates `vc_auto` from the Automation OpenAPI spec. |
| [`openapi30`](vim_rs/docs/REPOSITORY.md#crates) | OpenAPI 3.0 parser used by the generators, including VIM inheritance via `allOf`. |
| [`examples`](examples/README.md) | Runnable programs, one for each topic. For a complete application see [vtui](https://github.com/noclue/vtui), a terminal UI for vSphere. |
| [`mcp`](mcp/README.md) | MCP server and the tools that build its API database. |

Design notes — type system, client architecture, generator, XML deserializer — are in [`vim_rs/docs`](vim_rs/docs/README.md).

Bindings are generated. To regenerate them or to ingest a newer OpenAPI spec (watch `DatastoreAccessible_enum`: the values must stay the strings `"True"` and `"False"`), see [Repository and code generation](vim_rs/docs/REPOSITORY.md).

## License

Apache-2.0. See [LICENSE](LICENSE).
