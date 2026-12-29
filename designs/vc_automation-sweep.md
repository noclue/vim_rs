# Phase 4: a generated read-only sweep

**For implementation · 21 December 2026.** This document specifies `vc_sweep`, a tool that calls many read operations on a real vCenter through the generated bindings and reports where the bindings and the server disagree. It is one slice of phase 4 of the [master plan](vc_automation-spec.md). Fixtures for other services and task results are separate work.

**Ground rules for the implementer:**
- Work in `/Users/kiril/projects/rust/vim-rs` on branch `topic/vc_automation`.
- **Commit nothing.** Leave every change in the working tree for review: no `git add`, `git commit`, `git stash` or push.
- Don't touch `vc_auto`, the spec files in `vc_auto_build/data/`, `vc_spec_patch`, `vc_core`, `vim_rs`, `vim_build`, or anything outside this repository.
- Don't run anything against a vCenter. The owner runs the live sweep.
- Don't read `.env` files.
- Run cargo as `RUSTUP_HOME=/Users/kiril/.rustup CARGO_HOME=/Users/kiril/.cargo /Users/kiril/.cargo/bin/cargo`, adding `--offline` where the dependencies are already cached.

## 1. Why

On a real vCenter, `content_library` failed because the spec spells `guest_OS` as `guest_os`. A required field with a wrong name fails the decode. An optional one is silently empty, and its value lands in `additional_properties_`, which is how `memory_size_MiB` was lost. We patched 113 names from the metamodel, but the metamodel tells us names, not behaviour. The sweep finds what only a server shows:
- responses that don't decode
- error bodies that don't decode
- fields the server sends that the model doesn't declare
- enum values the model doesn't know
- operations the server doesn't have

## 2. Scope

**GET operations, two levels:**
1. **Level 1:** every GET with no required input: 193 operations, 192 after the exclusions below. 51 of them take an optional `options: &…Options` argument; pass `&Default::default()`.
2. **Level 2:** every GET whose only required input is one path parameter, and whose value a level 1 list supplies: 128 operations, 121 after the exclusions. 4 of the 128 also take `options`, 3 after the exclusions, which is passed the same way.

**Excluded, with the reason shown in the report:**
- **Every `$Task` operation:** the operation ID ends in `$Task`, or the path contains `vmw-task=true`. Such a GET starts a task on the server.
- **A short list in the generator,** `SWEEP_EXCLUDED: &[(&str, &str)]` of operation ID and reason. It starts with one entry: `Vcenter.Identity.Broker.Tenants.OperatorClient_get`, "returns a live operator token". Add to it when a GET turns out to change state or return secrets.

**Safety:** most GETs change nothing, but vendor GETs aren't all like that. `$Task` GETs start tasks, `OperatorClient_get` issues a token, and `Cis.Session_get` updates the session's last access, which is harmless. With the exclusions, the sweep is meant for lab vCenters. Running it on production is the owner's decision.

**Not in this version:**
- query-parameter relations, such as `/content/library/item?library_id`
- paths with two or more IDs
- pagination beyond the first page
- checking requests

**Counts on the 9.1.2.0 spec:** 633 GETs. Pairing finds 193 at level 1 and 128 at level 2. The exclusions remove one at level 1 (`OperatorClient_get`) and seven `$Task` GETs at level 2, so the sweep calls 192 + 121. §9 pins both sets of numbers.

## 3. The crate, `vc_sweep`

`vc_sweep/` is a new top-level crate, beside `vc_spec_patch/`. It has its own lockfile, isn't in any workspace, and isn't published. `vc_auto` doesn't change.

```
vc_sweep/
  Cargo.toml       vc_auto = { path = "../vc_auto", features = ["ureq"] }; ureq 3 (same version and
                   features as vc_auto: default-features = false, "rustls"); dotenvy; publish = false
  Cargo.lock       tracked
  .gitignore       target/ and src/generated/
  README.md        what it is, how to generate, how to run, what the report means, privacy
  src/lib.rs       pub mod probe; pub mod scan; pub mod report; pub mod generated;
  src/main.rs      arguments, client, login, run, logout, printing
  src/probe.rs     the Probe trait and UreqProbe
  src/scan.rs      the Debug scanner (§6)
  src/report.rs    outcomes, aggregation, printing (§7)
  src/generated/   written only by vc_auto_build: mod.rs and manifest.json
  tests/           offline tests (§9)
```

- The code is split into a library and `main.rs` so that `tests/` can call `run` with a fake probe.
- **Dependencies:** no clap; parse the few arguments by hand, as `vc_spec_patch` does. Use `anyhow` in `main.rs` only if you need it.
- **Build order:** `vc_sweep` compiles only after the generator has written `vc_auto/src/api` and `vc_sweep/src/generated`, both of which git ignores. The README says so, as `examples/README.md` does.

**Public `vc_auto` API only.** You need:
- `vc_auto::api::…` stubs
- `SansIo`, `Call`, `UreqClient`, `Auth`, `Error`, `ApiError`, `ErrorDetail` and `ErrorType`

If something can't be done through public API, stop and report it. Don't change `vc_auto`.

## 4. Generator changes, in `vc_auto_build`

1. **`generator/publish.rs`:** `validate_destination`, `publish_tree` and `check_tree` take the tree's folder relative to the crate root as a parameter: `src/api` for `vc_auto`, `src/generated` for `vc_sweep`. Each tree keeps its own `manifest.json` and the same safe-publishing rules. The error message "the generator writes only src/api/" names the folder it was given.
2. **CLI, `src/cli.rs`:**
   - Add `--sweep-out <crate root>`, defaulting to `../vc_sweep` relative to `CARGO_MANIFEST_DIR`, like `--out`.
   - A normal run writes both trees, and `--check` checks both.
   - The crate root must already exist, as for `--out`. If it doesn't, fail before writing anything; the handwritten `vc_sweep` crate is created first.
   - There is no `--interface` flag, and none is added.
3. **New module, `generator/sweep.rs`:** it builds the sweep from the loaded model and emits `src/generated/mod.rs` (§5). The operation and type names it emits must come from the same naming functions that emit the stubs, so the two can't drift apart.

Rerunning the generator must leave `vc_auto/src/api` byte-for-byte unchanged.

## 5. Generated code

### Pairing

For a GET whose only required input is one path parameter `{x}`, take the path up to `/{x}`. If a level 1 GET has exactly that path, its result supplies `x`. Each path has at most one input-free GET, so a parameter never has two candidate lists. All level 2 GETs fed by the same list share one list call.

### Where the ID comes from

Counts before exclusions; after them, the named-field row drops from 72 to 65 and the others stay.

| List result type | IDs | Count |
|---|---|---|
| `Vec<String>` | each element | 31 |
| `Vec<S>`, where `S` has a field whose wire name equals the parameter, ignoring `_`, `-` and case | that field, e.g. `resource_pool` for `{resourcePool}` | 72 |
| `Vec<S>` without such a field, but with `id` | `id` | 2 |
| a map | its keys | 17 |
| a struct with `items: Vec<S>` | the rules above, applied to `items` | 6 |
| anything else | not covered | 24 |

- If the ID field is `Option<String>`, `None` items are skipped.
- If the ID isn't a string, the operation is not covered, with the reason `ID is not a string`.

### Shape of the generated code

```rust
// vc_sweep/src/generated/mod.rs, generated
use crate::probe::Probe;

pub fn run(p: &mut impl Probe) {
    let c = vc_auto::SansIo;

    const VM_LIST_DEPENDENTS: &[&str] = &["Vcenter.VM_get", "Vcenter.Vm.Hardware_get" /* … */];
    if p.wants(&["Vcenter.VM_list"]) || p.wants(VM_LIST_DEPENDENTS) {
        if let Some(list) = p.call("Vcenter.VM_list", vc_auto::api::vcenter::Vm::new(&c).list(&Default::default())) {
            let ids: Vec<&str> = list.iter().map(|s| s.vm.as_str()).collect();
            p.listed("Vcenter.VM_list", ids.len()); // all items, before --per-list
            if ids.is_empty() {
                p.skipped(VM_LIST_DEPENDENTS, "Vcenter.VM_list returned no items");
            } else if p.per_list() == 0 {
                p.skipped(VM_LIST_DEPENDENTS, "--per-list 0");
            }
            for id in ids.iter().take(p.per_list()) {
                if p.wants(&["Vcenter.VM_get"]) {
                    p.call("Vcenter.VM_get", vc_auto::api::vcenter::Vm::new(&c).get(id));
                }
                // … every other GET fed by Vcenter.VM_list …
            }
        } else {
            p.skipped(VM_LIST_DEPENDENTS, "Vcenter.VM_list failed");
        }
    }

    // … every other level 1 GET and its dependents, in operation ID order …

    p.not_covered("Content.Library.Item_get", "no input-free list at /content/library/item");
    p.not_covered("Vcenter.Foo.Bar_get$Task", "starts a task");
    // … every GET that isn't called, exactly once …
}
```

- No `?`, no `unwrap`, no `serde_json`.
- The stub method names and argument order come from the stub generator, so the example names above are illustrative.
- `skipped` records only the operations that `wants` selects.
- Operation IDs differ in case across levels: `Vcenter.VM_list` and `Vcenter.VM_get`, but `Vcenter.Vm.Hardware_get`. Copy them from the spec, never derive one from another.

### `not_covered` reasons, a fixed set

- `starts a task`
- `excluded: <reason from SWEEP_EXCLUDED>`
- `needs a request body`
- `needs a required query parameter`
- `needs 2 or more path parameters`
- `no input-free list at <prefix path>`
- `list result has no usable ID`
- `ID is not a string`
- `options type has no Default`

Use the first that applies, in this order. Every GET in the spec that isn't called appears exactly once in the generated code. The probe records `not_covered` only for operations that `wants` selects, so a filtered run reports only what it was asked about.

### The `Probe` trait, handwritten in `src/probe.rs`

```rust
pub trait Probe {
    /// True if any of these operations is selected by --only / --skip.
    fn wants(&self, operations: &[&'static str]) -> bool;
    /// Sends the call, records the outcome, and returns the value. Never panics on a server answer.
    fn call<T: std::fmt::Debug + Send + 'static>(&mut self, operation: &'static str, call: vc_auto::Call<T>) -> Option<T>;
    fn per_list(&self) -> usize;
    fn listed(&mut self, operation: &'static str, ids: usize);
    fn skipped(&mut self, operations: &[&'static str], reason: &str);
    fn not_covered(&mut self, operation: &'static str, reason: &'static str);
}
```

`UreqProbe` owns the `UreqClient` and the `Report`. `main` takes the report from it after `run`.

Classification and recording live in one function shared by every probe, `report::record<T: Debug>(&mut Report, operation, Result<T, vc_auto::Error>) -> Option<T>`. It does the scanning of §6 and the classification of §7. `UreqProbe::call` executes the call with `UreqClient` and passes the result to it. The test probe of §9 does the same with a result it builds itself.

## 6. Unknown fields and enum values: the `Debug` scanner

Every generated struct keeps undeclared fields in `additional_properties_`, and every enum keeps unknown values in `Other_`. `UreqProbe::call` formats each decoded value with `{:?}` in memory and passes the text to `scan::scan(&str) -> Vec<Finding>`.

**Findings:**
- `UnknownField { path, key }` for each key of a non-empty `additional_properties_: {…}`
- `UnknownVariant { path, value }` for each `Other_("…")`

**Paths:** the scanner follows the nesting and builds a path such as `hardware.cpu.cores_per_socket_auto`:
- `Type { field: … }` adds `.field`
- `[…]` adds `[i]`
- `{"key": …}` adds `["key"]`
- `Some(…)` adds nothing

The path uses Rust field names. Strip `r#`, so `r#type` reads `type`. The text inside `additional_properties_` is midiserde `Value` debug output: report its keys and don't descend into it.

**Strings:** `Debug` output escapes strings, so the scanner tracks `"…"` with `\"` and `\\` escapes. Braces, brackets and the text `Other_(` inside a string never count.

**Error bodies:** for an `Error::Api` whose `detail()` is `ErrorDetail::Vapi(inner)` or `ErrorDetail::Oauth(inner)`, scan `{:?}` of `inner`, the generated error struct. Don't scan `{:?}` of the `ErrorDetail` itself: its handwritten `Debug` prints only the error type. The findings are reported under the same operation with the prefix `error.`.

**Known limits:**
- **Format stability.** Rust doesn't promise a stable `Debug` format. Pin the shapes with the tests in §9.
- **Redacted types.** 53 types in 45 files have a handwritten `Debug` that redacts secrets and leaves out `additional_properties_`, ending with `finish_non_exhaustive()`. Unknown fields inside them aren't seen. Name this in the README.
- **Secrets in memory.** Some responses hold secrets that aren't redacted, such as `access_token` in the broker's `TokenInfo`. The formatted text is scanned and dropped. It is never printed, logged or written.

## 7. Outcomes and the report

**Classifying one call:**

| Result | Outcome | Counts as failure |
|---|---|---|
| `Ok(v)`, nothing found by the scanner | `ok` | no |
| `Ok(v)` with findings | `extra` (fields) and/or `variant` (enum values) | no |
| `Err(Error::Decode { expected, .. })` | `decode`, detail: `expected` | **yes** |
| `Err(Error::Api(e))` with `error_type() == OperationNotFound` | `missing` | no |
| `Err(Error::Api(e))`, status 404, `detail()` is `Other` | `missing` | no |
| `Err(Error::Api(e))`, `detail()` is `Other`, JSON content type (below) | `error-body`: an error body that doesn't decode | **yes** |
| `Err(Error::Api(e))`, any other case | `error`, detail: status and `error_type()`, or "non-JSON body" | no |
| `Err(Error::TooLarge { status, limit })` | `too-large` | no |
| `Err(Error::Transport(_))` | `transport`, detail: a kind (below) | no |
| `Err(Error::Argument { name, .. })` | `argument`: the sweep built a bad request | **yes** |

- **A 404 with a vAPI `NOT_FOUND` body** is `error`, not `missing`. Typically an object disappeared between the list and the get.
- **JSON content type:** the response's `content-type` header, name matched case-insensitively, whose media type before any `;` is `application/json` or ends in `+json`, ignoring case. Get the headers from `ApiError::response()`.
- **Transport kind:** downcast the `BoxError` to `ureq::Error` and map its variant to one of `timeout`, `connect`, `tls`, `io` or `other`. **Never print its `Display`:** it can contain the URL, and the URL contains IDs.

**Aggregation.** The report has one line per operation, outcome and detail, with a count. One operation can have several lines, such as `ok ×2` and `extra ×1 hardware.cpu.foo`. A finding path appears once per operation, however many calls produced it.

**Order:**
- operations by ID
- within one operation: `decode`, `error-body`, `argument`, `error`, `transport`, `too-large`, `missing`, `variant`, `extra`, `ok`, `skipped`
- `not covered` last, grouped by reason, with counts. List the operations only with `--verbose`.

**Example:**

```
vCenter 9.0.0.0 build 24755230, sweep of the 9.1.2.0 spec, 3 items per list
ok          Cis.Tagging.Category_list                  ×1   12 items listed
ok          Cis.Tagging.Category_get                   ×3
extra       Vcenter.VM_get                             ×2   hardware.cpu.cores_per_socket_auto
ok          Vcenter.VM_get                             ×1
variant     Vcenter.Vm.Hardware.Disk_list              ×1   [0].type = "NVME_FILE"
decode      Content.Library_get                        ×1   expected Content.LibraryModel
error       Vcenter.Namespaces.Instances_list          ×1   503 SERVICE_UNAVAILABLE
missing     Vcenter.Deployment_get                     ×1
skipped     Vcenter.Vm.Hardware_get                         Vcenter.VM_list returned no items
not covered 312 operations: 140 no input-free list, 98 needs 2 or more path parameters, …
summary     ok 210, extra 7, variant 1, decode 1, error-body 0, error 14, missing 9, …
```

The example is illustrative; the exact column widths are free.

**Version line:** `main` calls `vc_auto::api::appliance::system::Version::new(&client).get()` once before `run`, and prints `version` and `build`. On failure it prints `vCenter version unknown`. The sweep calls `Appliance.System.Version_get` again and reports it like any other operation.

**Privacy:**
- **The report may contain:** operation IDs, counts, status codes, vAPI error types, field paths, unknown field names, unknown enum values, the expected type of a failed decode, the vCenter version and build, and the transport kind.
- **Never in the report:** response values, error messages, IDs used for traversal, URLs, or the `Display` of any error.

Unknown field names and enum values are part of the server's vocabulary, not instance data. That's why they may appear.

**Exit codes:**
- `0`: no failures
- `1`: any `decode`, `error-body` or `argument`
- `2`: the run couldn't start, because of bad arguments, an origin error or a failed login

## 8. The program

```sh
cd vc_sweep
VIM_SERVER=vc.example VIM_USERNAME=… VIM_PASSWORD=… cargo run -- [options]
```

- **Server:** `VIM_SERVER` is a host name, `host:port`, or a full `https://…` origin. Prefix `https://` when there's no scheme. Check the result with `vc_auto::check_origin`. Load `.env` with `dotenvy` the way the samples do.
- **TLS:** certificates are verified by default. `--insecure` builds the `ureq` agent with verification disabled, for lab servers. Unlike `vc_spec_patch dump`, which always skips verification, the sweep only does so on request.
- **Timeouts:** a global timeout per call of 60 s on the agent, which `--timeout SECS` overrides.
- **Session:** log in with `Auth::Login`, then use `Auth::Session` with the token (`UreqClient::with_auth`). Log out with `DELETE /api/session` after `run`, including when `run` panics: use a guard whose `Drop` logs out, and ignore its error. If login fails, print the outcome class only, not the message, and exit 2.

**Options:**
- `--per-list N`: the IDs to follow from each list. Default 3. `0` is allowed: level 2 operations are then `skipped` with the reason `--per-list 0`.
- `--only PREFIX` and `--skip PREFIX`: repeatable, matched case-sensitively against operation IDs, e.g. `--only Vcenter.VM_ --only Vcenter.Vm.` for the VM list, the VM get and everything under a VM. IDs differ in case (§5), so `--only Vcenter.VM` alone matches only `Vcenter.VM_list` and `Vcenter.VM_get` and the like. An operation is selected if it matches some `--only` (or there's none) and no `--skip`. A list operation is called if it, or any of its dependents, is selected. It is reported either way, because it was sent.
- `--verbose`: list the uncovered operations by name.
- `--insecure` and `--timeout SECS`, as above.
- `--help`.

## 9. Tests, all offline

**In `vc_auto_build`:**
- **Pairing**, on small synthetic specs. One case per row of the ID-source table in §5, plus an optional ID, an ID of type integer, a path with no list, and a `$Task` GET. Check the emitted calls, using the same naming functions as the stubs.
- **Coverage on the real spec:**
  - Every GET appears exactly once in the generated `run`: as a call, or in `not_covered`.
  - Calls plus `not_covered` equal 633.
  - No called operation is `$Task` or in `SWEEP_EXCLUDED`.
  - Pairing before exclusions: 193 at level 1, 128 at level 2, and the §5 rows 31 / 72 / 2 / 17 / 6, with 24 lists unusable.
  - Called after exclusions: 192 at level 1, 121 at level 2, and the named-field row 65.
  - These are the numbers for the 9.1.2.0 spec. A new spec must update them deliberately.
- **CLI and publishing:**
  - A normal run writes both trees, each with a manifest.
  - `--check` reports a changed file in `src/generated`.
  - A missing `--sweep-out` root fails before anything is written.
  - `vc_auto/src/api` is unchanged by the new code: compare against a snapshot taken before your change, and report the result.

**In `vc_sweep`:**
- **Scanner**, `tests/scan.rs`, on `{:?}` of **real generated types** built in the test, not handmade structs:
  - a nested `Option` struct
  - a `Vec` of structs
  - a `BTreeMap` field
  - non-empty `additional_properties_` two levels down, with a nested `Value`
  - an `r#type` field
  - an `Other_` inside a `Vec`
  - `None`
  - a string value containing `{`, `}`, `[`, `"`, `\` and `Other_(`, which must not produce findings
- **Run**, `tests/run.rs`, with a fake probe. It takes the call apart with `Call::into_parts`, looks the operation up in a table, and passes the result to `report::record` (§5). A table entry is one of:
  - status, headers and body: build `vc_auto::Response::new(status, headers, limits)`, `push` the body, and decode it with the call's own `Decoder`
  - the same with a small `Limits { success_body, .. }`, which yields `TooLarge`
  - a transport error: `Error::Transport(Box::new(<a ureq::Error>))`
  - a list returning the ID `""`: the stub then fails with `Error::Argument`, which covers the `argument` outcome without constructing it

  It checks that:
  - `per_list` limits the get calls, and `0` records the dependents as skipped
  - `listed` receives the list's full length, not the length after `per_list`
  - an empty or failed list leads to `skipped`, with no calls
  - `--only` and `--skip` select as §8 says, including a list called for a selected dependent
  - every outcome row of §7 is produced by a table entry
  - `not_covered` respects `--only` and `--skip`
  - an unknown field in a vAPI error body is reported with the `error.` prefix
- **Privacy:** fixture bodies contain sentinel strings in values, IDs and error messages, and the printed report contains none of them.
- **Report:** aggregation and ordering on a hand-built set of outcomes.

## 10. Acceptance

**In `vc_auto_build`:** `cargo test --locked`, then a full generation, then `--check`, which must be clean for both trees.

**In `vc_sweep`:**
- `cargo test --locked`
- `cargo clippy --locked --all-targets`, with no warnings
- `cargo fmt --check`
- `cargo run --locked -- --help`
- Without `VIM_SERVER`, the program exits 2 with a short message.

**In `vc_auto`:** `cargo test --locked`. It still passes, and `git status vc_auto` shows nothing.

**Hand back** a short report, with nothing committed:
- the changed and new files
- the result of each check
- the generated `run`'s counts: calls, lists and each `not_covered` reason
- the size of `src/generated/mod.rs`
- anything you had to decide yourself

## 11. Open questions, not for this implementation

1. Should `missing` count as a failure when the server's version is at least the spec's? Decide once we have a 9.1.2.0 server.
2. Query-parameter relations, such as library → items, would reach perhaps 30–60 more operations. That's a later step.
