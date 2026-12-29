# `vc_auto` kickoff: first two agent assignments

Companion to the [master plan](vc_automation-spec.md). **Give the agent assignment A only.** Review its report before authorizing B. A establishes the comparison point; B decides what the generator should produce. Neither assignment implements the production generator.

## A. Rehearse the rebase and verify the existing Serde client

**Agent prompt:** In `vim-rs`, reproduce the current 9.1.2.0 models-only build, replay the two Automation commits on local `main` in a disposable detached worktree, and repeat the same checks. Report every difference. Leave the caller's branch, files, index and remotes untouched. Stop before moving `topic/vc_automation` or writing any Rust.

### A1. Pin the inputs

Run from the `vim-rs` root. The reviewed topic tip is `a070f60`; local `main` is `1a6bd82`, **not** `origin/main` (`1925f6b` at review). If either local tip has changed, report the new range and confirm the intended base before replaying it. The `designs/` drafts may be untracked; keep this brief open in the original checkout. Do not stash, clean or copy local configuration.

```sh
topic=$(git rev-parse topic/vc_automation)
base=$(git rev-parse main)
fork=$(git merge-base "$base" "$topic")
git log --oneline --reverse "$fork..$topic"
git rev-list --left-right --count "$base...$topic"
git ls-tree "$topic" vc_auto_build/data/
```

Expect `8a7db34` then `a070f60`, with eight main-only and two topic-only commits. Verify the YAML and JSON blob IDs against [§4](vc_automation-spec.md#input-and-baseline). Record the toolchain, host, profile and job count. Use the repository's explicit Cargo and Rustup homes where required.

### A2. Create two isolated checkouts

The current [CLI](../vc_auto_build/src/main.rs) resolves both input and output from the working directory. [Generation deletes the existing bindings tree](../vc_auto_build/src/generator/dirs.rs#L27). **Never run it from the user's `vc_auto_build/`.** Use a fresh scratch directory outside the source tree where worktrees are allowed. Do not reuse the earlier `target/rehearsal-*` output.

```sh
scratch=$(mktemp -d)
git worktree add --detach "$scratch/before" "$topic"
git worktree add --detach "$scratch/after" "$topic"
git -C "$scratch/after" rebase --onto "$base" "$fork"
git range-diff "$fork..$topic" "$base..$(git -C "$scratch/after" rev-parse HEAD)"
git -C "$scratch/after" ls-tree HEAD vc_auto_build/data/
```

Stop on unexpected command failure. If replay conflicts, report the files and abort **only the detached rehearsal**. No speculative conflict resolutions. Confirm the same two patches and input blobs after replay. In particular, preserve the topic's `openapi30/src/schema.rs` changes and main's manifest changes.

### A3. Run the same checks before and after

Run each check separately and capture its status. The two known failing suites below must not prevent the remaining checks. Set `tree` first to `$scratch/before`, then `$scratch/after`. Use a single pinned `vc_auto/Cargo.lock` for both runs: the generator lock is tracked, the consumer lock is not. Resolve the consumer lock once in `before` and copy it into `after` **only inside the scratch worktrees**. Record the resolved lock for subsequent comparisons. If dependencies are unavailable offline, report that separately from a build failure.

```sh
(cd "$tree/vc_auto_build" && cargo test --locked --offline)
(cd "$tree/vc_auto_build" && cargo build --locked --offline)
(cd "$tree/vc_auto_build" && cargo run --locked --offline)
# First checkout only, then reuse this lock in the second checkout:
(cd "$scratch/before/vc_auto" && cargo generate-lockfile --offline)
```

Measure load + transform + emission from the CLI's stage timings; exclude compilation of the generator. Do not trust exit status alone: `main` also returns normally on errors. Require the success message, inventory and fresh output. Compare the two generated `src/bindings/` trees with `git diff --no-index --stat`; investigate differing files, including ordering differences, before attributing them to the rebase.

```sh
(cd "$tree/vc_auto" && cargo check --locked --offline --lib --target-dir "$tree/target/check")
(cd "$tree/vc_auto" && cargo build --locked --offline --lib --timings --target-dir "$tree/target/build")
(cd "$tree/vc_auto" && cargo test --locked --offline --lib --target-dir "$tree/target/tests")
```

Use fresh target directories and run builds sequentially. A single comparable run is sufficient for the rebase check; save repeated medians for the phase 2 codec comparison.

### A4. Return a report, then stop

- **Generation:** expect 2,127 structs, 547 enums, 519 interfaces and 1,360 operations in the model. Expect **no emitted proxies**. Inspect `cis/tagging/{data_.rs,category/data_.rs,category_model/enums_.rs}` under bindings. Confirm the two recursive metamodel fields use `Option<Box<…>>` despite the CLI's zero count.
- **Tests:** expect generator 103/104 passing (`generates_get_post_patch_methods`, missing `proxies_.rs`) and runtime 11/12 passing (`test_serialize_query_params`, `%20` versus `+`). Both library check and build must pass. Do not fix, disable or bless failing tests during A.
- **Handoff:** give both SHAs, range-diff summary, spec hashes, generated diff, test outcomes, generation/build times and locations of the consumer lock, timings and logs. Preserve the small baseline artifacts outside the disposable worktrees for phase 2. Remove only the worktrees created for this rehearsal once the artifacts are retained; report any unexpected tracked changes rather than forcing cleanup.
- **Decision:** recommend proceeding only if there is no unexplained difference or new failure. The maintainer can then authorize the actual rebase onto the verified base. Recheck the tips before doing it; never push as part of this assignment.

## B. First coding assignment: one Category vertical slice

**Prerequisite:** A reviewed, actual rebase completed and prototype scope approved. **Agent prompt:** Build one disposable, offline Rust consumer under `vc_auto_build/experiments/category/`. Handwrite the public types and five Category methods, generate only their JSON implementations with `midiserde::codegen`, then prove the call site and wire contract using a recording transport. Stop for API review. Do not change any production crate or implement a general OpenAPI emitter.

### B1. Deliverables and boundaries

- `Cargo.toml` and lock: standalone, unpublished package, edition 2021 or later, resolver 2. Use Midiserde 0.1.4 with defaults off for runtime and `features = ["codegen"]` only as a build dependency. If unavailable from the registry, use the same immutable Midiserde revision for both (`ffa7823` on the reviewed checkout); no machine-specific paths in committed files.
- `src/lib.rs` and `build.rs`: declare the types below; emit their `Object` and `StringEnum` implementations to `OUT_DIR` and include them alongside the declarations. This build script is a prototype harness only. The eventual SDK will ship offline-generated Rust. Do not invoke the existing directory generator.
- `src/category.rs`: handwritten `Category<C>` using an injected, cloneable async transport. Exchange a method, encoded path, optional content type and body bytes for a status, headers and body bytes. No `serde_json::Value` transport or `DeserializeOwned` bounds. Use a small local contract, since the existing [runtime helpers](../vc_auto/src/core/client.rs) still require Serde.
- `tests/category.rs`: recorder with queued responses, captured requests and assertions from the caller's perspective. No sockets, credentials, `.env`, vCenter, simulator, `vc_core`, `vim_rs` or `transcode`.

### B2. Model contract

Use [the actual schemas](../vc_auto_build/data/vcenter.yaml#L92877). Manually link all three cardinality fields to the same open `Cardinality` (`Single`, `Multiple`, `Other_(String)`), with `SINGLE` and `MULTIPLE` on the wire. Do not build the general description resolver yet.

- `CategoryModel`: required `id`, `name`, `description`, `cardinality`, `associable_types` and `used_by`. Both collections are `Vec<String>`.
- `CreateSpec`: required `name`, `description`, `cardinality` and `associable_types`; optional `category_id`.
- `UpdateSpec`: optional `name`, `description`, `cardinality` and `associable_types`. Support `..Default::default()` here, not as a way to bypass required fields.
- Capture flattened extras on each object in `additional_properties_: BTreeMap<String, midiserde::json::Value>`. Pass only the inner type to `Field::optional` and use `.null_as_none().omit_none()`. Test unknown literals and nested extras, missing required fields, duplicate known keys and absent versus empty collections.

### B3. Five observable operations

Use the [Category paths](../vc_auto_build/data/vcenter.yaml#L8810). The recorder observes `/api/cis/tagging/category` exactly once, with IDs encoded as a single additional path segment. Borrow request models and IDs. Return `Result<…, ApiError>` for all five methods.

1. `list()` — GET, no body, 200 JSON array → `Vec<String>`; include an empty result.
2. `get(id: &str)` — GET by ID, 200 → `CategoryModel`; test reserved characters in the ID and verify the returned fields.
3. `create(spec: &CreateSpec)` — POST the JSON object directly, including `associable_types: []` when empty; no legacy `create_spec` wrapper. Decode the 201 JSON string ID.
4. `update(id: &str, spec: &UpdateSpec)` — PATCH description only. Assert the exact body `{"description":"changed"}` and empty 204 → `()`.
5. `delete(id: &str)` — DELETE, no request body or JSON content type; empty 204 → `()`.

Distinguish transport errors, malformed success bodies and remote errors. For a 404 fixture retain status and raw body and assert the vAPI `error_type` from a minimal typed projection. Full vAPI error generation and subtype conversion belong to phase 2. No `ErrorBase` union, Tag proxy or extra action methods in B.

### B4. Review gate

From the experiment directory run `cargo test --locked`, `cargo tree -e normal,features` and `cargo tree -e normal,build`. Confirm the normal consumer has neither the Midiserde generator nor its derive feature. Show one downstream example using all five calls, one generated codec excerpt, recorded request/response assertions and any awkward API choices. Recommend which parts should become generator rules. **Do not start phase 2.**
