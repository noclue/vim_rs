# Phase 3 design — operation API

**Draft for discussion · 20 December 2026.** It proposes what the 1,360 generated operations look like to an application. The [prototype](../vc_auto_build/experiments/operations) compiles against the real generated models. Start with [tour.rs](../vc_auto_build/experiments/operations/examples/tour.rs), which is the code an application would write.

```sh
cd vc_auto_build/experiments/operations   # needs generated vc_auto bindings
cargo run --example tour
cargo test
```

## What it looks like

```rust
let client = Client::new(transport);

let categories = Category::new(&client);
let id = categories
    .create(&CreateSpec::new("os", "Guest OS", Cardinality::Single, vec![]))
    .await?;

let running = Vm::new(&client)
    .list(&vm::ListOptions {
        power_states: vec![State::PoweredOn],
        ..Default::default()
    })
    .await?;

match categories.get(&id).await {
    Err(e) if e.error_type() == Some(&ErrorType::NotFound) => { /* gone */ }
    other => println!("{}", other?.name),
}
```

A generated method contains no I/O, no async and no encoding logic. The client's type decides what it returns:

```rust
pub struct Category<C = Client> { client: C }

impl<C: Execute> Category<C> {
    pub fn get(&self, category_id: &str) -> C::Output<CategoryModel> {
        self.client.execute(
            op(Method::Get, "/cis/tagging/category/{categoryId}")
                .path(category_id)
                .json(),
        )
    }
}
```

| Client | `get()` returns | Use |
|---|---|---|
| `Client` (default) | boxed, `Send`, standard `Future` | async applications |
| A blocking client, such as one on ureq | `Result<CategoryModel, Error>` | no async runtime |
| `SansIo` | `Call<CategoryModel>`, the request and its decoder | tests, custom I/O |

[sans_io.rs](../vc_auto_build/experiments/operations/examples/sans_io.rs) runs all three, with real ureq and reqwest: `cargo run --example sans_io`.

## Rules for the generator

| Input | Becomes |
|---|---|
| Vendor tag `Cis.Tagging.Category` | `cis::tagging::Category`, beside its models |
| Path parameters | Positional, in URL order |
| Required query parameters | Positional |
| Required body with a named schema | `body: &T`, last |
| Optional body with a named schema | `body: Option<&T>`; `None` sends no body |
| Inline request object | Required members are positional |
| Everything optional | Members of one `<Method>Options` struct with `Default` |
| Optional list | `Vec<T>`; empty means absent, which is the same on the wire |
| `$Task` operation | `apply_task`, returns the task ID as `String` and doesn't wait |
| No documented response body | Output type `()` |

These rules were applied to the whole spec with a throwaway generator:

- All 1,360 operations compile. That run used the earlier non-generic client; repeat it for the generic one. There are 519 API structs and 136 options structs, with no name clashes among them or with the models.
- 1,224 operations (90%) have no optional inputs, so no options struct. No method has more than 5 positional arguments.
- Object query parameters contain no nested objects, so one level of expansion is enough.
- Two exceptions turned up. Two operations have an integer path parameter, so `path()` takes any `Display` value. One operation has an input named `params`, so the argument is called `options`.
- The stubs are 0.47 MB of source. They add about 0.7 s to an 18.6 s clean build and nothing measurable to `cargo check` (single runs).

## Decisions

All settled on 20 December 2026.

**Optional inputs use an options struct** with `Default`, not chained setters.

**API structs are generic over the client, with a default:** `Category<C = Client>`. Async applications never write the parameter. `Client` hides the HTTP library behind `Arc<dyn Transport>`, so `vc_core` can implement `Transport` in phase 5 and `vim_rs` keeps `Arc<dyn VimClient>`. `C::Output<T>` in rustdoc is the cost; explain it on each API struct.

**`Call<T>` is plain data, not a future.** Only the async client returns a future, and it sends nothing until first polled.

**One top-level `Error`.** A type parameter can't work in general: the two LogCollection operations each document vAPI errors and their own error models.

```rust
#[non_exhaustive]
pub enum Error { Transport(BoxError), Decode { .. }, TooLarge { .. }, Api(Box<ApiError>) }

#[non_exhaustive]
pub enum ErrorDetail { Vapi(vapi::Error), Oauth(oauth::Error), Other }
```

- `#[non_exhaustive]` makes applications include a `_` arm, so adding a variant isn't a breaking change. `ApiError` has private fields and accessors for the same reason.
- There is no `Any` and no registry. `ApiError` keeps the status, headers and body, up to the limit below. The caller checks `error_type()`, then calls `decode::<InvalidArgument>()` for the concrete model. LogCollection errors use the same call.

**Response bodies are bounded while they are read**, after decompression. `Limits` is set per client.

| Limit | Default | Beyond it |
|---|---|---|
| `error_body` | 64 KiB | Reading stops. The error keeps the first part and `is_truncated()` is true. |
| `success_body` | 64 MiB | Reading stops and the call fails with `Error::TooLarge`. |

- Both can be overridden with `Client::with_limits`; `usize::MAX` removes a limit. The largest Automation responses are expected to be cluster configurations of 10–15 MiB. This is an estimate, not a measurement.
- Don't carry `success_body` over to `vim_rs` as is. One PropertyCollector response can hold full host or VM descriptions for many objects, so its success path should stay unlimited by default.
- A client adds chunks with `Response::push`, which returns `false` when it must stop. `Response` has no other way to take a body, so a client can't skip the limit.
- A cut vAPI error is no longer valid JSON. The status survives, but `error_type()` is normally `None`.
- A 2xx body that doesn't match the model is cut to `error_body` before the error keeps it.

**Model structs keep all fields public** and are never `#[non_exhaustive]`. Either would stop applications from using struct literals and `..`.

**Models with required fields get `new(required…)` and no `Default`.** Models without required fields get `Default` and no `new`. No setters.

```rust
let spec = CreateSpec {
    name: Some("db 3".into()),
    placement: Some(PlacementSpec {
        folder: Some("group-v3".into()),
        cluster: Some("domain-c8".into()),
        datastore: Some("datastore-11".into()),
        ..Default::default()
    }),
    ..CreateSpec::new(GuestOs::OtherLinux64)
};
```

`new` covers only what the schema marks as required. VM placement shows the limit: the schema marks every member optional, while the text says that folder, datastore and a compute target are currently required. Only the docs and the server can tell the caller that.

A missing required value has no safe default: a made-up memory size would be sent as if the caller chose it. That is why these structs have no `Default`.

## WebAssembly and vim_rs

**WebAssembly:** the models and this runtime pass `cargo check` for `wasm32-unknown-unknown`. Browser futures aren't `Send`, so a browser client implements `Execute` with its own future type. Generated code doesn't change; a wire test covers such a client. Nothing has run in a browser, where vCenter must also be reachable under the browser's cross-origin rules.

**vim_rs** could adopt the same pattern later. It is not part of phase 3.

- Its 2,243 client calls in generated stubs have only four shapes: `invoke`, `invoke_optional`, `invoke_void` and `fetch_property_raw`. The generator can emit them in the new form.
- A call must be encoded as JSON or SOAP, which is known only at run time. The client has to expose its protocol before encoding.
- Helpers that make several calls (`ObjectRetriever`, `CacheManager`, `TaskTracker`) are the real work. Each needs a separate blocking version or an I/O-free core. `TaskTracker` also needs a background task.
- `reqwest` and tokio's multi-thread runtime are required dependencies today. Tokio's is the first error in a wasm build.
- Replacing `async fn` with `C::Output<T>` is a breaking release.

## What changes in the code

- **`vc_auto::core`:** `client.rs`, `errors.rs` and `helpers.rs` are replaced by the prototype's [rt.rs](../vc_auto_build/experiments/operations/src/rt.rs). That removes `serde`, `serde_json` and `indexmap` from `vc_auto`, and the failing `test_serialize_query_params`. `vc_auto/src/errors.rs` is an unused duplicate; delete it.
- **Loader:** `load_request_body_from_operation` reduces an inline request object to an untyped map. It must keep the members and which are required, for 99 operations.
- **Generator:** rewrite `proxies.rs` around the table above. Keep its verb and method assertions.

## Edge cases to settle while implementing

- One form-encoded body. The query encoder can produce it.
- One body is a bare base64 string. It must not be sent as a number array.
- Two 204 responses declare a string. Return `()` and promise no ID.
- An optional inline object with no members set currently sends `{}`. Check against a live server whether an absent body is better.
- A nullable success body must become `Option<T>`.

## Suggested order

1. Generate `new(required…)` with the models.
2. Land the runtime in `vc_auto::core` with the prototype's wire tests.
3. Generate Category, Tag and TagAssociation, and compare them with the prototype.
4. Generate everything, with a test that compares method, path and operation ID against the spec.
5. Run Category CRUD live through generated code.
