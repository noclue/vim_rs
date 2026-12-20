# Phase 3 design: operation stubs

**For review · 20 December 2026.** This document specifies the 1,360 generated operations and the small runtime under them. It replaces the earlier draft of this file. It covers phase 3 of the [master plan](vc_automation-spec.md) and wins where the two differ.

The shape was tried in a prototype at `vc_auto_build/experiments/operations`. It isn't in git, so **implement in the owner's checkout**, where it and the generated bindings exist. Treat it as read-only. Its `src/rt.rs` is the starting point for the runtime; §3.6 lists every difference between it and this design.

## 1. Scope

**In scope**

- `new(required…)` constructors on generated models.
- The runtime in `vc_auto::core`, replacing the current Serde-based code.
- One generated API struct per vendor tag (519) with one method per operation (1,360).
- Two ready-made clients behind opt-in features: `reqwest` (async) and `ureq` (blocking).
- Offline tests, two examples and updated docs.

**Out of scope**

- Automatic login, session renewal, retries and timeouts. `vc_core` provides connection and identity management in phase 5.
- Waiting for tasks, pagination helpers and live vCenter tests (phase 4).
- Publishing, the `vc_auto/.gitignore` rule and any change to `vim_rs`.

### Settled decisions

The owner has decided these. Implement them as written.

| Decision | Reason |
|---|---|
| API structs are generic over the client | One set of stubs serves async, blocking and sans-IO use |
| No default features | `midiserde` is the only mandatory dependency |
| One `Error` type with handwritten families | §3.5 |
| Any optional input goes into an options struct, with no minimum count | §4.3 |
| `new` on all 1,650 structs with required fields, including response-only ones | A type's API doesn't depend on where the spec uses it |
| No `Default` on those structs | A made-up required value would be sent as if the caller chose it |
| An optional inline body with nothing set sends no body, not `{}` | The spec marks the body optional |
| Options structs aren't `Clone` | Models aren't |
| `core` uses the generated error models, and generated code uses `core` | Both are in one crate, so the cycle is intended |
| Bindings stay ignored by git in this phase | Committing them is a separate step |

## 2. What an application writes

```rust
let client = Client::new(transport);              // see §3.8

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
```

### Handling errors

Match on `error_type()`. This creates a local account only when the server says it doesn't exist:

```rust
let accounts = LocalAccounts::new(&client);
match accounts.get("backup").await {
    Ok(_) => {}
    Err(e) => match e.error_type() {
        Some(ErrorType::NotFound) => accounts.create("backup", &config).await?,
        Some(ErrorType::Unauthenticated) => {
            let challenge = e.decode::<Unauthenticated>().and_then(|e| e.challenge);
            return Err(AppError::LoginRequired(challenge));
        }
        _ => return Err(e.into()),
    },
}
```

- **Don't create something because of a bare 404.** A wrong URL or a proxy can also return 404. `error_type()` is `Some(NotFound)` only when a vAPI error says so.
- `ErrorType` already tells the 25 vAPI errors apart. `decode` is needed only for extra fields, and only `Unauthenticated` and `Unauthorized` have one: `challenge`.
- Check `error_type()` before `decode`. Most vAPI errors have the same fields, so a successful `decode` doesn't identify the error.

### Choosing a client

The client's type decides what a method returns. Generated code is the same for all of them.

| Client | Feature | `get()` returns | Use |
|---|---|---|---|
| `SansIo` | none | `Call<CategoryModel>` | tests, custom I/O |
| `Client` with your own `Transport` | none | boxed `Send` `Future` | async applications |
| `Client` with `ReqwestTransport` | `reqwest` | boxed `Send` `Future` | async applications |
| `UreqClient` | `ureq` | `Result<CategoryModel, Error>` | no async runtime |

`Client` is the default type parameter of API structs. It has no dependencies itself, so it exists without any feature.

## 3. Runtime: `vc_auto::core`

Handwritten, in one file or a few small ones. It depends only on `midiserde` and the generated error models. It does no I/O; the two optional clients in §3.8 do.

### 3.1 Public types

```rust
pub enum Method { Get, Post, Put, Patch, Delete }

pub struct Request {
    pub method: Method,
    pub target: String,                          // encoded path and query, starts with "/api/"
    pub headers: Vec<(&'static str, String)>,
    pub body: Option<Vec<u8>>,
}

pub trait Execute: Clone {
    type Output<T: Send + 'static>;
    fn execute<T: Send + 'static>(&self, call: Call<T>) -> Self::Output<T>;
}

pub struct Call<T> { /* Result<Request, Error>, Decoder<T> */ }
impl<T> Call<T> {
    pub fn request(&self) -> Result<&Request, &Error>;
    pub fn into_parts(self) -> Result<(Request, Decoder<T>), Error>;
}

pub struct Decoder<T>(fn(Response) -> Result<T, Error>);
impl<T> Decoder<T> {
    pub fn decode(self, response: Response) -> Result<T, Error>;
}

pub trait Transport: Send + Sync + 'static {
    fn send(&self, request: Request, limits: Limits)
        -> BoxFuture<'_, Result<Response, BoxError>>;
}

pub struct Client { /* Arc<dyn Transport>, Limits */ }   // implements Execute
pub struct SansIo;                                       // Output<T> = Call<T>
```

- `Call` is plain data, not a future. It is `#[must_use]`.
- `Client::execute` returns `BoxFuture<'static, Result<T, Error>>`. Nothing is sent before the first poll. Dropping the future after that doesn't undo the operation on the server.
- A client whose futures aren't `Send`, such as a browser client, implements `Execute` itself. Generated code doesn't change.
- `Client` implements `Debug` without showing the transport, so API structs can derive `Debug`.
- `core` also exports `ErrorType`, an alias of `bindings::vapi::std::errors::error::Type`.

### 3.2 Request encoding

A crate-private builder is used only by generated code:

```rust
pub(crate) fn op<'a>(method: Method, template: &'static str) -> Op<'a>;

impl<'a> Op<'a> {
    fn path(self, value: &dyn Serialize) -> Self;                 // next {placeholder}
    fn query(self, name: &str, value: &dyn Serialize) -> Self;
    fn header(self, name: &'static str, value: &dyn Serialize) -> Self;
    fn body(self, value: &dyn Serialize) -> Self;                 // whole JSON body
    fn field(self, name: &'static str, value: &'a dyn Serialize) -> Self; // inline body member
    fn form(self, value: &dyn Serialize) -> Self;                 // form-encoded body
    fn json<T: Deserialize>(self) -> Call<T>;
    fn empty(self) -> Call<()>;
}
```

| Part | Rule |
|---|---|
| Template | Written as in the spec, without the `/api` prefix, which `op` adds. A template that already has a query (`?action=x`) gets further pairs joined with `&`. |
| Path | Strings, enums, integers and booleans. Every byte outside `A–Z a–z 0–9 - _ . ~` is percent-encoded. 9.1.2.0 has only strings and two int64 parameters; the other types are for later specs. |
| Query | OpenAPI `form` with `explode: true`. `None` and empty lists add nothing. A list repeats its key. An object adds its own members; its parameter name isn't sent. An object with nothing set adds nothing. Names and values are percent-encoded like a path, so a space is `%20`. An empty string is sent as `name=`. |
| Header | The same value types as a path. `None` adds nothing. |
| Body | JSON. An optional body that is `None` sends no body and no `content-type`. |
| Inline body | A JSON object of the members that aren't `None`. If every member is `None`, there is no body. `{}` is never sent in its place. |
| Form | The same encoding as a query, including `%20` for a space, sent as `application/x-www-form-urlencoded`. |

**Arguments that can't be sent safely fail before any I/O** with `Error::Argument`. The builder keeps the first such error, and `Call` carries it.

- **Path value empty, `.` or `..`.** HTTP libraries resolve the dots, even when written as `%2e%2e`, so the request could reach another endpoint. For example, deleting the ID `..` would address the parent resource. An empty ID turns "get one" into "list all".
- **Header value with anything but visible ASCII and spaces.** A line break would inject another header.
- **Path or header value of any other type**, such as a list, an object, a float or, in a path, `null`.

A `/` inside an ID is sent as `%2F`. That is correct, but a proxy that decodes it early could still change the path. This can't be prevented here; phase 4 tests such an ID against a real server.

The builder sets only `content-type` and the headers the spec documents. A transport may add others, such as `accept`.

### 3.3 Responses and limits

`Response` has private fields and can only be filled through `push`, so no client can skip the limits.

```rust
pub struct Limits { pub error_body: usize, pub success_body: usize }

impl Response {
    pub fn new(status: u16, headers: Vec<(String, String)>, limits: Limits) -> Self;
    pub fn push(&mut self, chunk: &[u8]) -> bool;   // false: stop reading
    pub fn status(&self) -> u16;
    pub fn headers(&self) -> &[(String, String)];
    pub fn body(&self) -> &[u8];
    pub fn is_truncated(&self) -> bool;
}
```

| Limit | Default | Beyond it |
|---|---|---|
| `error_body` | 64 KiB | Reading stops. The error keeps the first part and `is_truncated()` is true. |
| `success_body` | 64 MiB | Reading stops. The call fails with `Error::TooLarge`. |

- `Client::with_limits` overrides both. `usize::MAX` removes a limit.
- Limits count decompressed bytes, so a compressed body can't get around them.
- The largest Automation responses are expected to be cluster configurations of 10–15 MiB. This is an estimate, not a measurement.
- A cut vAPI error is normally no longer valid JSON. The status survives; `error_type()` is then `None`.

### 3.4 Decoding

| Case | Result |
|---|---|
| Status outside 200–299 | `Error::Api` |
| 2xx, body over the limit | `Error::TooLarge` |
| 2xx from `json()` | The decoded value. A body of zero bytes is read as `null`, so `Option<T>` gives `None` and any other type fails with `Error::Decode`. A body with only whitespace is invalid JSON and fails. |
| 2xx that doesn't match the model | `Error::Decode`, keeping at most `error_body` bytes |
| 2xx from `empty()` | `()`. The body is ignored. |

### 3.5 Errors

```rust
#[non_exhaustive]
pub enum Error {
    Argument { name: &'static str, reason: &'static str },     // nothing was sent
    Transport(BoxError),                                       // the operation may have run
    Decode { expected: &'static str, response: Response },     // it did run
    TooLarge { status: u16, limit: usize },                    // it did run
    Api(Box<ApiError>),
}

#[non_exhaustive]
pub enum ErrorDetail { Vapi(vapi::std::errors::Error), Oauth(oauth_2::errors::Error), Other }

impl Error    { fn api(&self) -> Option<&ApiError>; fn error_type(&self) -> Option<&ErrorType>; fn status(&self) -> Option<u16>;
                fn decode<T: Deserialize>(&self) -> Option<T>; }   // see below
impl ApiError { fn status(&self) -> u16; fn detail(&self) -> &ErrorDetail; fn response(&self) -> &Response;
                fn error_type(&self) -> Option<&ErrorType>; fn decode<T: Deserialize>(&self) -> Option<T>; }
```

Struct variants are also `#[non_exhaustive]`.

- `Error::error_type` and `Error::decode` forward to `ApiError`. `Error::status` also covers `Decode` and `TooLarge`.
- **Families are handwritten.** Each variant is named after its namespace in the spec: `Vapi.Std.Errors.Error` and `Oauth2.Errors.Error`. Of 5,174 documented error responses, 5,170 are vAPI, 1 is OAuth and 3 are LogCollection models.
- **Order:** decode the vAPI base model, which requires `messages`. If that fails, decode the OAuth model, which requires `error`. Otherwise the detail is `Other`. The two can't be confused.
- **New families are not added automatically.** Trying models in turn works only if their required fields differ. The LogCollection `ClientError` and `ServerError` have the same single field, so an automatic list would report every server error as a client error. Instead, generation fails when an operation documents an error outside the known families (§5.4). A maintainer then adds a variant or an exemption.
- **Concrete models:** the caller checks `error_type()`, then calls `decode::<InvalidArgument>()`. LogCollection errors have no `error_type`; their detail is `Other`. The caller picks `decode::<ClientError>()` or `decode::<ServerError>()` by status.
- **`Display`** shows the kind of failure, the status, the error type and the server's default messages. It never shows body text. `Error` implements `std::error::Error`, and `source()` returns the inner error of `Transport`.
- **`Debug` must not show secrets or recurse into server data.** Deeply nested JSON inside a 64 KiB error can overflow the stack when printed with `{:?}`, and an `unwrap()` is enough to trigger that. Write these by hand:

| Type | `Debug` shows |
|---|---|
| `Request` | method, target, body length |
| `Response` | status, body length, truncation |
| `ApiError` | status, error type, default messages, the `Response` summary |
| `ErrorDetail` | the variant name and error type |
| `Error` | may be derived, because its parts are safe |
| `Auth` (§3.8) | the variant name |

Header values, body bytes and the decoded `detail` are never shown. `body()` and `detail()` still return everything, so their docs warn that printing them is unsafe. `Error::Decode` can hold part of a 2xx body, which for `Cis.Session_create` is a session ID.

### 3.6 Changes from the prototype

1. `Call` holds `Result<Request, Error>`, with `Error::Argument` for unsafe path and header values.
2. `path` and `header` take `&dyn Serialize`, so integers and later scalar types need no special case.
3. `json()` reads an empty body as `null`.
4. An inline body with no members set sends nothing. The prototype sends `{}`.
5. New `form()`.
6. `op` and `Op` are crate-private.
7. `Client` implements `Debug`. `ApiError` and `ErrorDetail` have a handwritten `Debug`. `Error` gets `decode()`. `Error` implements `source()`.

### 3.7 What a transport must do

Document this on `Transport` and `Execute`. The clients in §3.8 follow it too:

- Send `target` unchanged after the server's origin. Don't decode or normalize it.
- Use HTTPS and verify certificates by default.
- Add authentication. Only `POST /api/session` uses basic authentication. `GET` and `DELETE /api/session` and all other operations use the `vmware-api-session-id` header. `POST /api/vcenter/authentication/token` also accepts a bearer token.
- Don't follow redirects. A redirect could send the session header to another host.
- Don't retry a request that may have reached the server, unless repeating it is harmless.
- Send the body whatever the method is. Four GET and four DELETE operations have one.
- Return non-2xx responses as `Response`, not as an error.
- Feed decompressed chunks to `push` and stop when it returns `false`.

### 3.8 Clients behind features

```toml
[features]
default = []
reqwest = ["dep:reqwest", "reqwest/default-tls"]
ureq = ["dep:ureq", "ureq/rustls"]
```

Both dependencies use `default-features = false`. Each client is one small file.

```rust
#[non_exhaustive]
pub enum Auth {
    Login { username: String, password: String },   // sent only with POST /api/session
    Session(String),                                 // sent with every request
}

// feature "reqwest": implements Transport
impl ReqwestTransport {
    pub fn new(origin: &str, auth: Auth, builder: reqwest::ClientBuilder) -> Result<Self, Error>;
    pub fn with_auth(&self, auth: Auth) -> Result<Self, Error>;   // shares the connections
}

// feature "ureq": implements Execute with Output<T> = Result<T, Error>
impl UreqClient {
    pub fn new(origin: &str, auth: Auth, agent: ureq::Agent) -> Result<Self, Error>;
    pub fn with_auth(&self, auth: Auth) -> Result<Self, Error>;
    pub fn with_limits(self, limits: Limits) -> Self;
}
```

Logging in is two explicit steps. There is no hidden state, renewal or logout.

```rust
let login = ReqwestTransport::new("https://vc.example.com", Auth::Login { username, password },
                                  reqwest::Client::builder())?;
let session = cis::Session::new(&Client::new(login.clone())).create().await?;
let client = Client::new(login.with_auth(Auth::Session(session))?);
// … work …
cis::Session::new(&client).delete().await?;
```

- **The application keeps control of TLS, proxies and timeouts** through the builder or agent it passes in.
- **Always set by us:** no redirects. For reqwest, `redirect(Policy::none())` on the builder. For ureq, per request: `max_redirects(0)` and `http_status_as_error(false)`.
- **No proxy for an `http` origin:** `no_proxy()` on the reqwest builder and `proxy(None)` per ureq request. Otherwise `HTTP_PROXY` would send localhost credentials to another machine in clear text.
- **ureq and empty bodies:** for POST, PUT and PATCH without a body, pass an empty byte vector, so ureq sends `content-length: 0` instead of a chunked body. Confirm this in the client tests.
- **Trusted certificates differ.** reqwest uses the operating system's; ureq uses Mozilla's bundled list. For a private vCenter CA with ureq, set `root_certs` in the agent's TLS configuration. Show this in the docs of `UreqClient::new`, and mention there that ureq's TRACE log isn't redacted.
- **`origin`** is `https://host[:port]`, with an optional trailing slash. One shared function checks the raw string and rejects anything else: user info, path, query, fragment, backslash or whitespace. Requests use the checked string without the slash. `http` is accepted only for `localhost`, `127.0.0.1` and `[::1]`.
- **`Login` adds nothing to other requests.** The server answers those with 401.
- Values that would make an invalid header fail with `Error::Argument`, as does a `:` in the user name. Basic authentication encodes with Midiserde's existing base64 support.
- Both types implement `Clone`. Neither shows credentials in `Debug`.
- reqwest and ureq appear in the public API, so a new major version of either is a breaking change for that feature.
- The `reqwest` feature isn't supported on WebAssembly, because its futures there aren't `Send`.

## 4. Generated code

### 4.1 Files and names

For the tag `Cis.Tagging.Category`:

| Item | Where | Public path |
|---|---|---|
| API struct | `cis/tagging/api_.rs` | `cis::tagging::Category` |
| Options structs | `cis/tagging/category/options_.rs` | `cis::tagging::category::…Options` |

- **One `api_.rs` per module.** It holds every API struct of that module: `Category`, `Tag` and `TagAssociation` share `cis/tagging/api_.rs`. **One `options_.rs` per API struct** that has options, in the module named after the struct.
- `api_.rs` and `options_.rs` are re-exported with `pub use`, as `data_.rs` and `enums_.rs` are today. The options module is created when it doesn't exist yet.
- **Method name:** the operation ID without the `<tag>_` prefix, `$` replaced by `_`, in snake case. `apply$Task` becomes `apply_task`.
- **Argument and options member name:** the wire name in snake case. `Client-Token` becomes `client_token`.
- Digits stay attached to the preceding letters: `listV2` becomes `list_v2`, not the `list_v_2` that `convert_case` gives by default. Use `.without_boundaries(&[Boundary::LOWER_DIGIT, Boundary::UPPER_DIGIT])`. Eight methods are affected, all ending in `V2`. Existing module names such as `oauth_2` don't change.
- Both are made safe as field names are today: `move` becomes `r#move`.
- **Options struct name:** the method name in Pascal case plus `Options`.
- Methods are sorted by name. API structs are sorted by tag.

### 4.2 Shape

```rust
/// <tag description>
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Category<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Category<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// <operation description>
    ///
    /// `GET /api/cis/tagging/category/{categoryId}`
    ///
    /// Operation ID: `Cis.Tagging.Category_get`
    ///
    /// ## Parameters:
    ///
    /// ### category_id
    /// <parameter description>
    ///
    /// ## Returns:
    ///
    /// <success response description>
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: <response description>
    pub fn get(&self, category_id: &str) -> C::Output<crate::bindings::cis::tagging::CategoryModel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/cis/tagging/category/{categoryId}")
                .path(&category_id)
                .json(),
        )
    }
}
```

- A section with nothing to say is omitted, as is `Returns` when the text is only "Success!". Arguments from an inline body and the `body` itself are listed under `Parameters`; options members carry their own docs.
- Operation and tag text comes from `description`. No operation has a `summary`.
- All vendor text goes through the existing `docs()` function. String literals are written with Rust escaping (`{:?}`).
- The 76 deprecated operations get `#[deprecated]`.
- The generated root module allows `deprecated` and `clippy::too_many_arguments`. Methods have few arguments, but constructors have up to 16.

### 4.3 Inputs

Positional arguments come in this order: path parameters in URL order, required query parameters, required inline body members, the body, then options. Within a group, the order is the spec's.

| Input | Becomes |
|---|---|
| Path or required query parameter | Positional |
| Required body, unless it is an inline object with listed members | `body: &T`, by the type table below |
| The same, but optional | `body: Option<&T>` |
| Inline object with listed members, required member | Positional, sent with `.field()` |
| Optional query parameter, header or inline member | Member of the options struct |
| Any optional input in the options struct | One final argument, `options: &<Method>Options` |

**There is no threshold.** An operation gets an options struct as soon as it has one optional query parameter, header or inline body member. The number of required arguments doesn't matter. A single optional input isn't a positional `Option`, so a later release can add more without changing the signature. An optional body that isn't inline stays positional.

There are 136 options structs; 77 of them have one member. The other 1,224 operations have none. They derive `Debug` and `Default`. They don't derive `Clone`, because models don't.

**Argument types**

| Spec type | Positional | Options member |
|---|---|---|
| string, date-time, URI, password | `&str` | `Option<String>` |
| boolean, int64, double | by value | `Option<…>` |
| enum, including recovered ones | `&E` | `Option<E>` |
| object | `&T` | `Option<T>` |
| array | `&[T]` | query: `Vec<T>`; inline body: `Option<Vec<T>>` |
| map | `&BTreeMap<String, T>` | `Option<BTreeMap<String, T>>` |
| `format: byte` | `&Base64Bytes` | `Option<Base64Bytes>` |

A query list has no separate "empty" on the wire, so `Vec` is enough. In a JSON body, a missing list and an empty one differ. For example, publishing a library without `subscriptions` publishes to all of them.

### 4.4 Outputs

| Success response | Output | Finish with |
|---|---|---|
| JSON object, enum, list or map | The type a model field would have, such as `Vec<T>` | `.json()` |
| JSON boolean, int64, double | `bool`, `i64`, `f64` | `.json()` |
| JSON string, including date-time, URI and password | `String` | `.json()` |
| JSON, nullable (20 operations) | `Option<T>` | `.json()` |
| `format: byte` (1 operation) | `Base64Bytes` | `.json()` |
| No content | `()` | `.empty()` |
| 204 with a documented string (2 operations) | `()` | `.empty()` |

A 204 response can't carry a body, so the two documented strings are dropped and recorded as generator decisions. `$Task` operations return the task ID as `String` and don't wait.

### 4.5 Special cases in this spec

| Case | Count | Rule |
|---|---|---|
| Template query key without a value that is also a declared parameter, such as `?library_id` | 4 | Remove it from the template. The parameter supplies it. |
| Template query key without a value and not declared: `?with-removed-components` | 6 | Keep it as written. |
| Integer path parameter (`pid`) | 2 | `i64` |
| JSON string as the whole body | 10 | `&str`, or `Option<&str>` when optional; the byte string is `&Base64Bytes` |
| JSON array or map as the whole body, such as `Vcenter.ConsumptionDomains.Zones.Cluster.Associations_add` | 3 | `body: &[T]` or `&BTreeMap<String, T>` |
| Form body (`Vcenter.Authentication.Token_issue`) | 1 | `.form(&body)` |
| Method named `clone` (`Vcenter.VM`) | 1 | Keep it. It hides `Clone::clone` on `Vm`; `Clone::clone(&vm)` still works. |

### 4.6 Constructors on models

Every struct with at least one required field gets `new`. These structs still have no `Default`, because a made-up required value would be sent as if the caller chose it.

```rust
impl CreateSpec {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(name: impl Into<String>, description: impl Into<String>,
               cardinality: Cardinality, associable_types: Vec<String>) -> Self { … }
}
```

- Arguments follow the struct's field order. Strings, date-times, URIs and passwords take `impl Into<String>`. Every other field takes exactly its declared type: `bool`, `i64`, `f64`, `Vec<T>`, `BTreeMap<String, T>`, `Vec<u8>`, an enum or a struct. No required field is boxed.
- Optional fields become `None` and `additional_properties_` is empty.
- There are 1,650 such structs; the largest has 16 required fields. All of them get `new`, including response-only ones, so a type's API doesn't depend on where the spec uses it.
- `new` knows only what the schema marks as required. Rules such as "choose one of these" stay in the docs.
- A discriminator such as `capability` is an ordinary argument. When the struct is a target of a base's discriminator mapping, the docs of `new` name the value, for example: `capability` is `com.vmware.vcenter.compute.policies.capabilities.disable_drs_vmotion`. The loader already keeps the mapping in `DiscriminatorInfo.mapping`.
- A new required field in a later release changes the signature.

## 5. Generator changes

### 5.1 Model

```rust
pub struct Operation {
    pub id: String,
    pub method: String,
    pub path: String,
    pub description: String,
    pub deprecated: bool,
    pub parameters: IndexMap<String, Parameter>,
    pub request_body: Option<RequestBody>,
    pub output: Option<DataType>,              // None: no content
    pub output_description: String,
    pub errors: Vec<ErrorResponse>,            // for docs, in status order
}

pub enum RequestBody {
    Json { data_type: DataType, description: String },   // Optional(..) when not required
    Form { data_type: DataType, description: String },
    Inline { members: IndexMap<String, Field> },
}

pub struct ErrorResponse { pub status: u16, pub schema: String, pub description: String }
```

### 5.2 Loader

- **Inline bodies:** 98 operations. Build members with the same code as struct fields, so nullability, optionality and secrets follow the same rules. Extract that code from `add_fields` in `data_structures.rs`.
- **Documented enums:** `recover_operation_sites` only checks inline members today. Promote their types, as it already does for parameters and responses.
- **Nullable outputs:** wrap the output in `Optional` when the schema or its target is nullable. Use `schema_or_target_is_nullable`.
- **Errors:** replace `error_schemas` and the `allOf` walk behind it with the `errors` list.
- **Module tree:** register options structs, so the existing collision check covers them.

### 5.3 Emitter

Add an operation emitter beside `emit.rs`. It uses the same `names.rs` functions and returns text in `EmittedTree`. Delete `src/generator/proxies.rs`, `src/printer.rs` and their `mod` lines. Remove `symbols` from `EmittedTree` only if no test needs it.

### 5.4 Checks

**Fail generation, naming the operation.** The loader checks what it would otherwise drop:

- the method isn't GET, POST, PUT, PATCH or DELETE
- the operation doesn't have exactly one tag, or its ID doesn't start with `<tag>_`
- the number of 2xx responses isn't exactly one; today the loader prints a warning and picks one
- a request body doesn't have exactly one content type, a success response has more than one, or either has an unsupported one; a success response without content is valid (§4.4)
- path placeholders and path parameters differ
- a documented error isn't vAPI, OAuth or one of the two LogCollection models; compare the root of its `allOf` chain

The emitter checks names and shapes:

- two arguments, two options members or two methods of a struct get the same name, or a method is called `new`
- an argument is called `self`, `body` or `options` without being one
- two query inputs produce the same key
- a query object has a member that isn't a scalar
- an options member is a secret

None of these occurs in 9.1.2.0. They protect later releases.

## 6. Cleanup in `vc_auto`

- Delete `src/core/client.rs`, `src/core/errors.rs`, `src/core/helpers.rs` and the unused `src/errors.rs`. The failing `test_serialize_query_params` goes with them.
- Remove `serde`, `serde_json`, `indexmap`, `thiserror` and `tracing` from the dependencies. Only `midiserde` remains as a mandatory dependency; `reqwest` and `ureq` are optional. `tests/models.rs` uses `serde_json`, so keep it as a dev-dependency.
- Re-export the public types of §3 at the crate root by name.

## 7. Tests

1. **Coverage against the raw spec** (`vc_auto_build`). Parse the raw JSON without using the loader. Scan the generated text of every method and compare the operation ID, HTTP method, template, placeholder count, query, header and body member names, whether each input is positional or in the options struct, and whether it ends in `.json()` or `.empty()`. It doesn't check Rust types; those come from the mapping the model tests already cover. All 1,360 must match, allowing only the exceptions in §4.4 and §4.5.
2. **Wire tests** (`vc_auto/tests/operations.rs`). Port the prototype's 10 tests to generated code. Add one for each rule in §3.2, §3.4 and §4.5 that they don't cover, including `.`, `..` and empty path values, a header with a line break, an inline body with nothing set, a nullable output with `null` and with an empty body, and the form body. Also check that `{:?}` on an error with 10,000 nested arrays returns normally and that a value in the error's `data` doesn't appear in it.
3. **Generator failures.** One table-driven test with a small fixture for each rule in §5.4, checking the specific message.
4. **Constructors.** `CreateSpec::new(…)` with `..` for a VM and a category, and the exact JSON they produce.
5. **Clients.** One shared test suite runs both clients against a local socket: a GET with a body, a 404, an endless error body, a redirect that must not be followed, the session header on normal requests, and the password sent only with `POST /api/session`. With `HTTP_PROXY` set, a localhost request must not reach the proxy; run that case in its own process. Also check the rejected origins.
6. **Examples.** `tour.rs` needs no feature and runs offline. `clients.rs` needs both features and shows login, the same call through both clients and error handling, against a local socket.

Existing tests keep passing, except that tests of loader behavior changed by §5 are updated to the new behavior. Inventory tests that count files or symbols are updated, not removed.

## 8. Order of work

Each step compiles and passes its tests. Commit nothing; the owner commits.

1. Constructors on models (§4.6).
2. Runtime and cleanup (§3, §6). Integration tests can't call the crate-private `op`, so put a small handwritten API struct in a temporary public module in `vc_auto/src/` and test through it.
3. Loader (§5.1, §5.2).
4. Emitter for `Cis.Tagging.*`. Delete the temporary module and rerun the wire tests on generated code.
5. All operations, the coverage test and the failure fixtures.
6. The two clients (§3.8), examples and `GENERATION.md`. Rename `phase2_smoke.sh` to `smoke.sh` and run all `vc_auto` tests in it.

## 9. Acceptance

`vc_auto/Cargo.lock` and the bindings are ignored by git. After changing dependencies, update the lockfile once without `--locked`, and generate the bindings before testing `vc_auto`.

```sh
# vc_auto_build
cargo test --locked
cargo run --locked -- --check            # after generating

# vc_auto
cargo test --locked                      # no known failures
cargo test --locked --all-features
cargo check --locked --features reqwest
cargo check --locked --features ureq
cargo tree --locked -e normal            # midiserde and its own dependencies only
cargo run --locked --example tour
cargo run --locked --example clients --all-features
cargo check --locked --lib --target wasm32-unknown-unknown
```

- The generator reports 519 API structs, 1,360 operations and 136 options structs.
- Model types, fields and wire behavior are unchanged. The only model change is the added `new`.
- Generated code and the runtime compile without warnings.
- Report the clean check and build times of `vc_auto` before and after. They are for information, not a limit.

## 10. Later

- **Phase 4:** live Category CRUD, whether servers accept a missing optional body, and an ID containing `/`.
- **Phase 5:** `vc_core` implements `Transport` and adds login, renewal and logout. The two feature clients stay for applications that don't need that.
- **WebAssembly:** the prototype runtime and models pass `cargo check` for `wasm32-unknown-unknown`. Nothing has run in a browser.
- **`vim_rs`:** the same pattern could apply in a breaking release. Its 2,243 generated client calls have four shapes. The hard part is the multi-call helpers (`ObjectRetriever`, `CacheManager`, `TaskTracker`). Its success path should stay unlimited by default, because one PropertyCollector response can be very large.
