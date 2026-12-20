# vCenter Automation and the shared vCenter connection

**Master plan · revised 20 December 2026 · Draft for direction review.** Target: vSphere Automation API **9.1.2.0**, OpenAPI 3.0.3. The input is committed in `a070f60`. The architecture, milestones and acceptance criteria below are proposals, not implemented features.

Build **`vc_auto` as a standalone, generated Rust client** first. Prove the developer experience on tag categories, then exercise a broad range of Automation APIs before redesigning `vc_core`. The eventual core has two responsibilities: **HTTP connectivity and identity management**. An Automation-only application should never have to compile `vim_rs`.

## 1. Decisions for the first review

1. **Start with `Cis.Tagging.Category`.** Sketch the Rust API with a small Midiserde prototype before committing to a generator design. Then generate models, generate operation stubs and compare their use with the prototype. Add Tag and the paginated tagging APIs next.
2. **Target the documented `/api` contract.** Take verbs, paths and selectors from OpenAPI `paths`. Use `operationId` for identity and naming, never to reconstruct legacy `/rest` routes. Mock selected calls and use opt-in vCenter scripts to verify real behavior. No Automation dependency on `vcsim`.
3. **Generate ordinary Rust offline.** Use the Midiserde 0.1.4 facade now available in source. Ship declarations, JSON implementations and proxies together. Prefer checking in deterministic bindings, subject to measuring repository and package size before the first full import.
4. **Keep `vc_core` off the initial critical path.** Exercise `vc_auto` through an injected HTTP client. Refine the shared boundary once real requests, errors and tests tell us what the transport must do. Configure an ordinary user identity once; the server determines whether the APIs need one session or two.
5. **Release Automation independently.** Migrating VIM JSON gates the combined-client promise, not the standalone Automation client. Evaluate SOAP reuse separately and last.
6. **Keep open string enums; drop generated discriminated unions.** Generate ordinary base and child structs with visible discriminators. Application code chooses whether to re-deserialize a base as a concrete type. Neither Serde-style tagged enum support nor a future `midiserde::transcode` is a prerequisite.

**Review sequence:** agree on these boundaries and the phase order first. Then write the detailed designs listed in §5, review them against each other and the committed input, and resolve the findings **before implementation**. The milestones below describe future engineering work.

## 2. Architecture and dependencies

### From specification to published crate

- **`openapi30` and `vc_auto_build` (host).** Read the [derived JSON](../vc_auto_build/data/vcenter.json) with Serde. Resolve modules, names, storage, wire rules and operation metadata once. Use that same model to emit Rust declarations, JSON implementations, proxies, documentation and a coverage manifest. The generator owns filesystem changes; Midiserde knows nothing about OpenAPI or VMware.
- **`midiserde` (host and target, different features).** `vc_auto_build` is an offline executable, so `midiserde` is a normal dependency with `default-features = false, features = ["codegen"]`. Use `midiserde::codegen::{Object, Field, StringEnum}`. `vc_auto` uses `midiserde` with defaults off and only the runtime adapters it needs (`base64` for the full model). Generated code uses `midiserde::protocol`. One profile, no direct `miniserde` dependency in `vc_auto`, no Midiserde derives or code generator required by consumers.
- **`vc_auto` (target).** Generated public models and async proxies live under `src/bindings/`. Handwritten `vc_auto::core` owns the Automation request/response contract. Proxies remain generic over a cloneable [HTTP client](../vc_auto/src/core/client.rs). Use a recorder and a thin live-test adapter first. In phase 5 the standard `vc_auto::Client` adapts this same contract to `vc_core`.
- **`vc_core` (target, phase 5).** HTTP connectivity covers the origin, TLS, pooling, proxies, deadlines and exchange of encoded bodies, status and headers, including non-2xx responses. Identity management covers authentication and the sessions owned for that identity. Start with username/password; leave room for OAuth and possibly SAML. Neither responsibility requires generated models, `Cis.Session` proxies or a model codec in the HTTP layer.
- **`vim_rs` (target, later).** Its JSON transport uses the same core. VI service routing, fault decoding, typed `ServiceContent`, property access, transport selection and the optional SOAP implementation remain in `vim_rs`.

Use the **0.1.4** Midiserde family as the initial generator/runtime baseline. A local Cargo patch can bridge development until registry availability; CI must use a reproducible source and published clients must build from registry dependencies. Build the host tool and standalone consumer separately to check feature isolation. Both API crates must resolve the **same** `vc_core` package and source because its handle crosses their public APIs.

### Requirements for Midiserde

We can add requirements to Midiserde where `vc_auto` needs them.

- **In review:** a registry release of 0.1.4. Until then both crates pin a Git revision.
- **Already in source, after the pinned revision:** `transcode`. Evaluate it for base-to-child conversion once the pin moves.
- **New: optional per-type header.** Generated code repeats the codegen version above each of 2,674 types, so a Midiserde upgrade would touch all of them. Let the caller leave it out and write it once per tree.
- **New: say where decoding failed.** `protocol::Error` carries no detail, so a client can only report that a body isn't a valid `CategoryModel`. Provide the JSON path and the reason, for example `items[3].cardinality: expected string`. A slower second pass after a failure is fine.
- **Not needed:** form or query encoding and borrowed request types. The [phase 3 prototype](vc_automation-operations.md) does both with the public `protocol::ser` traits.

### How applications would connect after phases 5–6

- **Automation only:** a `vc_auto` builder delegates to `vc_core`, then attaches the Automation client. No VI schema dependency or mandatory VI discovery just to use `/api`.
- **Core first:** create one configured core and pass clones to the proposed async `vc_auto::Client::from_core` and `vim_rs::core::client::Client::from_core`. Either order must work. Attachment can fail; it must not silently open another connection or invalidate the other API.
- **VIM first:** the proposed synchronous `vim.core()` returns `Option<Arc<vc_core::CoreClient>>`. Expose it through both `Client` and `VimClientHandle`, with a default `None` on `VimClient` for existing implementations. `Some` exposes the selected JSON transport, not a guarantee that Automation is available. SOAP returns `None`, including when selected by `Auto`.

### What is safe to share

**One identity does not imply one session.** An ordinary vCenter user can authenticate to both APIs with the same credentials. VIM-only extension identities are an exception. Keep the Automation schema version, negotiated VI wire release and actual server capabilities separate. Never infer session sharing from the generated schema, a successful JSON probe or a user-selected wire release.

- **vCenter 8.0 U3 and newer:** when [unified sessions](https://techdocs.broadcom.com/us/en/vmware-cis/vsphere/vsphere-sdks-tools/8-0/an-introduction-getting-started-with-vsphere-apis-and-sdks-8-0/getting-started-with-vsphere-apis-and-sdks/authentication-with-vsphere-apis/unified-management-and-automation-session.html) are established as supported, reuse one managed login. Attaching VIM after Automation may still require the first VI bootstrap.
- **vCenter 8.0 U1/U2:** [VI JSON is available](https://developer.broadcom.com/xapis/virtual-infrastructure-json-api/latest/), but using both APIs requires two logins for the same identity and independent sessions on the same pool.
- **Unknown capabilities:** default to separate sessions or report that setup is required. Do not probe support by retrying a mutation. A failed second login must leave the first client usable.
- **Direct ESXi and SOAP:** stay on the existing `vim_rs` path through phase 6. Whether any HTTP or XML support belongs in `vc_core` is a phase 7 question.

**Bootstrap once per core.** Keep original VI service-content JSON bytes and only the projection needed for startup in `vc_core`. Use one per-core [`once_type_map`](https://docs.rs/once_type_map/0.1.1/once_type_map/) for separately owned raw and typed state. `vim_rs` initializes the typed view before returning its facade and preserves synchronous `service_content() -> &ServiceContent`. Two decodes are acceptable; a second network fetch is not. Concurrent attachment shares successful initialization. Failure or cancellation must not publish partial state.

**Proposed lifetime contract for later review.** Dropping a facade detaches it; explicit `close().await` on a managed facade closes the shared core once for all users. Neither facade's destructor may terminate a sibling's session or block the executor. Account for the [documented VIM 0.6.x behavior](../vim_rs/src/core/client.rs#L229) before migrating. Caller-supplied transports keep their own lifecycle.

## 3. Implementation phases and gates

**Start here:** [first two agent assignments](vc_automation-kickoff.md). Rehearse the rebase and report the baseline first. The Category coding assignment starts only after review and the actual rebase.

Phases 0–4 establish the Automation client. Phases 5–6 make connectivity and identity reusable. Phase 7 is an assessment, not a dependency of either release. Keep tests alongside each change; phase 4 adds cross-API and live verification.

### Phase 0 — Rebase and establish the baseline

Rebase `topic/vc_automation` onto the agreed `main` tip. Verify both spec blobs against §4, rerun the generator suite and record the baseline failures separately from any rebase regressions. Preserve an isolated, reproducible Serde models-only comparison fixture, including dependency locks and build settings, before replacing the emitter.

### Phase 1 — Prototype Category in a small consumer

Use [CategoryModel](../vc_auto_build/data/vcenter.yaml#L92877), [CreateSpec and UpdateSpec](../vc_auto_build/data/vcenter.yaml#L92980) to try `midiserde::codegen` directly. Sketch a few async stubs against a recording client. Inspect what callers write to list categories, fetch one, create one and change only its description. Keep this experiment outside the production bindings.

**Exit:** the consumer compiles, the JSON matches the spec and the public names, signatures, borrowing and error handling have been reviewed. Keep the expected calls and wire fixtures as tests, not a second hand-maintained SDK.

### Phase 2 — Generate the full Midiserde model

Replace the [no-op entry point](../vc_auto_build/src/generator/mod.rs) and hard-coded paths with one fallible generator for tests and the CLI. Support `--spec`, `--out`, `--check` and isolated `--interface` slices with transitive dependencies. Validate before replacing only `src/bindings/`. Feed one resolved field description to declaration and codec emission. Start with Category, Tag and vAPI errors, then cover the full inventory and model cases in §4.

Stop [skipping discriminator properties](../vc_auto_build/src/auto_model/loader/data_structures.rs#L140), including during parent expansion. Resolve documented enum links as described in §4. Remove [synthetic `*Base` emission](../vc_auto_build/src/generator/structs.rs#L100) and replace [proxy references to `ErrorBase`](../vc_auto_build/src/generator/proxies.rs#L299) with resolved ordinary error types. Keep mapping metadata for validation, not dynamic construction.

**Exit:** all 2,674 schemas, including 547 open string enums, are accounted for and compile in a standalone consumer with Midiserde defaults off. No synthetic tagged unions or dangling references to them. Two fresh runs agree. `--check` is read-only; failed or partial runs cannot replace the full SDK. Report unsupported shapes with source locations and distinguish boxing decisions from errors. Measure the models-only build before adding proxies.

**Review outcome:** [changes required before submission](vc_automation-phase2-review.md). It drops `--interface` slices and the backup and rollback of generated files, and boxes one field per cycle.

### Phase 3 — Generate operation stubs

**Design:** [operation API draft](vc_automation-operations.md), with a compiling prototype. API structs are generic over the client, with an async `Client` as the default, so one set of bindings serves async, blocking and sans-IO use. This replaces the HTTP client trait described in §2.

Restore proxy generation and exports, including the existing synthetic Tag regression. Replace the phase 1 stubs with generated methods. Prove Category CRUD first, then Tag, actions and pagination. Expand to all interfaces, including task variants, deprecated methods and exceptional contracts. Keep the HTTP boundary independent of the production core.

**Exit:** all 1,360 operations compile. Compare original IDs and wire metadata independently against the coverage manifest. Exercise §4 through generated calls, not handwritten substitutes.

### Phase 4 — Verify against mocks and live vCenter

Use a small set of HTTP fixtures for exact URLs, body bytes, error injection and version-specific responses. Add opt-in scripts using the generated client against a test vCenter. A thin test adapter can open and close an Automation session via [`/api/session`](../vc_auto_build/data/vcenter.yaml#L8492) without VI startup or a new public authentication API. Start with tagging, then sample other services, task results and typed errors. Record server versions and separate fixture evidence from live results.

**Exit:** an Automation-only consumer works across representative APIs, with reproducible offline regressions and documented live results. Review ergonomics, compile time, size and allocations. Consider a small `/api` simulator only if repeated workflows justify maintaining state across requests.

### Phase 5 — Separate `vc_auto` from `vc_core` responsibilities

Use phase 4 evidence to settle the connectivity and identity boundary. Align [core](../vc_core/Cargo.toml) and [VIM](../vim_rs/Cargo.toml) HTTP types and TLS features. Separate connection construction from VI discovery. Connect the standard Automation builder and adapter to `vc_core` and rerun the same fixtures without changing generated stubs.

**Standalone release gate:** prove Automation needs no VI negotiation, generated VI bindings or XML. Verify non-2xx responses, bounded bodies, injected clients and shutdown. Resolve the [bindings exclusion](../vc_auto/.gitignore), test a clean packaged consumer and publish compatible runtime dependencies first. Neither phase 6 nor 7 blocks this release.

### Phase 6 — Move VIM JSON onto `vc_core`

Replace duplicate [VIM JSON startup](../vim_rs/src/core/client.rs) with core construction and typed attachment. Preserve release overrides, reuse successful `Auto` probes and consolidate [bootstrap caches](../vc_core/src/lib.rs). Keep `VimClient`, generated managed objects, fault decoding and property semantics in `vim_rs`.

**Combined release gate:** test both attachment orders, one identity with one or two sessions, concurrent initialization, cancellation, close races and dropping either facade. Count logins, Hello requests, content fetches and logouts. Check compatibility with existing mocks, injected clients, `xml` and `vcsim_compat`.

### Phase 7 — Assess SOAP reuse

Compare retaining the [existing SOAP client](../vim_rs/src/xml/client.rs) with sharing HTTP connectivity or narrowly scoped XML helpers. Evaluate cookies, bootstrap, fault handling and direct ESXi operation without JSON negotiation. Document whether reuse earns its complexity before proposing any migration. Keep XML optional.

## 4. Evidence and acceptance cases carried forward

This section preserves the constraints behind the milestones. It does not freeze method signatures, internal storage layouts or implementation algorithms.

### Input and baseline

Broadcom's [YAML](../vc_auto_build/data/vcenter.yaml) is authoritative. The compact JSON is a mechanical conversion for `openapi30`. From the repository root, verify with Mike Farah's `yq` v4.55.1:

```sh
set -o pipefail
yq -o=json -I=0 '.' vc_auto_build/data/vcenter.yaml | cmp - vc_auto_build/data/vcenter.json
```

At `a070f60` the YAML blob is `875bbde8ee92a9c58a1448cb7d4e90e08d659693` and the JSON blob is `508675e512823183bfcf7926dc2095fe3442967a`. Recompute the inventory on each vendor update. Compare **sets**, not just totals.

- **2,674 schemas:** 2,127 objects and 547 string enums. Only 58 of 1,276 single-reference `allOf` occurrences describe inheritance. [Roles.ListItem.info](../vc_auto_build/data/vcenter.yaml#L129479) is a nested reference, not an instruction to inline `Info`. No `oneOf` or `anyOf` in this snapshot.
- **1,015 path keys, 519 tags, 1,360 unique operations:** 633 GET, 427 POST, 114 DELETE, 94 PUT, 92 PATCH. Query selectors occur in 387 path keys covering 411 operations. Path strings alone do not identify methods.
- **Requests:** 495 JSON bodies and one form body; 437 required, 59 optional, 864 absent. There are 1,323 path, 245 query and 10 header occurrences. Query parameters include 149 exploded arrays and 63 exploded object references. All ten explicit headers are `Client-Token`.
- **Responses:** one documented success per operation. JSON: 748 × 200, 61 × 201, 151 × 202. No content schema: 6 × 201 and 392 × 204. Two additional 204s declare a string. Of 5,174 documented JSON errors, 5,170 are vAPI, one OAuth and three LogCollection-specific. Thirty-three operations declare no error.

The isolated Serde run at `a070f60` loaded all schemas and interfaces. Two intentional boxing decisions appeared as loader diagnostics; the CLI counter missed boxes inside `Option`. The generator suite recorded **103 passed, one failed**: `generates_get_post_patch_methods` could not read `cis/tagging/proxies_.rs`. [Proxy generation and exports](../vc_auto_build/src/generator/dirs.rs) were disabled. The generated library compiled; its unit tests recorded **11 passed, one failed** (`%20` versus `+` in query encoding).

**Models-only performance baseline:** one local run took approximately **1.16 s** for the already-built generator (load, transform and write), **22.94 s** for a clean `cargo check --lib` and **28.58 s** for a clean `cargo build --lib --timings` in the dev profile including dependencies. Cargo attributed 22.6 s to `vc_auto`, of which 21.2 s was frontend work. This includes more than macro expansion.

Test the hypothesis of a **sub-15 s clean dev build** with **3–5 s generation**. These are estimates, not release gates. Repeat both generators and fresh-target builds on the same machine with the same compiler, profile, job count and spec; report medians and generated source size. Time generator compilation separately. Compare equivalent models-only workloads before measuring the full SDK with proxies. Record model changes such as enum recovery separately from codec changes.

### Tagging as the first acceptance test

- **[Category](../vc_auto_build/data/vcenter.yaml#L8810):** list returns IDs, not models. Get encodes the ID as one segment and returns `CategoryModel`. Send `CreateSpec` as the JSON root, including required `associable_types` even when empty. Decode the 201 string ID. PATCH only `description`; omitted members must stay absent. Accept empty 204 for update/delete. Preserve status and typed vAPI errors on 403/404.
- **[Tag](../vc_auto_build/data/vcenter.yaml#L9180):** create two tags under the new category and check their `category_id`. [List tags for category](../vc_auto_build/data/vcenter.yaml#L9411) uses POST with the fixed selector `action=list-tags-for-category` and an inline `{"category_id":"…"}` body. Check IDs without assuming order.
- **[Paginated categories and tags](../vc_auto_build/data/vcenter.yaml#L69187):** on supported servers test repeated names, exploded iteration fields and opaque markers containing reserved characters. For categories, continue with the marker without resending the filter. Do not require these newer endpoints for basic CIS tagging.

**Live safety:** default to read-only. Require explicit opt-in on a test vCenter for writes. Use a unique run marker and record only IDs returned by successful creates. Never adopt an existing object by name, associate tags with inventory or change permissions. Verify ownership before cleanup, delete test tags first and remove the category only when confirmed empty. On ambiguous results, report leftovers for manual review.

**Why not legacy REST?** The [simulator routes](https://github.com/vmware/govmomi/blob/59e853e93923644a83285cac809a8f4c71a1a9de/vapi/internal/internal.go#L14-L20) mix legacy CIS endpoints and newer list APIs. The [legacy handlers](https://github.com/vmware/govmomi/blob/59e853e93923644a83285cac809a8f4c71a1a9de/vapi/simulator/simulator.go#L734-L810) also use different body wrappers. Even a correct path guess would not validate our wire format. Keep existing VIM simulator tests independent.

### Recovering open string enums

Run a resolver after loading schemas and operations, before cycle analysis and rendering. Match a single standalone line in the **decoded** description with `(?m)^[ \t]*For more information see: \*([A-Za-z0-9_.]+)\*\.[ \t]*$`. Do not parse YAML escapes or infer a type from arbitrary prose. Require a matching string enum in the model and compatible string storage; explicit schema references take precedence. Preserve optionality and collection shapes. Resolve array elements, never the container itself. Review map values individually; never infer map keys. Report ambiguous, unresolved or conflicting hints with the source path rather than silently changing types.

The 9.1.2.0 input has **876 links to 532 distinct string enums**: 799 scalar properties, 34 array properties, three maps, 25 parameters, five inline properties and ten responses. All 876 documented literal sets match the linked schemas, including bullets without explanatory text. Check this independently on spec updates. Use the linked schema, not the bullets, to define variants. Test that CategoryModel, CreateSpec and UpdateSpec use the same `Cardinality`, with `Other_(String)` preserving future literals.

### Model fidelity and re-deserialization

Required fields must be present. Treat nullability independently. Ordinary optional fields accept absent/null and omit `None` on write; distinguish all three states where the API does. Preserve `false`, zero, empty strings and empty collections. Capture unknown object members in a flattened `BTreeMap<String, midiserde::json::Value>`; declared maps stay typed. Reject duplicate known keys and prevent extras from overriding declared keys, including omitted fields and tags. Preserve future enum literals. Apply base64 only to byte-formatted nodes. Recheck by-value cycles after boxing.

Resolve inherited fields at generation time, emitting each discriminator exactly once and one extras bag per object. Use `Unknown::StringVariant("Other_".into())` for open string enums and `UnknownFields::Capture("additional_properties_".into())` for object extras. These are separate mechanisms; neither requires an `ErrorBase` union.

Decode the base first. The application matches the discriminator and selects a concrete target. Inside the matching OAuth branch, for example:

```rust
let details: InvalidClient = midiserde::from_value(&midiserde::to_value(&error))?;
```

The child claims `challenge` from the flattened extras and retains other unknown members. This yields an owned child without consuming the base or parsing JSON text again. Structural success alone does not prove subtype identity. Do not generate per-child `try_as_*` methods, automatic dispatch, a global registry or ancestry casts. Use the same value round trip for outbound child-to-base conversion after checking the canonical tag.

This reconstructs model values, not original bytes. Bound nesting and payload sizes. A separately proposed `midiserde::transcode::<InvalidClient>(&error)` could later remove the intermediate tree. Evaluate it against the same fixtures, including key order and duplicates, before recommending it. Keep the initial client on the existing value helpers.

- [OAuth](../vc_auto_build/data/vcenter.yaml#L121289): seven children. Keep `error` as the required open `Oauth2.Errors.Error.Type` enum. Only `InvalidClient` adds `challenge`. Test tag first/last, caller rejection of a wrong tag with matching structure, missing challenge, unknown tags and nested future fields.
- [vAPI](../vc_auto_build/data/vcenter.yaml#L123159): 24 children plus a mapping to the base. Require `messages`; use an optional open `Vapi.Std.Errors.Error.Type` for missing/null `error_type` on legacy responses. Check both error enums against their full mapping keys. Never infer a subtype from status alone.
- Compute policies [CreateSpec](../vc_auto_build/data/vcenter.yaml#L130786) and [Info](../vc_auto_build/data/vcenter.yaml#L130844): 12 children each. Match the full capability, including V2. For outbound child-to-base conversion verify exactly one canonical tag and the child fields in the actual request.
- [Tokenservice.Error](../vc_auto_build/data/vcenter.yaml#L170564): three children without a discriminator. Reuse inherited fields; do not guess a child by structure.

### Full operation coverage

Preserve method, original operation ID, tag, template, fixed selectors, parameter location/style, media type, body presence and status-to-schema mappings. Test encoded path segments, repeated query keys, flags versus empty pairs, `action`, `vmw-task`, `image=default`, bare parameter selectors and the sole [form operation](../vc_auto_build/data/vcenter.yaml#L43964). Serialize once. Distinguish absent body, `{}` and JSON `null`.

Every 202 returns a string, not an implicit task wait. Distinguish [nullable JSON success](../vc_auto_build/data/vcenter.yaml#L48511) from empty bytes. Review the contradictory 204 schemas for [SupervisorServices precheck](../vc_auto_build/data/vcenter.yaml#L60028) and [Identity Providers create](../vc_auto_build/data/vcenter.yaml#L61903); accept empty 204 without promising an ID. Use status-specific decoders for [LogCollection](../vc_auto_build/data/vcenter.yaml#L5047). Preserve status, headers and bounded raw data when an error is undocumented or malformed. Redact sensitive diagnostics.

Run routine CI offline. Compare exact URLs and wire bytes where significant, plus semantic JSON and decoded fields. Measure generator time, generated size, clean/incremental builds, peak memory, stripped size, allocations and latency on equivalent workloads. Compare base-only decoding, deliberate narrowing and a text round trip. Do not assume a speedup from removing derives.

## 5. Next design work — after direction review

1. **Category walkthrough:** specify the desired caller experience and expected wire exchanges for the prototype.
2. **Generator and model contract:** specify naming, field policies, overrides, narrowing, safe generation and coverage checks.
3. **Operations and verification:** specify request encoding, response/error mapping, the injected HTTP boundary, offline fixtures and opt-in live scripts. Review these designs together before implementing phases 1–4.

**Open for phases 5–6 only:** how should a long-running application establish a second session later or reauthenticate after expiry? Review credential lifetime, alternatives to password caching and caller-visible recovery behavior then. The experiment assumes neither cached passwords nor automatic renewal. This decision does not block `vc_auto` coverage.

This revision supersedes the implementation direction in [REQUIREMENTS](../vc_auto_build/REQUIREMENTS.md), [IMPLEMENTATION_PLAN](../vc_auto_build/IMPLEMENTATION_PLAN.md) and [PROXY_GENERATION_PLAN](../vc_auto_build/PROXY_GENERATION_PLAN.md). Keep their useful examples, not their assumptions about Serde-generated models or automatic `*Base` unions. Changes to `vim_build`, generated VI types, SOAP coverage, NSX and general-purpose Midiserde development are outside this plan.
