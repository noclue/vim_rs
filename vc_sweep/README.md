# vc_sweep

Read-only sweep of vCenter Automation GET operations. It calls the generated `vc_auto` bindings against a lab vCenter and reports where the bindings and the server disagree: bodies that do not decode, error bodies that do not decode, undeclared fields, unknown enum values, and operations the server does not have.

This crate is not published. It compiles only after the generator has written `vc_auto/src/api` and `vc_sweep/src/generated`, both of which git ignores.

## Generate

From `vc_auto_build/`:

```sh
cargo run --locked -- --spec data/vcenter.json --out ../vc_auto --sweep-out ../vc_sweep
cargo run --locked -- --spec data/vcenter.json --out ../vc_auto --sweep-out ../vc_sweep --check
```

A normal generator run writes both trees. The `vc_sweep` crate root must already exist.

## Run

```sh
cd vc_sweep
VIM_SERVER=vc.example VIM_USERNAME=… VIM_PASSWORD=… cargo run --locked -- [options]
```

`VIM_SERVER` is a host name, `host:port`, or a full `https://…` origin. A `.env` file in the working directory is loaded when present.

Certificates are verified by default. `--insecure` disables verification for lab servers. `--timeout SECS` overrides the 60 s per-call timeout.

Other options:

- `--per-list N` — IDs to follow from each list (default 3). `0` skips level-2 operations.
- `--api-release RELEASE` — send `api_release=RELEASE` on every request, including login and logout. Set it to the release whose types you can parse, such as `8.0.3.0`. A rejected value exits with code 2 before login. Without the option, no release is sent.
- `--only PREFIX` / `--skip PREFIX` — repeatable, case-sensitive operation-ID prefixes.
- `--verbose` — list uncovered operations by name.
- `--show-messages` — print the text of vAPI and OAuth error messages under the operation. **The text can contain names, IDs and paths from your vCenter**: review before sharing the report.
- `--help`

The sweep logs in, runs, then logs out. It is meant for lab vCenters.

## Report

Each line is one operation, outcome and detail, with a count. Field paths are normalized: list indexes become `[]` and map keys `[*]`, so a field missing from every item is one line, and its count is the number of responses that had it.

A 404 with a vAPI `NOT_FOUND` body is `missing` for an operation called without an ID, and `error` for one called with an ID taken from a list, where the object may have gone in between. The generated `WITH_ID` lists the latter.



| Outcome | Meaning |
|---|---|
| `ok` | decoded, scanner found nothing |
| `extra` | undeclared fields |
| `variant` | unknown enum values |
| `decode` | success body did not match the model (**failure**) |
| `error-body` | error body did not decode (**failure**) |
| `argument` | the sweep built a bad request (**failure**) |
| `error` | other API error |
| `missing` | operation not on this server: `OPERATION_NOT_FOUND`, any 404 from an operation called without an ID, or a 404 without a vAPI body |
| `too-large` | success body over the size limit |
| `transport` | no usable HTTP response |
| `skipped` | a list was empty, failed, or `--per-list 0` |
| `not covered` | GET the sweep does not call |

Exit `0` means no failures, `1` means a `decode`, `error-body` or `argument` outcome, and `2` means the run could not start.

## Privacy

The report may contain operation IDs, counts, status codes, vAPI error types, vAPI message IDs of errors without a type, field paths, unknown field names, unknown enum values, the expected type of a failed decode, the vCenter version and build, and the transport kind.

Unless `--show-messages` is given, it never contains response values, error messages, IDs used for traversal, URLs, or the `Display` of any error. Formatted response text is scanned in memory and dropped.

53 types redact secrets in `Debug` and omit `additional_properties_`. Unknown fields inside those types are not seen.

## Limits

The sweep calls input-free GETs and GETs whose only required input is one path parameter supplied by such a list. It skips `$Task` operations, `Vcenter.Identity.Broker.Tenants.OperatorClient_get`, query-parameter relations, paths with two or more IDs, and pagination beyond the first page.
