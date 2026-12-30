# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## How we maintain this

- **One entry per release**: `## x.y.z - YYYY-MM-DD`
- **Unreleased goes first**: changes that will ship next live under `## [Unreleased]`
- **Categorize changes**:
  - **Added**: new features
  - **Changed**: behavior changes (non-breaking)
  - **Deprecated**: features slated for removal
  - **Removed**: features removed
  - **Fixed**: bug fixes
  - **Security**: security fixes
- **Call out breaking changes explicitly** (especially while pre-1.0).

## [0.8.0] - 2026-12-30

> **Breaking minor release.** `vim_rs` works without `async` or with your own I/O, has an update hub that keeps caches and tasks up to date through short outages, and shares one connection with the new crate `vc_auto`, the client for the vSphere Automation API. The minimum supported Rust version stays **1.86**.

How to update: [migration guide from 0.7 to 0.8](docs/MIGRATION_0.7_TO_0.8.md).

### Breaking

- `client::Error::ReqwestError` is now `client::Error::Transport`. Use `kind()` and `may_have_been_sent()`, or downcast its `source()`. `From<reqwest::Error>` is gone.
- `client::Error` is `#[non_exhaustive]`: add a `_` arm. New variants are `Http`, `LoginRequired` and `InvalidArgument`.
- An HTTP error without a fault in it, such as the 503 page of a proxy, is `Error::Http` with its status. It was `ParseError`.
- `ClientBuilder::new` takes only the server, also with `default-features = false`. Enable the feature `reqwest` and call `.http_client(client)`.
- Without a locale, messages come in English (`en_US`). Before, the server used its own default language. A locale must look like `de`, `de_DE` or `de-DE`.
- The bindings are generated from the vSphere API **9.1.2.0**. `VirtualMachineConfigInfo`, `VirtualMachineConfigSpec`, `VirtualMachineRelocateSpec`, `CnsVolume` and `CnsQueryFilter` have new optional fields. If you write out all fields of one of them, add these or use `..Default::default()` with the feature `defaults`. `CheckTestTypeEnum`, `VsanCapabilityType91Enum` and `QuerySelectionNameTypeEnum` have new variants.
- `COMPATIBLE_API_RELEASES` is a slice and generated from the specification. It now includes 9.1.2.0, 9.1.1.0 and 8.0.3.1.
- HTTP redirects are not followed, because they could carry the session to another host. Your own `reqwest::Client` keeps its policy.

### Added

- From the vSphere API 9.1.2.0: `VStorageObjectDeleteAllSnapshots_Task` on the three managers for virtual storage objects, `CnsVolumeManager.CnsDeleteAllSnapshots`, and extension compatibility constraints of virtual machines.
- `vim_macros` is 0.8.0. The macros are unchanged, and know the new properties.
- `vim_rs::blocking`: all managed objects, `ObjectRetriever`, `CacheManager` and `RootObjects` without `async`. The feature `ureq` brings an HTTP client, `blocking` is for your own. Neither needs a tokio runtime.
- `core::hub` and `blocking::hub`, the update hub: keeps any number of caches up to date and waits for tasks with a single long poll. It retries during short outages. `Hub` works in the background, in a tokio task (`spawn`) or in threads (`run_in_threads`), and tells about changes and its status. `HubPoller` is driven by your own loop and needs no runtime. For the simulator `vcsim`, set `HubBuilder::for_vcsim`.
- `blocking::TaskTracker`, and `TaskTracker::with_hub` to share a hub.
- `VimClient::with_timeout`, with a default. The hub limits the time of each request, so a connection that goes silent doesn't hang it.
- `Cache` has the new methods `begin_resync`, `end_resync`, `on_synced` and `on_error` with empty defaults. Only the hub calls them. `on_synced` says that the first complete state has arrived, so an application can tell "loading" from "empty". `ObjectCacheListener` has `on_synced` and `on_error` too.
- `vim_rs::blocking::perf`: all performance queries without `async`. The query builders in `vim_rs::perf` have a new type parameter for the client, with a default, so existing code compiles unchanged.
- `Client::from_connection`, `ClientBuilder::from_connection` and `Client::connection`: one connection for `vim_rs` and `vc_auto`. From vCenter 8.0 U3 they share one session, and closing either client closes both.
- `vc_core::ConnectionBuilder::separate_sessions`, to test the two sessions of older vCenters on a newer one.
- `ClientBuilder::http_transport`, for an HTTP stack of your own.
- `is_not_authenticated()` on both error types. After a lost session the application can log in again on the same connection.
- `core::error::Error` is `Clone`. Clones share one source, so several consumers can each keep the error.
- `ErrorKind::TaskNotFound`, for a task that the server doesn't know or no longer knows.
- New crate `vc_core`: one connection with its sessions for the VIM API and the Automation API, over reqwest, ureq or your own HTTP stack. Both clients run on it.
- `vc_auto`, the client for the vSphere Automation API, async and as `vc_auto::blocking`.

### Removed

- `examples/vtui`. The full application is at https://github.com/noclue/vtui.

### Changed

- SOAP no longer needs a cookie store in your `reqwest::Client`. The feature `xml` no longer enables reqwest's `cookies` feature.
- With wire logging, a call that returns nothing now also has a response line.
- `vim_rs::perf` fetches no longer need a tokio runtime. Without one, or on a current-thread runtime, the calling thread decodes all replies. On a multi-thread runtime they are decoded in parallel, as before.
- `TaskTracker` runs on the update hub. It survives network outages of up to 5 minutes, uses a PropertyCollector of its own, and keeps its objects on the server for 30 seconds after the last task. `shutdown` returns when they are removed.
- When the `TaskTracker` loop fails, waiters get the original error with its kind and `client_error()`, instead of an `Internal` error that says "TaskTracker loop terminated."

### Fixed

- `ObjectCache`: when the server sends the whole state of a known object again, properties that have no value any more are cleared. Before, the old value stayed, for example after a cancelled wait.
- An optional list parameter that is `None` is sent over JSON as an empty list, for example in `ListView::modify_list_view`. Both mean the same in the VIM API, but some servers can't handle a missing list.
- SOAP: faults inside of data are read, for example in `TaskInfo.error` and `MissingProperty.fault`. Before, a failed task or an object with an unreadable property couldn't be parsed at all. The server's text is in `extra_fields_["faultstring"]`, as over JSON.
- SOAP: the server's text of a fault that a call returns is no longer lost. It is in `extra_fields_["faultstring"]` too.
- SOAP: a property that can't be read returns its fault, as over JSON. Before, it looked like a property without a value, also when the session had ended.
- SOAP: special characters in object IDs are escaped.
- `vcsim_compat`: types and fields that the bindings don't know no longer make the whole answer unreadable. An unknown subtype is read as the declared type. Unknown fields, and unknown types in property values, are left out, for example `VirtualMachine.computePolicies` from newer versions of vcsim. An element that is left out because it can't be read is logged as a warning.
- `vim_rs::perf` treats subtypes of a fault like the fault itself. A login that fails with `PasswordExpired` now ends the fetch, as `InvalidLogin` does.
- `TaskTracker`: several callers can wait for the same task. Before, a second caller made the first one fail with "TaskTracker channel closed".
- `TaskTracker`: waiting for a task that the server can't resolve fails with `TaskNotFound`. Before, it never returned.
- `TaskTracker`: a `wait_any` future that is dropped while its task is being added no longer keeps the background loop running.

### Dependencies

| Package | Version | Where |
|---------|---------|-------|
| `vc_core` | **0.8.0** | `vim_rs` and `vc_auto`, exactly this version |
| `vim_macros` | **0.8.0** | `vim_rs` |
| `reqwest` | 0.13 | optional now, still on by default |
| `ureq` | 3 | optional (`ureq`) |
| `base64` | **0.23** (was 0.22) | `vim_rs`, `vc_core` |
| `bytes` | at least **1.11.1** | `vim_rs` |
| `rustls` | at least **0.23.46** | `vc_core`, only with `ureq` |

If you use a Rust version older than 1.88, let cargo choose dependencies that support it: set `resolver.incompatible-rust-versions = "fallback"` in your cargo configuration, or use `resolver = "3"`.

### Security

- The new minimum versions of `bytes` and `rustls` leave out releases with known vulnerabilities.
- At log level `trace`, without wire logging, the log contained the login request with the password. Bodies of `SessionManager` calls are no longer logged there. If you kept such logs, delete them and change the password.

## [0.7.0] - 2026-10-31

> **Breaking minor release.** `vim_rs::core::client::Error` is `Clone`, which `^0.6.1` callers that take a `MethodFault` or `reqwest::Error` by value cannot accept. This release adds opt-in performance queries (`vim_rs::perf`). Bindings stay on vSphere API **9.1.0.0**. MSRV stays **1.86**. `vim_macros` **0.7.0** is the matching release; the macros are unchanged. Destructor logout, which 0.6.1 scheduled for removal here, is unchanged.

### Breaking

- `vim_rs::core::client::Error` is `Clone`. `MethodFault` holds `Arc<MethodFault>` and `ReqwestError` holds `Arc<reqwest::Error>`. Constructing either variant or moving the payload out now uses that `Arc`. Field access such as `fault.type_` and `error.status()` is unchanged through `Deref`. Cloning shares the original fault and transport error.

### Added

- `vim_rs::perf`: named, unit-scaled `PerformanceManager` queries (`PerfClient`, prepared and composite queries, generated counter constants). Enable Cargo feature `perf`. It is off by default, so a normal build does not compile the module and gains no required dependencies.
- `perf-chrono` adds `Timestamp` ↔ `chrono::DateTime<Utc>`. `perf-polars` adds `PerfResult::to_dataframe`. Both enable `perf` and stay off by default. Polars is pinned to the 0.55 minor and is outside the `vim_rs` semver. Use `rows()` for a stable schema.
- Public read-only `vim_build::perf_metrics::plan_counters`, `PlanTier`, and `PlannedCounter`. The metrics emitter calls this planner. `vim_build` is linked from the data pipeline only. It is not linked into `vim_mcp_server`.
- Generated counter constants carry the catalog description and an availability marker (`· vCenter and ESX` or `· vCenter only`). Constant names, types, and `by_entity` re-exports are unchanged. Look up counters in `vim_rs/src/perf/metrics.rs`. Those descriptions are rustdoc. They are not documents in the MCP vector index, and the rustdoc text does not change the cost of a default `vim_rs` build.
- The MCP starter guide and example dependency templates use `vim_rs` **0.7**. A template adds `features = ["perf"]` only when the example imports `vim_rs::perf`. Publish the updated MCP server after `vim_rs` 0.7.0 is on crates.io.

### Changed

- The crates.io readme is [`vim_rs/README.md`](vim_rs/README.md). The repository [`README.md`](README.md) is the project overview.
- **Destructor logout was not removed.** 0.6.1 deprecated it and scheduled removal for this release. It still logs out on a multi-thread Tokio runtime when `close` was never called, and it still warns on `current_thread` (and when no Tokio handle is present). Call `client.close().await` at shutdown.

### Dependencies

| Package | Version | Where |
|---------|---------|-------|
| `vim_macros` | **0.7.0** | `vim_rs` (was 0.6.1; macro behavior unchanged) |
| `chrono` | 0.4 | `vim_rs`, optional (`perf-chrono`) |
| `polars` | 0.55 | `vim_rs`, optional (`perf-polars`); outside the `vim_rs` semver |

MSRV remains **1.86**.

### Security

`vim_rs` and `vim_macros` gained no direct dependencies. `bincode`, `paste`, `pulldown-cmark`, `webpki-roots`, and the leftover `h2` 0.3 line are MCP-only. `rustls-webpki` and `webpki-root-certs` also moved in the `vim_rs`, `examples`, and `tls_rustls_only` locks, where reqwest and rustls pull them in.

| Package | From | To | Where |
|---------|------|-----|-------|
| `rustls-webpki` | 0.103.15 (scaffold 0.103.13) | **0.103.16** | `vim_rs`, `examples`, `tls_rustls_only`, `mcp`, eval scaffold |
| `webpki-root-certs` | 1.0.9 | **1.0.11** | same locks |
| `webpki-roots` | 1.0.9 | **1.0.11** | `mcp` |
| `pulldown-cmark` | 0.13.4 | **0.13.6** | MCP `web-ui` |
| `h2` | 0.4.15 | **0.4.20** | eval scaffold (other locks were already 0.4.20) |
| `actix-web` | 4.17.0 | **4.18.1** | `mcp` |
| `actix-http` | 3.19.0 | **3.20.0** | `mcp` |

- **rustls-webpki 0.103.16** rejects certificate paths that use the distrusted emSign intermediates (RUSTSEC-2026-0382).
- **webpki-root-certs** and **webpki-roots 1.0.11** drop those emSign roots (RUSTSEC-2026-0383, RUSTSEC-2026-0381).
- **pulldown-cmark 0.13.6** fixes exponential event growth when wikilinks are enabled (RUSTSEC-2026-0414). That option is off by default.
- **h2 0.4.20** includes the empty-DATA-frame limit (RUSTSEC-2026-0258, patched in 0.4.16). The optional MCP `web-ui` feature still links **h2 0.3.27** through `actix-http` 3.20. That is the newest 0.3 release, and the fix is only published on the 0.4 line.
- **bincode** stays at 1.3.3 and 2.0.1. It serializes `mcp/data/api_database.bin`. RUSTSEC-2025-0141 marks the crate unmaintained and lists no patched release. 3.0.0 is still the placeholder that does not compile. 1.3.3 is only the `api_database` size-breakdown example.
- **paste** stays at 1.0.15. RUSTSEC-2024-0436 marks it unmaintained and lists no patched release. fastembed pulls it in through `tokenizers` and `image`. Nothing in this repo calls it.

## [0.6.1] - 2026-10-17

> Compatible patch on the 0.6.0 bindings. Adds explicit session close, deprecates destructor logout (removed in 0.7.0), and updates the optional XML stack to quick-xml 0.42 (MSRV **1.86** for the `xml` feature).

### Added

- **`Client::close` / `VimClient::close`**: non-consuming, idempotent session logout. Safe with live
  `Arc` clones; a second `close` is `Ok` and does not send another Logout. Built-in JSON and SOAP
  clients (and the `Client` facade) perform Logout; mock `VimClient` impls keep the default no-op.

### Deprecated

- **Destructor logout** on the last inner JSON/SOAP handle is a 0.6.x compatibility fallback on the
  **multi-thread** Tokio runtime only. On `current_thread` (and with no Tokio handle) Drop warns
  instead of panicking. Call `close().await` at shutdown. Destructor logout will be **removed in
  0.7.0**.

### Dependencies

| Package | From | To | Where |
|---------|------|-----|-------|
| `quick-xml` | 0.40.1 | **0.42.0** | `vim_rs` (`xml` feature) and `examples` |
| `rmcp` | 3.4.0 | **3.5.1** | `mcp/server` (`rmcp-macros` follows; declaration stays `"3.4"`) |
| `anyhow` | 1.0.103 | **1.0.104** | `examples` and `mcp` (same release in both lockfiles) |

Other third-party libraries moved to the newest crates.io releases still allowed by current declarations across the `vim_rs`, `vim_macros`, `vim_build`, `openapi30`, `tls_rustls_only`, `examples`, and `mcp` lockfiles.

**Minimum supported Rust version is now 1.86** (declared via `rust-version` in `vim_rs/Cargo.toml`), required by quick-xml 0.42 for the `xml` feature (0.40 required 1.79).

**SOAP requests now preserve carriage returns.** quick-xml 0.42's `escape` (used in `vim_rs/src/xml/ser.rs`) emits `\r` as `&#13;`, so the server stores it instead of normalizing it away during XML parsing. A string such as `"line1\r\nline2"` sent over the XML transport (e.g. a VM annotation) was previously stored as `"line1\nline2"` and is now stored verbatim, matching what the JSON transport sends. Strings without `\r` are unaffected.

### Fixed

- **SOAP fault messages** (`Error::SoapFault`) no longer drop escaped characters: entity and character references in `<faultstring>` (`&amp;`, `&apos;`, `&lt;`, `&#65;`, …) are now resolved instead of silently removed.
- A namespace-prefixed `<soapenv:faultstring>` is now recognized, so such faults surface as `SoapFault` rather than `ParseError`.

### Security

- **quick-xml 0.42.0** fixes unbounded nesting and namespace-depth handling present in 0.40.1 through 0.41.0. The optional XML transport parses server-supplied SOAP, so the fix applies to the `xml` feature.

## [0.6.0] - 2026-06-26

> **Breaking minor release.** Bindings regenerated from the vSphere **9.1.0.0** VI/JSON
> OpenAPI specification. The 9.1.0.0 spec diff introduces compile-breaking struct changes
> (e.g. new fields on generated types); semver **0.6.0** reflects that impact. No
> intentional changes to client transport, TLS, or macro semantics.

### Changed

- Regenerated `vim_rs` types, managed-object stubs, and serialization code from
  `vim_build/data/vi_json_openapi_specification_v9_1_0_0.json`.
- Regenerated `vim_macros` and MCP server `field_data.rs` from the same generator run.
- Generator, data-transformer, MCP staleness checks, and OpenAPI test fixtures now
  reference the 9.1.0.0 JSON input file.
- `API_RELEASE` default and `COMPATIBLE_API_RELEASES` negotiation list updated to
  **9.1.0.0** (9.0.0.0 retained for older vCenter negotiation).

### Breaking

- **(vSphere 9.1.0.0): new optional fields** for example `EventFilterSpec`** gained 
  `auditable` and `audit_id`. Existing struct literals fail to compile unless the 
  `defaults` feature is enabled or the new fields are set explicitly. Updated
  `examples/snippets/src/eventster.rs` accordingly.
- **Upgrade from 0.5.0:** review generated struct literals against the 9.1.0.0 binding
  diff; enable `defaults` or assign new fields where the spec added properties.

### Dependencies

Full monorepo third-party dependency refresh (FR-016–FR-020). Major direct-dependency
bumps:

| Package | From | To | Crates |
|---------|------|-----|--------|
| `phf` | 0.11 / 0.13 | **0.14** | `vim_macros`, `vim_rs`, `mcp/server` |
| `phf_codegen` | 0.11 | **0.14** | `vim_build` |
| `quick-xml` | 0.39 | **0.40** | `vim_rs` (`xml` feature) |
| `criterion` | 0.5 | **0.8** | `vim_rs` (dev) |
| `convert_case` | 0.8 | **0.11** | `vim_build` |
| `check_keyword` | 0.3 | **0.4** | `vim_build` |
| `bincode` | 1.3 | **2.0** | `mcp/server`, `data-transformer` |
| `tera` | 1.20 | **2** | `mcp/server` (`web-ui` feature) |

- **`phf` 0.14:** PHF-backed generated files (`struct_enum.rs`, `deserialize.rs`,
  `field_data.rs`) were regenerated; consecutive generator runs are idempotent.
  `vim_build` emitters stage map entries in owned `Vec`s before `phf_codegen::build()`
  (0.14 lifetime requirements).
- **`bincode` 2.0:** MCP API database serialization uses `bincode::serde::encode_to_vec` /
  `decode_from_slice` with the `serde` feature. **Not** crates.io `3.0.0` — that release
  is an unmaintained placeholder that does not compile. Regenerate gitignored
  `mcp/data/api_database.bin` locally via `cargo run -p data-transformer --release
  --features cuda` from `mcp/` before building `vim_mcp_server`.
- **`quick-xml` 0.40:** attribute unescaping uses `Attribute::normalized_value` with
  `XmlVersion::Implicit1_0` (replaces deprecated `unescape_value`).
- **Minor/patch:** refreshed stale direct dependencies and `Cargo.lock` files across
  `vim_rs`, `vim_macros`, `vim_build`, `openapi30`, `examples/`, `mcp/`, and
  `tls_rustls_only/` (e.g. `bytes`, `log`, `env_logger`, `chrono`, `serde`, `actix-web`,
  `rmcp`, `fastembed`, `ratatui`, `rustls`).

## [0.5.0] - 2026-06-02

> **Breaking release.** This version moves the HTTP stack to **reqwest 0.13** with a
> **rustls** (not OpenSSL) TLS default and re-implements the SOAP/XML deserialization stack.
> Binaries that relied on linking `openssl-sys` through the old reqwest default, or that
> depended on the previous XML driver behavior, must review the notes below before upgrading.

### Added

- **`default-client` Cargo feature** (enabled by default): turnkey `ClientBuilder` auto-creates a `reqwest` client and supports `insecure(true)` / `http_client()` overrides. Disable with `default-features = false` and pass your own `reqwest::Client` to `ClientBuilder::new(server, client)` (compile-time required client when opted out). See `examples/tls_rustls_only`.

### Changed

- **BREAKING: reqwest 0.13** bring your own client with `default-features = false` on the `vim_rs` dependency; turnkey builds enable `reqwest/default` via `default-client`. With reqwest 0.13 the default TLS backend is **rustls**, not OpenSSL. The change of TLS may be **breaking** for binaries that relied on linking `openssl-sys` through the old default.
- **`reqwest/cookies`** is enabled only with the `xml` feature; VI/JSON session auth uses the `vmware-api-session-id` header, not HTTP cookies. Auto-built clients call `.cookie_store(true)` only on the SOAP path.
- **BREAKING: SOAP/XML (`xml` feature):** Enrich codegen (api_field_registry, data_type_aware) and rewrite xml/de.rs so the driver follows declared types. Add Spec Kit docs and changelog note for 001-metadata-xml-de. Support for non-"vim" namespaces is absent.

## [0.4.4] - 2026-04-18

### Added

- **SOAP/XML (`xml` feature) and `govc vcsim` wire compatibility:**
  - **XML Schema instance `type` by namespace URI, not prefix:** deserialization resolves the schema-instance namespace (`http://www.w3.org/2001/XMLSchema-instance`) so any bound prefix works for the typed discriminator (including vcsim’s `_XMLSchema-instance:type`, not only `xsi:type`). Attributes named `type` on other namespaces are ignored. SOAP envelope parsing now uses `quick_xml::NsReader` for namespace-aware scanning.
  - **`vcsim_compat` Cargo feature** (implies `xml`): opt-in tolerant XML path for producers that omit required child elements (notably vcsim’s `HostConfigInfo.optionDef` without `optionType`). `DeserializeOptions`, `from_xml_with`, `with_options`, and `vim_response_with` expose the same semantics explicitly; when the feature is enabled, client-internal SOAP unmarshalling uses tolerant helpers so malformed elements can be dropped instead of failing the whole document or `<returnval>` stream.
  - **`vim_rs::core::client::is_request_canceled_error`:** identifies `RequestCanceled` `MethodFault` values so cache/monitor logic can treat cancel wake-ups consistently across transports.
  - **Offline regression tests** (`vim_rs/tests/vcsim_xml_regression.rs`, fixture `vcsim.xml`) covering vcsim-style prefixes, `WaitForUpdatesEx` captures, and strict vs tolerant `OptionDef` parsing.
- **`ObjectRetriever::retrieve_object`:** single-object `PropertyCollector` fetch without creating a view (avoids view lifecycle for one-off lookups).
- **`CacheManager::set_cancel_wait_on_filter_change`:** when set to **`true`**, `add_cache`, `remove_cache`, and `destroy` issue a best-effort `CancelWaitForUpdates` after mutating filters so an in-flight `WaitForUpdatesEx` returns promptly. Real vCenter/ESXi usually push new filters into a running wait; **vcsim** often does not, so apps that add filters at runtime can appear stuck until the long poll ends. Defaults to **`false`** to preserve prior behavior; enable for vcsim-driven sessions.
- **`Monitor::cancel_wait`** and **`Monitor::reset_version`:** explicit cancel of the session wait and client-side version reset helpers used together with the cancel-on-filter-change policy.
- **`Monitor::wait_updates`:** documents and implements cancel recovery for absorbed `RequestCanceled` faults (clear version, re-arm within the caller’s `delay_s` budget, bounded retry count) so a deliberate wake (filter change or `cancel_wait`) can surface vcsim’s initial enter sets via the empty-version snapshot path.
- **vim_macros:** A trailing `?` after the property-path string in `vim_retrievable!` and `vim_updatable!` (for example `effective_cpu = "summary.effective_cpu"?`) forces the generated field to `Option<T>` even when the spec marks the property as required. Real servers (notably **vcsim**) sometimes omit such fields; treating them as optional avoids `TryFrom` failing with `missing_required_field` and prevents whole rows from being discarded during one-shot retrieval (`ObjectContent`) or cache hydration / updates (`ObjectUpdate`, including `apply_update`). The marker has no effect when the resolved path is already optional.

### Fixed

- **SOAP/XML error mapping:** HTTP failures on SOAP transport now classify faults using the typed element inside `<detail>` when present (e.g. `RequestCanceled`), instead of relying on `<faultstring>` alone—important for **vcsim**, which often returns an empty `faultstring` on cancel. Envelope-level faults without a typed API fault still surface as parse/string errors rather than a synthetic `MethodFault`.
- **`ObjectRetriever` / `CacheManager` view teardown:** cached views store the full `ManagedObjectReference` and `DestroyView` is invoked with the correct managed-object **type** string via `VimClient::invoke_void`, replacing use of the `View` stub typed only as `View` (which could send the wrong type for list vs container views).
- **Property cache / `Monitor::wait_updates`:** After absorbing `RequestCanceled`, a re-armed `WaitForUpdatesEx` can return a snapshot with no `filter_set` (or empty filter updates) but a non-empty version token when filter topology changes (`CreateFilter` / `DestroyPropertyFilter`) are still in flight—**vcsim** is a common trigger; any server that applies filter changes asynchronously can show the same race. Accepting that version made the session look “already synchronized” and could strand a newly registered filter’s initial enter set forever. The monitor now treats the first such response after a cancel as suspicious: it clears the tracked version and retries once within the existing absorbed-cancel budget; a genuinely empty session still converges on the retry.

## [0.4.3] - 2026-04-10

### Added

- **Wire logging:** `ClientBuilder::wire_logging` and `WireLoggingMode` for opt-in transport diagnostics on dedicated log targets (`vim_rs::wire::json`, `vim_rs::wire::soap`). Defaults to **`Off`**; no behavior change unless you enable it.
  - **`WireLoggingMode::Summary`** — request/response metadata (sizes, paths, status, duration) at [`log::Level::Debug`].
  - **`WireLoggingMode::Detailed`** — may include full request/response bodies at [`log::Level::Trace`] where allowed.
  - **`SessionManager`** traffic (login, logout, session APIs) never logs bodies in detailed mode; logs stay summary-style with `body_logging=denylisted` / `mode=summary` as applicable.
  - Import: `use vim_rs::WireLoggingMode;` (also available as `vim_rs::core::WireLoggingMode`).
  - Typical filters: `RUST_LOG=vim_rs::wire::json=debug`, `vim_rs::wire::soap=debug`; use `=trace` on a target only when you need detailed bodies.

### Changed

- **BREAKING:** `RootObjects` and `VsanObjectCatalog` now hold `VimClientHandle` (`Arc<dyn VimClient>`) instead of `Arc<Client>`. `RootObjects::new` / `VsanObjectCatalog::new` still accept `Arc<Client>` via coercion to the trait object. `RootObjects::client()` and `VsanObjectCatalog::client()` now return `VimClientHandle`; code that required `Arc<Client>` from those accessors must keep the concrete handle separately or adjust types.
- `CacheManager::new` and `new_with_property_collector` use `Arc<dyn VimClient>` in their signatures (equivalent to the existing `VimClientHandle` alias).
- `ObjectRetriever::new` uses `Arc<dyn VimClient>`
- **Wire logging:** When wire logging is not [`WireLoggingMode::Off`], legacy transport-oriented `trace!` lines that dump request/response payloads are **not** emitted for the same paths (dedicated `vim_rs::wire::*` logs are authoritative). Other library `debug!` / `trace!` diagnostics are unchanged.

## [0.4.2] - 2026-03-22

### Added

- 'vim_macros' supports `ManagedEntity`. It is sometimes useful to select fields from the base `ManagedEntity` type. This allows to select common properties like `name`, `parent` etc. irrespective of the actual type.
- `inventory_path` example is added. Invneotry paths are convinient way to address objects in VMware infrastructure. This example provides way to fetch the inventory path wiht a single PropertyCollector call. Logic is borrowed from `govmomi` project.
- `ValueElements::into_any()` (generated) and `VimAny::into_any()` to move polymorphic values into `Box<dyn std::any::Any>` for downcasting without manual `match` on every `ValueElements` variant.
- `PropertyValue` enum and `extract_property` in `vim_rs::core::client` for transport-agnostic narrowing of managed-object property fetches (JSON bytes vs. SOAP-parsed `VimAny`).

### Fixed

- SOAP/XML managed-object **property getters** (GET) no longer re-serialize `VimAny` to XML and then decode with the wrong shape (e.g. `Vec<String>` / `disabledMethod`). Property values flow as parsed `VimAny` and are narrowed with a zero-cost `Any` downcast on SOAP. ([#18](https://github.com/noclue/vim_rs/issues/18))
- Polymorphic boxed (`xsd:anyType`) deserialization preserves the correct `ValueElements` variant for each VIM discriminator when several wire types map to the same Rust type (for example `dateTime` vs `string`). This fixes `vim_retrievable!` / PropertyCollector handling of `dateTime` fields such as `Task.info.completeTime`, which previously failed with “expected PrimitiveDateTime, got string”. ([#19](https://github.com/noclue/vim_rs/issues/19))

### Changed

- `VimClient::fetch_property_raw` now returns `Result<Option<PropertyValue>>` instead of `Result<Option<Bytes>>`. JSON clients wrap bytes in `PropertyValue::Json`; SOAP clients use `PropertyValue::Parsed(VimAny)`. This matters only if you implement `VimClient` yourself; the built-in `Client` / `JsonClient` / `SoapClient` are updated.
- `Client::fetch_property` requires `T: miniserde::Deserialize + 'static` (needed for SOAP downcasting via `Any`).
- Generated managed-object property accessors use `extract_property` instead of `unmarshal` / `unmarshal_array` on the GET path; POST method calls are unchanged.

## [0.4.1] - 2026-03-21

### Added

- Experimental opt-in `xml` cargo feature for SOAP/XML transport against the VIM APIs.
- `ClientBuilder::transport(TransportMode)` to select `Json` (default), `Soap`, or `Auto`.

### Changed

- Public API remains aligned with `0.4.0`; the only intended user-facing API addition is the
  builder `transport()` option.
- `TransportMode::Auto` first probes the vCenter Hello System JSON API and falls back to SOAP/XML
  when that API is unavailable, which allows direct ESXi connections.
- When XML transport is used, Hello System negotiation is skipped. `client.api_release()` therefore
  reflects the build-time/library release behavior rather than a negotiated remote capability level.
  Use `client.service_content().about.api_version` when making decisions about server capability.
- Enabling `xml` increases release binary size by about 500 KB and increases debug build times by
  roughly 30-40%. Disabling the feature returns functionality, build times, and executable sizes to
  `0.4.0` levels.
- The XML changes also affect polymorphic JSON deserialization: if you manually deserialize such
  JSON while the `xml` feature is enabled, `_typeName` must appear before subtype fields.
- **Examples workspace** (`examples/`): consolidated runnable samples into the `snippets` crate.
  The former `macro_examples` binaries (`retrieve_host_info`, `retrieve_ds_hosts`, `vm_events`,
  `print_vm_addresses`, `retrieve_recent_task`) are now `snippets` binaries; the shared
  `connect()` helper lives in `snippets` as a small library (`snippets::connect`). Removed the
  separate `utils` and `macro_examples` workspace members. Run with
  `cargo run -p snippets --bin <name>` from `examples/`; see `examples/README.md` for the full list.

### Known limitations

- XML transport currently supports only the VIM APIs. Other APIs such as VSAN, SPBM/PBM, SMS, VSLM,
  and EAM will return errors when used over XML transport.
- XML support is currently an experimental hack. If it fails, enable `trace` logging for `vim_rs`
  and capture the failing request/response packets for debugging.

## [0.4.0] - 3.3.2026: The efficincy overhaul

### Added

- **`defaults` cargo feature** (opt-in): `Default` trait implementations for all generated structs, enums, and `Box<dyn Trait>` types.
  - Enables struct update syntax (`..Default::default()`) for concise construction, replacing verbose `None` fields.
  - Enum defaults use the first variant.
  - Trait object defaults (e.g., `Box::<dyn VirtualDeviceTrait>::default()`) create the base struct.
  - Enable with `vim_rs = { features = ["defaults"] }` in Cargo.toml.

- **MCP tools**: Updated API documentation and starter guide to align with vim_rs compositional inheritance, trait getter removal, and enum changes.
  - Traits now show "Fields (accessible via Deref)" instead of removed getter methods; usage examples use direct field access (`device.key`, `eth.mac_address`).
  - Structs document parent fields (e.g., `selection_spec_: SelectionSpec`) required for construction when the parent has meaningful fields.
  - Enums document `Other_` variant and `as_str()` / `from_str()` string conversion.
  - Managed objects note the distinction between property accessors and `*_task` methods.
  - Starter guide: new Step 3.6 "Compositional Inheritance — How Structs and Traits Use Deref" with parent field convention, construction examples, and multi-level Deref chain; Common Mistakes entry for parent field construction.
  - Added `mcp/MCP_GAPS.md` with gap analysis for implementer reference.

- **Serialization benchmarks**: Added `vim_rs/benches/miniserde_bench.rs` to measure miniserde serialization/deserialization performance.
- **Serialization tests**: Added `vim_rs/tests/serde_test.rs` to verify enum serialization round-trips with miniserde.

- **`vim_rs::vim_retrievable!` and `vim_rs::vim_updatable!` re-exported from `vim_rs`**: The
  `vim_macros` macros are now available directly via `use vim_rs::vim_retrievable;` and
  `use vim_rs::vim_updatable;`. Users no longer need a separate `vim_macros` dependency in
  `Cargo.toml` — `vim_rs = "0.4"` is sufficient.
  - `vim_macros` can be removed from `[dependencies]` in user crates.
  - The `vim_macros` crate remains published separately for users who prefer explicit imports.

- **Helper utilities for miniserde** (`vim_rs::types::mini_helpers`):
  - `from_value(v: miniserde::json::Value) -> Result<T>` — deserializes a `miniserde::json::Value` into any `T: miniserde::Deserialize`; equivalent to `serde_json::from_value`.
  - `Base64` — a newtype wrapper around `Vec<u8>` that serializes/deserializes as a Base64-encoded JSON string, required because miniserde has no built-in bytes type.
  - `replay_value_to_visitor()` — low-level helper that feeds a parsed `miniserde::json::Value` to an arbitrary miniserde `Visitor`; useful when you need to deserialize a value whose concrete type is not known at parse time.
- **`ValueElements::as_str()`**: Returns the VIM API type name as it appears in the OpenAPI specification.
  - Useful for type discrimination, logging, and debugging when working with `VimAny` and dynamic property values.
  - Example: `ValueElements::PrimitiveString(_)` returns `"string"`, `ValueElements::ArrayOfManagedObjectReference(_)` returns `"ArrayOfManagedObjectReference"`.

### Changed

- **BREAKING: Replaced `serde`/`serde_json` with `miniserde` for all JSON serialization**.
  - All generated types now derive `miniserde::Serialize` and `miniserde::Deserialize` instead of the `serde` equivalents.
  - **Dependencies removed**: `serde`, `serde_json`, `erased-serde`.
  - **Dependencies added**: `miniserde`.
  - Affects all types in `vim_rs::types` (structs, enums, trait objects).
  - **Performance benefits**: faster compilation, smaller binary sizes, and reduced LLVM IR complexity.
  - **Migration guide** for users upgrading from 0.3.0:
    - Replace `use serde::{Serialize, Deserialize}` with `use miniserde::{Serialize, Deserialize}`.
    - Replace `serde_json::from_str(&s)` with `miniserde::json::from_str(&s)`.
    - Replace `serde_json::to_string(&v)` with `miniserde::json::to_string(&v)`.
    - Replace `serde_json::from_value(v)` with `vim_rs::types::mini_helpers::from_value(v)`.
    - `miniserde` supports only a subset of the serde data model (no `#[serde(rename)]`, no flattening, no untagged enums). vim_rs generated types are already adapted to miniserde's constraints.

- **BREAKING: Compositional inheritance using Deref/DerefMut**.
  - Child structs no longer have parent fields expanded inline. Instead, they contain a single parent field (e.g., `virtual_ethernet_card_: VirtualEthernetCard`).
  - Child structs implement `Deref` and `DerefMut` to their parent, providing seamless field access.
  - Access parent fields directly: `device.key` instead of the old expanded field pattern.
  - This change significantly reduces generated code size while maintaining ergonomic field access.
  - **Migration**: Field access patterns remain the same due to Deref coercion. No code changes needed for read access.

- **BREAKING: Removed trait getter methods (`get_*`)**.
  - Trait getter methods like `get_key()`, `get_mac_address()`, `get_backing()` are removed.
  - Use direct field access via Deref instead: `device.key`, `eth.mac_address`, `device.backing`.
  - **Migration**: Replace `obj.get_field()` with `obj.field` or `&obj.field` for references.
  - Example: `eth.get_mac_address()` → `&eth.mac_address`

- **BREAKING: Removed DataObject trait methods**.
  - The `DataObjectTrait` no longer has getter methods.
  - Empty descendant types (those with no additional fields beyond their parent) are pruned from the hierarchy.
  - This simplifies the type hierarchy and reduces code size.

- **BREAKING: Enum `as_str()` now returns `&str` with instance lifetime** instead of `&'static str`.
  - This enables `as_str()` to return the actual string value held in `Other_` variants.
  - Previously, `Other_` variants would return the placeholder string `__OTHER__`.
  - Now, `as_str()` returns the actual runtime value, providing much better debugging and error messages.

- **BREAKING: Removed `From<EnumType> for &'static str` implementations**.
  - Use `.as_str()` method instead of `.into()` or `From::from()` for string conversion.
  - Example: `my_enum.as_str()` instead of `my_enum.into()`.
  - this applies to the `ValueElements` enum too.

- **Performance: Replaced macro-based enum derives with PHF (Perfect Hash Function) maps**.
  - Removed `serde::Deserialize`, `serde::Serialize`, and `strum_macros::IntoStaticStr` derives from all ~300+ enums.
  - Manual implementations use PHF maps for O(1) string-to-enum lookups.
  - PHF maps are generated at code-generation time using `phf_codegen`, eliminating compile-time macro expansion overhead.
  - Expected compile time improvements: 5-10% for incremental builds, 3-5% for clean builds.
  - Expected LLVM lines reduction: 20,000-40,000 lines from enum deserialize implementations.

- **Code generation: New `enum_impls.rs` module**.
  - Generates individual PHF maps for each enum (e.g., `MO_TYPES_ENUM_MAP`, `ENTITY_REFERENCE_ENTITY_TYPE_ENUM_MAP`).
  - Generates manual `Serialize`, `Deserialize`, `Display`, and `Debug` implementations.
  - Each enum's PHF map provides constant-time lookups for string-to-variant conversion.

- **Examples updated** to use direct field access instead of trait getter methods and `.as_str()` API.

### Deprecated

### Removed

- **BREAKING: `serde`, `serde_json`, and `erased-serde` dependencies removed**.
  - Replace with `miniserde` and `vim_rs::types::mini_helpers` as described in the Changed section above.

- **BREAKING: `strum_macros` derive removed from all enums**.
  - `#[strum(serialize = "...")]` attributes no longer used.
  - String conversions now handled by generated PHF maps and manual implementations.

- **BREAKING: Trait getter methods removed** (see Changed section for migration).

### Fixed

### Security

## [0.3.0] - 2025-12-28

### Added

- **`TaskTracker`**: High-level API for awaiting vSphere `Task` completion using PropertyCollector.
  - Efficient background monitoring with shared `ListView` and incremental updates.
  - Two APIs: `wait::<T>()` for convenient deserialization and `wait_any()` for zero-allocation path.
  - Automatic resource management: background loop starts lazily and stops when all tasks complete.
  - Memory efficient: tasks are evicted from cache immediately upon reaching terminal state.
  - See `examples/snippets/src/vm_rename.rs` and `vim_rs/tests/task_tracker_integration.rs`.

### Changed

- **BREAKING: Managed object stubs now use `VimClient` dynamic trait** instead of concrete `Client` type.
  - Stubs store `Arc<dyn VimClient>` internally, allowing for easier testing and mocking.
  - The concrete `Client` implements `VimClient`, so existing code using `client.clone()` continues to work.
  
- **BREAKING: `ObjectCacheListener` now returns `CacheAction` from `on_new/on_update`**.
  - Listeners can request immediate eviction (`CacheAction::Evict`) to take ownership of cached objects via `on_remove(T)`.
  - Useful for objects that won't change after reaching a terminal state (e.g., completed Tasks).
  - ⚠️ **Warning**: Evicting an object that later receives updates from the server will cause an error.

### Removed

- **BREAKING: `SharedRefCacheProxy`** removed.
  - `CacheManager` requires caches to be `Send + Sync` (used from async tasks, may move between threads).
  - Use `ReadWriteCacheProxy` (`Arc<RwLock<_>>`) or pass `ObjectCache<T>` directly instead.

### Fixed

- Examples updated to use thread-safe cache patterns required by `CacheManager` (`Send + Sync`).
