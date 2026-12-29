# Phase 2 review — what to change before submitting

**For the implementer · 20 December 2026.** This covers the pending models-only change in `vc_auto_build` and `vc_auto`. The generated models are correct for the current spec, so most of this is bug fixes in the generator and removing machinery. Where this note conflicts with the [phase 2 brief](vc_automation-phase2.md), this note wins.

Paths are relative to `vc_auto_build/src/` unless stated. Line numbers refer to the reviewed working tree.

## Context that changes the trade-offs

- Bindings will be committed as ordinary `vc_auto` source and published. Git is the backup for generated files.
- Generation runs on a controlled machine, about once per vSphere release and when `vc_auto` evolves. It doesn't need to defend against hostile directories.
- Stable public types and reviewable diffs matter more than generation speed.

## A. Bugs

**A1. Vendor docs become failing doctests.** `docs()` in `generator/emit.rs:313` copies indented and fenced text as is, so rustdoc compiles it as Rust. `cargo test --doc` in `vc_auto` fails 4 of 4, for example `ComplianceStatus::Compatible` and `UndeploySpec::force_delete`. The known `--lib` failure hides this, because Cargo stops there.
- Emit docs so that no vendor text is an indented or untagged fenced code block. Keep nested lists readable.
- Done when `cargo test --doc` in `vc_auto` passes without `doctest = false`.

**A2. Doc escaping corrupts URLs.** `generator/emit.rs:319` turns `file:///path` into `file:// /path` (5 generated lines). Neither `*/` nor `///` needs escaping inside a `///` comment. Remove both replacements. The same replacement is in `generator/proxies.rs`.

**A3. Boxing is wrong when cycles share a field.** `apply_circular_reference_fixes` finds all cycles, then applies fixes from that stale list. Two cycles sharing a field produce `Option<Box<Box<B>>>`. Fixed by B2.

**A4. Unsupported shapes silently get a wrong type.** Neither occurs in 9.1.2.0, but a later spec could add them.
- An array of `format: byte` becomes `Vec<Vec<u8>>` and is written as numbers. Use `Base64Bytes` for array elements as for map values, or fail with the schema and field name.
- An inline nullable item (`items: {type: string, nullable: true}`) loses its nullability. Wrap it in `Option`, or fail the same way.

## B. Simplify the model passes

**B1. Recover enums before expanding inheritance.** Children then inherit the resolved type. New order: recover enums, relax `Vapi.Std.Errors.Error.error_type` on the base, expand inheritance, relax `Vcenter.Compute.Policies.CreateSpec.capability`, then box cycles.
- Delete `propagate_inherited_recoveries`, `inherits_from` and the per-child `error_type` loop. The 25 "Relaxed" lines in the log become one.
- This was prototyped: output is **byte-identical** to the current tree.

**B2. Replace the boxing code in `circular_references.rs`.** Run one depth-first search over structs in **sorted name order**, following by-value fields. Box a field when it points to a struct still on the search stack. Remove scoring, grouping, deduplication, normalization and the 10-pass loop. Keep the final check that no by-value cycle remains.
- The expected result for 9.1.2.0 is one box, on `Vapi.Metadata.Metamodel.Type.generic_instantiation`. This compiles.
- Boxing `GenericInstantiation.element_type` instead does **not** compile, because `map_key_type` and `map_value_type` also lead to `Type`.
- Update the test that expects `element_type` to be boxed. Add a test for two cycles sharing a field.

**B3. Trim `inheritance.rs`.** `detect_parent_cycles` and `visit` both detect cycles; keep one. `merge_parent_fields` can assign the merged `IndexMap` directly, because it already keeps parent-first order. Remove the empty `if` and the dummy `HashMap` (line 143).

## C. Simplify the generator

**C1. Optimize dependencies in dev builds.** Add to `vc_auto_build/Cargo.toml`:

```toml
[profile.dev.package."*"]
opt-level = 2
```

Emit drops from 5.1 s to 1.0 s and the test suite from 64 s to 18 s. Don't optimize generation speed beyond this.

**C2. Reduce `publish.rs` to what we need.** Generate everything in memory. Refuse to replace a nonempty `bindings` directory without our marker. Then replace the directory. Remove the backup, rollback, symlink walks, staged re-verification and the injected install failure.

**C3. Remove `--interface` and `slice.rs`.** A full run takes about a second and checking every model about 11 s. This also removes the second parse of the spec, the manifest scope and the slice half of `scripts/phase2_smoke.sh`.

**C4. Keep `--check`.** It becomes the CI test that committed bindings match the generator and spec.

**C5. Drop the symbol table from `manifest.json`.** Only tests read it, and they can use `EmittedTree`. Use one symbol type instead of `SymbolRecord` plus `ManifestSymbol`.

**C6. Validate the destination before loading.** `engine.rs:72` rejects a bad `--out` only after all the work is done.

**C7. Resolve each field's name and type once** and use that for both the declaration and the codec. `midi_field` recomputes the type, and its `if`/`else` at `emit.rs:263` has identical branches.

**C8. Delete unused code.** `TypePlan`, `plan_type`, `apply_use_site_nullability` with its helpers, `Field.nullable`, and `discriminator_field` in `data_structures.rs`. Move `possible_value_literals` into the tests.

**C9. Keep `cargo fmt` away from generated code.** Put `#[rustfmt::skip]` on `pub mod bindings;` in `vc_auto/src/lib.rs`. Indent field docs to match their field.

**C10.** `vc_auto/Cargo.toml` lists `serde_json` under both dependencies and dev-dependencies. Remove the second one.

## D. Tests

**D1. Stop generating the full SDK in filesystem tests.** The suite does it about 27 times. Use a spec of two or three schemas for drift, marker and `--check` tests. Keep the committed spec for inventory, enum recovery and one determinism check.

**D2. Assert one specific error.** Checks such as `contains("collision") || contains("foo")` can pass on the wrong failure.

**D3. Remove tests of deleted behavior** (symlinks, rollback, slices). Keep every wire-behavior test in `vc_auto/tests/models.rs`.

## E. Shape of the submission

- Put rustfmt-only changes in their own commit. Much of the diff in `circular_references.rs` and `proxies.rs` is formatting.
- Leave `vc_auto_build/experiments/` out of the commit, and don't delete it.
- Update `GENERATION.md` to match.

Not part of this change: the `vc_auto/.gitignore` rule, moving to a midiserde registry release, release metadata, and operation stubs.

## Acceptance

1. Generated output differs from the reviewed tree only in docs, the one removed box, and the manifest. Explain anything else.
2. `cargo test --locked` passes in `vc_auto_build`.
3. `cargo test --locked --no-fail-fast` in `vc_auto` fails only `test_serialize_query_params`, which predates this change and goes away in phase 3.
4. `--check` is clean after generation and reports a hand-edited file.
5. Report the source line count before and after. It should drop substantially.
