# Code Generation

Phase 3 generates vCenter Automation 9.1.2.0 JSON models and operation stubs into `vc_auto/src/api/` using Midiserde.

## Dependencies

`vc_auto_build` keeps Serde, `serde_json`, `IndexMap` and `openapi30` for ingestion and uses Midiserde with `features = ["codegen"]`. `vc_auto` uses the same Midiserde version with `features = ["base64"]`. The async client uses `reqwest` by default; the feature `ureq` adds `vc_auto::blocking`. Connection, session and HTTP live in `vc_core`.

Both crates use Midiserde 0.2 from crates.io. Keep the two versions the same, and generate again after changing them.

Honor `CARGO`, `RUSTUP_HOME` and `CARGO_HOME` when they are already set. Otherwise use `cargo` from `PATH`.

## Generate and check

From `vc_auto_build/`:

```sh
cargo run --locked -- --spec data/vcenter.json --out ../vc_auto
cargo run --locked -- --spec data/vcenter.json --out ../vc_auto --check
```

`data/vcenter.yaml` is the published spec. `data/vcenter.json` is the same spec with the capitalization of field names corrected, such as `guest_OS`. [`vc_spec_patch`](../vc_spec_patch/README.md) makes the corrections.

`--out` is a crate root. The generator writes only `src/api/`, including `manifest.json`. `--check` compares every relative path and byte, reports missing, extra and changed files, and does not create missing output. A nonempty `src/api/` without that marker is refused.

On a clean checkout, `vc_auto/src/api/` is absent because it is gitignored. `vc_auto/Cargo.lock` is also gitignored. Run the generate command above before building `vc_auto`. If `vc_auto/Cargo.lock` is missing, generate it with `cargo generate-lockfile` in `vc_auto/` before using `--locked`. After changing `vc_auto` dependencies, update the lockfile once without `--locked`.

## Smoke checks

```sh
# from vc_auto_build/
cargo test --locked
scripts/smoke.sh
```

The script regenerates full bindings, runs `--check`, and runs all `vc_auto` tests, including the optional clients. It creates a consumer lockfile when the ignored file is absent.

## Output

- 2,127 object structs and 547 open string enums
- 519 API structs, 1,360 operations and 136 options structs
- Public layout remains `vc_auto::api::…`
- Shared `Base64Bytes` lives in generated `src/api/support_.rs`
- Runtime lives in `vc_auto::core` and `vc_auto::blocking`, on top of `vc_core::Connection`
