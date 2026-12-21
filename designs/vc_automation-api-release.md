# Phase 4: the ambient `api_release` query parameter

**For implementation · 22 December 2026.** This document adds an optional API release to the `vc_auto` clients, which then send it as the query parameter `api_release` on every request. It also documents the two operations that need it, and lets `vc_sweep` pass it on. It belongs to phase 4 of the [master plan](vc_automation-spec.md). Negotiating the release with `hello` belongs to `vc_core` in phase 5 and isn't part of this work.

**Ground rules for the implementer:**
- Work in `/Users/kiril/projects/rust/vim-rs` on branch `topic/vc_automation`.
- **Commit nothing.** Leave every change in the working tree for review: no `git add`, `git commit`, `git stash` or push.
- **Don't touch:**
  - `vc_core`, `vim_rs` or `vim_build`
  - the spec files in `vc_auto_build/data/`
  - `vc_spec_patch`
  - anything outside this repository
- Don't hand-edit generated files under `vc_auto/src/api/` or `vc_sweep/src/generated/`. Change the generator and regenerate.
- Don't run anything against a vCenter, and don't read `.env` files. The owner runs the live checks of §7.
- Run cargo as `RUSTUP_HOME=/Users/kiril/.rustup CARGO_HOME=/Users/kiril/.cargo /Users/kiril/.cargo/bin/cargo`, with `--offline`.
- Run `cargo fmt` only inside the crates you change, and check `git diff --stat` afterwards for files you didn't mean to touch.

## 1. What we found

On vCenter 8.0.3 (build 24305161), the owner found the following by hand with `curl`:

| Request | Answer |
|---|---|
| `GET /api/vcenter/environment-browser/config-targets?clusters=domain-c…` | 400 `INVALID_ARGUMENT`, message `com.vmware.vcenter.environmentbrowser.InvalidArgument`: "Invalid or missing argument: api_release." |
| the same with `&api_release=8.0.3.0` | 200, the config target |
| the same with the header `vmware-api-release: 8.0.3.0` instead | the same 400 as without |
| `GET /api/vcenter/vm?api_release=8.0.3.0` | 200, the normal VM list |
| `GET /api/vcenter/vm?app_release=8.0.3.0` | 400, `com.vmware.vapi.rest.unsupportedProperty` |

Conclusions:
- **`api_release` is reserved across the REST API.** It's accepted on an operation that never mentions it, while any other unknown query name is rejected. It is a query parameter, not a header.
- **Only some services require it.** The error comes from the EnvironmentBrowser service, not from the vAPI framework. The result, `config_target`, is VIM data, a `ConfigTarget` with `_typeName`. The service most likely uses VIM's version-aware serialiser, which hides types and fields newer than the client's release. So the value says **which release the client can parse**, not which release the server runs.
- **Confirmed: the server filters by release.** With `api_release=7.0.0.0`, `config_target` lacks exactly two fields that `8.0.3.0` returns: `sevSupported` and `maxSimultaneousThreads`. `vim_rs` marks them ***Since*** 7.0.1.0 and 8.0.0.1. No other field differs. `config-option-descriptors` answers the same for both releases.
- **The spec never declares it as a parameter.** Two operations mention it only in their description: "This operation requires additional `api_release` request parameter which must be used to guarantee compatibility with future releases of the API." Those operations are `Vcenter.EnvironmentBrowser.ConfigTargets_get` and `Vcenter.EnvironmentBrowser.ConfigOptions_get`. vCenter's own metamodel doesn't declare it either.
- **The value can come from `Vcenter.System_hello`,** `POST /api/vcenter/system?action=hello`. That operation negotiates a release from the client's list and is already generated as `vc_auto::api::vcenter::System::hello`.

A separate vCenter bug, not fixed here: these EnvironmentBrowser operations also fail with 400 "Missing field in compound: [params]" when no optional filter is given, because the REST layer doesn't build the required `params` structure. Callers must pass at least one filter, such as `clusters`.

## 2. Design

The release belongs to the connection, not to individual operations. A client may carry one release, and adds it to every request it sends. Stubs, models and the generated request encoding don't change.

**Why not a stub argument on the two operations:** the parameter is ambient. If later releases require it on more operations, a client-level setting covers them without regenerating. A per-operation argument would also invite different values on one connection.

**Why off by default:** sending a release can change what a server returns. A client shouldn't claim a release unless its caller chose one.

## 3. `vc_auto::core` changes

### 3.1 `Request::add_api_release`

```rust
impl Request {
    /// Appends `api_release=<release>` to the query, unless the target already has an
    /// `api_release` parameter. vCenter reserves this name on every operation.
    pub fn add_api_release(&mut self, release: &ApiRelease);
}
```

- **Placement:** append `?api_release=…` if `target` has no `?`, otherwise `&api_release=…`. Targets such as `/api/vcenter/system?action=hello` already contain `?`.
- **Encoding:** encode the value with the same percent-encoding as other query values: make `encode` in `op.rs` `pub(crate)` and call it. Valid releases contain only characters it leaves alone, but don't rely on that.
- **Existing parameter:** if the query already has a segment whose name is exactly `api_release`, leave the target unchanged. The name of a segment is the text between `?` or `&` and the next `=`, or the whole segment if it has no `=`. A substring match would also hit `xapi_release`. Generated targets have no `#fragment`; ignore that case.
- **Use from `SansIo`:** callers who send requests themselves use this method, so it is public.

### 3.2 `ApiRelease`

```rust
/// An API release such as `8.0.3.0`, as `Vcenter.System_hello` negotiates it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiRelease(String);

impl ApiRelease {
    pub fn new(release: &str) -> Result<Self, Error>;
    pub fn as_str(&self) -> &str;
}
```

- **Validation:** non-empty, at most 64 bytes (`hello`'s own limit), and only ASCII digits, letters, `.`, `-` and `_`.
- **Otherwise:** `Error::Argument { name: "api_release", reason: … }`.
- **No version parsing:** don't parse or compare versions. The server decides what a release means.
- **Re-export:** from the crate root, like `Auth`.

### 3.3 Clients

**`Client` (async, any `Transport`):**
- Add `api_release: Option<ApiRelease>`, with `pub fn with_api_release(mut self, release: ApiRelease) -> Self`, matching `with_limits`.
- In `Execute::execute`, after `call.into_parts()` and before `transport.send`, call `request.add_api_release(...)` when it's set.

This covers `ReqwestTransport` and every custom transport. Don't add it to `ReqwestTransport` itself.

**`UreqClient`:**
- Add the same field and `with_api_release`.
- Add it in `execute` before `send_ureq`.
- **Pitfall:** `UreqClient::with_auth` builds a new struct field by field. It must carry `api_release` over, and a test covers that (§6).

**`SansIo`:** unchanged. Callers use `Request::add_api_release`.

**Both clients:** `Debug` shows the release, which is not secret.

**Docs:** each `with_api_release` gets a doc comment saying:
- It is sent with every request as the query parameter `api_release`.
- **Its meaning:** set it to the release whose types the application can parse. A server may hide newer types and fields from older releases, so it doesn't have to be the server's release. It is typically the result of `System::hello`.
- `EnvironmentBrowser.ConfigTargets_get` and `ConfigOptions_get` fail without it.
- **Default:** unset, so no release is sent.

### 3.4 Login and logout

`POST /api/session` gets the parameter like any other request. `login_allowed` already compares only the path before `?`, so basic authentication still works. A test pins that (§6). Whether vCenter accepts `api_release` on `POST` and `DELETE /api/session` is checked live (§7).

## 4. Generator change: document the two operations

The stub generator (`method_docs`) appends one doc paragraph, as its own paragraph, to every operation whose description contains the text `requires additional \`api_release\` request parameter`:

```rust
/// Requires a client with an API release: see `Client::with_api_release`.
/// The operation fails with `INVALID_ARGUMENT` without one.
```

- **No list:** detect the text instead of listing operation IDs, so a new spec documents new cases by itself.
- **The test** asserts that exactly `Vcenter.EnvironmentBrowser.ConfigTargets_get` and `Vcenter.EnvironmentBrowser.ConfigOptions_get` get the paragraph on the 9.1.2.0 spec.
- **No other generated change.** Regenerating must change only those two doc comments in `vc_auto/src/api`. `manifest.json` holds no hashes and stays identical, and so does `vc_sweep/src/generated`, which carries no operation docs. Git ignores both trees, so `git diff` can't show this: copy `vc_auto/src/api` and `vc_sweep/src/generated` aside before regenerating, then compare with `diff -r` and include the output in the hand-back. `--check` must be clean afterwards.

## 5. `vc_sweep` change

- **New option:** `--api-release RELEASE`, validated with `ApiRelease::new`. A bad value exits with code 2.
- **Effect:** when given, the `UreqClient` is built with `with_api_release`, including the client used after login, which `with_auth` produces.
- **Report:** the header line names the release, e.g. `…, 3 items per list, api_release 8.0.3.0`. Without the option it says `no api_release`. When the version call fails, the line reads `vCenter version unknown, 3 items per list, api_release 8.0.3.0`, or `…, no api_release`. Build the line in a pure function in `main.rs`, so it can be tested without a server.
- **README:** document the option.

The sweep's generated code doesn't change.

## 6. Tests, offline

**In `vc_auto`, `tests/clients.rs`,** which needs `--all-features`, for both clients against the existing local test server, with recorded requests:
- Without a release, targets are unchanged. Pin one plain target and one with `?action=`.
- With `8.0.3.0`:
  - `/api/cis/tagging/category` → `/api/cis/tagging/category?api_release=8.0.3.0`
  - a stub with query options → `…&api_release=8.0.3.0`, with the stub's own parameters first and unchanged
  - `/api/vcenter/system?action=hello` → `…?action=hello&api_release=8.0.3.0`
- **Login:** `POST /api/session` with `Auth::Login` and a release still sends basic authentication, and its target ends in `?api_release=8.0.3.0`.
- **`with_auth`:** `UreqClient::with_auth` keeps the release.

**In `vc_auto`, unit tests in the library (`#[cfg(test)]` next to the code), so they also run without features, for `Request::add_api_release` and `ApiRelease::new`:**
- an existing `api_release` parameter isn't duplicated
- `xapi_release=1` doesn't count as one
- invalid releases are rejected: empty, 65 bytes, a space, `&`, `/`, non-ASCII

**In `vc_auto_build`:** the doc-paragraph test of §4. All existing tests still pass.

**In `vc_sweep`, as unit tests in `main.rs`,** because `parse_args` is private and `tests/run.rs` can't see it:
- option parsing: valid, invalid, missing value
- the header line: with and without a release, and with and without a known version

## 7. Live checks, for the owner after implementation

Not for the implementer. Record the results in `designs/vc_automation-live-results.md`.

1. **The two EnvironmentBrowser operations** through `vc_auto`, with a release and a `clusters` filter. `config_target` should decode into its JSON map.
2. **Is it really ambient?** One run of `vc_sweep --api-release 8.0.3.0`. Compare with the run without it: no operation may fail with an unknown-parameter error. Different content is possible, because a release can hide newer fields. The sweep doesn't call the EnvironmentBrowser operations, which need filters, so this shows the parameter is accepted, not that it has no effect.
3. **Calls the sweep doesn't make:**
   - `POST /api/session` and `DELETE /api/session` with the parameter
   - one POST with a body and one PATCH, such as the `tagging` sample with a release
   - one `$task` call
4. **Version filtering: done** on 8.0.3 (§1). The older release hides the newer fields.
5. **A 9.x server:** repeat 1 and 2, and the comparison of 4 with `8.0.3.0` against `9.1.2.0`. Also compare `hello`'s answer when offered `9.1.2.0` against `8.0.3.0`.

## 8. Acceptance

**`vc_auto`:**
- `cargo test --locked`, without features and with `--all-features`
- `cargo clippy --locked --all-targets --all-features` with no new warnings
- `cargo fmt --check`
- `cargo check --locked --target wasm32-unknown-unknown`

**`vc_auto_build`:** `cargo test --locked`, then regenerate, then `--check`, which must be clean for both trees.

**`vc_sweep`:**
- `cargo test --locked`
- `cargo clippy --locked --all-targets`
- `cargo fmt --check`
- `cargo run --locked -- --help`, which shows the new option

**`examples`:** `cargo build --locked -p snippets --bin tagging --bin content_library`.

**Hand back** a short report, with nothing committed:
- the changed files
- the result of each check
- the tree comparison of §4
- any decision you had to make yourself

## 9. Later, not in this work

- **`vc_core`, phase 5:** the connection calls `hello` once, offering the releases the application can parse. It shares the negotiated release with the Automation and VI JSON clients. `vc_core`'s `ClientBuilder` already has `api_release` and `compatible_api_releases` for VIM.
- **Typed VIM payloads:** `config_target` and `config_option` are VIM objects in JSON. `vim_rs` could decode the map into its own `ConfigTarget` and `VirtualMachineConfigOption`, if the release matches the one `vim_rs` was generated for.
- **Bug report:** add the undeclared, reserved `api_release` parameter, and the required `params` structure whose fields are all optional.
