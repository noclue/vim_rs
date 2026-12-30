# One connection, any HTTP stack: `vc_core`, sans-I/O and `ureq` for `vim_rs`

**Revised 26 December 2026.** Covers phases 5–7 of the [master plan](vc_automation-spec.md) and wins where the two differ. Work orders A1, A2, B1, B2, C1, C2, C3, D1, E1, E2, F1 and G1 are implemented. Live check 3 passed on ESXi 8.0.3, and the SOAP faults were checked on vCenter 8.0.3.

**If you implement this:** take one work order from §10 at a time. The decisions in §2 are final. Signatures shown in Rust are binding; names marked *internal* may change. If the code contradicts a decision or a binding signature, stop and report it. For smaller gaps, choose the simplest behavior that keeps today's, and mention it in the review.

## 1. Goals

1. An application picks its HTTP stack: `reqwest` (async), `ureq` (blocking) or its own (sans-I/O). This holds for `vc_auto`, `vim_rs`, and the task, property and performance utilities.
2. `vc_auto` and `vim_rs` work alone, and can share one connection, and one login where vCenter allows it.
3. Async code written for `vim_rs` 0.7 compiles against 0.8 with the few changes listed in §9.

**Not in scope:** session keep-alive and renewal, SAML and OAuth login (§4 leaves room), waiting for Automation tasks, a C API, code generic over async and blocking `vim_rs` clients, and the old `/rest` API.

## 2. Decisions

All agreed with the owner.

| # | Decision | Section |
|---|---|---|
| 1 | One version for `vim_rs`, `vim_macros`, `vc_core` and `vc_auto`, starting with 0.8.0 | §9 |
| 2 | `client::Error` stays an enum, becomes `#[non_exhaustive]`, and carries opaque structs of ours | §5 |
| 3 | `vc_core` is written anew from `vc_auto::core`. The current crate is replaced | §4 |
| 4 | One-off operations stay `async fn`: the bindings, `fetch_property`, `ObjectRetriever` and perf queries. Only the update hub is a hand-written state machine | §6, §8 |
| 5 | Blocking users get `vm.name()?` from a generated module `vim_rs::blocking` | §7 |
| 6 | The generated async bindings (`vim_rs::mo`) don't change. The client's constructors, errors and features do | §9 |
| 7 | The update hub creates its own PropertyCollector, or uses one the application supplies | §8 |
| 8 | The connection owns its sessions. Closing any client on it closes all | §4 |
| 9 | `vc_core` has no general cache. It does remember whether the server shares sessions | §4 |
| 10 | No session renewal. A lost session is an error, and the application starts again | §4 |
| 11 | Blocking SOAP over `ureq` is part of 0.8.0, for ESXi and old vCenters | §4 |
| 12 | Async and blocking are separate types from the transport up. Mixing them doesn't compile | §4 |

**Changes to the master plan:**
- `ServiceContent` is not cached in `vc_core`; each `vim_rs::Client` fetches it once.
- `from_core` is called `from_connection`.
- SOAP moves to the shared transport now, not after an assessment.
- Dropping one client still only detaches it. Only dropping the last user of a connection logs out.

## 3. Evidence

**Measured on vCenter 8.0.3** (HTTP status of one read per API):

| State | Automation | VI JSON |
|---|---|---|
| No session | 401 | 500 |
| After `POST /api/session` | 200 | 200 |
| After `DELETE /api/session` | 401 | 500 |
| After `SessionManager.Login` | 200 | 200 |
| After `SessionManager.Logout` | 401 | 500 |

**Shown in throwaway experiments** (the code isn't in the repository):
- `ObjectRetriever`, perf's `registry()`, `CacheManager` and `Monitor` run unchanged without tokio. `TaskTracker` and perf fetches panic there, because they spawn.
- `SoapClient` works on `ureq` with our own cookie handling against `vcsim`, as vCenter and as ESXi. TLS to a real ESXi host is untested.
- `vim_rs::blocking` for all 2,243 methods has no measurable build cost. A generic form like `vc_auto`'s doubles the build time, so it was dropped.
- A std-only model of the `Connection`, `Outbox`, `Flow` and `try_join_bounded` APIs below compiles. On a shared session it sends one login and one logout, and a lost session can be replaced.
- `VimAny` isn't `Clone`, but survives a round trip through JSON (six kinds of value tried).

**Bugs in today's `TaskTracker`,** reproduced with a fake client:
1. Two callers wait for the same task: the first gets "TaskTracker channel closed".
2. `ModifyListView` returns the task as unresolved: the caller waits forever.
3. The caller drops `wait_any` while the task is being added: the loop never ends.

Also, any error in the loop, even a brief network failure, fails every waiter and loses the original error.

## 4. `vc_core`

```text
vc_auto  (bindings, vAPI errors)      vim_rs  (bindings, faults, SOAP, hub, perf)
              \                          /
               vc_core::Connection    origin, sessions, user agent
                         |
     Transport: ReqwestTransport, Outbox      BlockingTransport: UreqTransport
```

**Moves from `vc_auto::core`:** `Request`, `Response`, `Method`, `Limits`, `ApiRelease`, `check_origin`, the header checks and both HTTP adapters. Their tests move too, adapted to the new constructors and the `origin` parameter; the bytes they expect on the wire stay the same. **Stays in `vc_auto`:** `Call`, `Decoder`, `Execute`, `SansIo`, `Error` and the operation builder.

**Cargo features of `vc_core`:**

```toml
[features]
default = ["default-client"]
default-client = ["reqwest", "reqwest/default"]
reqwest = ["dep:reqwest", "dep:tokio"]      # tokio with rt-multi-thread, for the logout in drop
blocking = []
ureq = ["blocking", "dep:ureq", "ureq/rustls"]
```

`vim_rs` and `vc_auto` depend on it with `default-features = false` and forward their features of the same names (§9).

**Dependencies:** `miniserde` and `base64`, plus the optional ones above. Not `midiserde`: its derives and adapters aren't needed here.

### Transport

```rust
pub struct Request {
    pub method: Method,
    /// Encoded path and query, starting with `/`: `/api/…`, `/sdk/vim25/…` or `/sdk`.
    pub target: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: Option<Vec<u8>>,
}

#[derive(Clone, Copy, Debug)] #[non_exhaustive]          // implements Default
pub struct Limits {
    pub error_body: usize,           // default 64 KiB
    pub success_body: usize,         // default 64 MiB; usize::MAX means no limit
    pub timeout: Option<Duration>,   // whole exchange; None leaves it to the HTTP client
}

pub trait Transport: Send + Sync + 'static {
    fn send(&self, origin: &str, request: Request, limits: Limits)
        -> BoxFuture<'_, Result<Response, TransportError>>;

    /// Last chance to log out, from a destructor. `None`: could not be sent.
    fn send_on_drop(&self, origin: &str, request: Request, limits: Limits)
        -> Option<Result<Response, TransportError>> { None }
}

pub trait BlockingTransport: Send + Sync + 'static {
    fn send(&self, origin: &str, request: Request, limits: Limits)
        -> Result<Response, TransportError>;
}
```

Other crates create `Limits` with `Limits::default()` and then set fields. A struct literal doesn't compile there, so that we can add fields later.

**A transport only moves bytes.** Origin, credentials and user agent belong to `Connection`, which puts all headers on the request first. Each transport must:
- send to `origin` + `target`, without decoding or normalizing `target`
- use HTTPS and verify certificates by default
- not follow redirects, because they could carry the session to another host
- use no proxy for an `http://` origin (localhost only). `UreqTransport` switches it off per request. reqwest can only do that on its builder, so `ConnectionBuilder` does it for the default client, and it is the caller's job with `ReqwestTransport::new` and `from_client`
- not retry
- apply `limits.timeout` to the whole exchange, if set (`RequestBuilder::timeout` in reqwest, `timeout_global` per request in ureq)
- send the body whatever the method is, and an empty body for POST, PUT and PATCH without one
- return non-2xx answers as `Response`
- read the body into `Response::push` and stop when it returns `false`. We don't ask for compression. A client that has it switched on must pass decompressed bytes

| Type | Constructors | Notes |
|---|---|---|
| `ReqwestTransport` | `new(reqwest::ClientBuilder)`, `from_client(reqwest::Client)` | `new` disables redirects. With `from_client` that is the caller's job, and the documentation says so. Without a tokio runtime `send` returns `NoRuntime` |
| `UreqTransport` | `new(ureq::Agent)` | Sets no redirects and `http_status_as_error(false)` per request |
| `sans_io::Outbox` | `new()` | §6 |

`Response` gains `from_parts(status, headers, body, limits)` for custom transports. It cuts the body to the limits and marks it as truncated. `Request::add_api_release` and its URL encoding move along with `Request`, because an inherent `impl` must be in the same crate. `vim_rs` uses `success_body: usize::MAX`, as today, and `error_body: 1 MiB`, so that large faults still parse.

**Mixing doesn't compile:**

| Combination | Compiles |
|---|---|
| async transport, `vc_core::Connection`, `vim_rs::Client`, `vim_rs::mo` | yes |
| `BlockingTransport`, `vc_core::blocking::Connection`, `vim_rs::blocking::*` | yes |
| any mix of the two rows | no |

- `blocking::Connection` wraps a `Connection` around a private adapter whose futures are always ready.
- `vim_rs` and `vc_auto` reach the inner connection through `#[doc(hidden)]` items (see "For the client crates"). There is no `Deref`.
- Types can't stop blocking calls inside an `async fn`. The documentation points to `spawn_blocking`.

### Connection

```rust
#[derive(Clone)] pub struct Connection(/* Arc */);

impl Connection {
    /// `vc.example.com`, `vc.example.com:8443` or `https://vc.example.com`.
    pub fn builder(server: &str) -> ConnectionBuilder;
    /// Automation login. Does nothing if this connection already has a usable session.
    pub async fn login(&self, credentials: &Credentials) -> Result<(), Error>;
    pub async fn shares_session(&self) -> Result<bool, Error>;
    pub async fn close(&self) -> Result<(), Error>;
}

impl ConnectionBuilder {
    pub fn transport(self, transport: impl Transport) -> Self;
    pub fn insecure(self, insecure: bool) -> Self;                    // see below
    pub fn app_details(self, name: &str, version: &str) -> Self;
    /// `en`, `en_US` or `en-US`. Default: `en_US`. For both APIs.
    pub fn locale(self, locale: &str) -> Self;
    /// Never share a session, whatever the server can do. For testing the case before 8.0 U3.
    pub fn separate_sessions(self, separate: bool) -> Self;
    /// A session opened elsewhere. Never logged out by us.
    pub fn session(self, api: Api, id: &str) -> Self;
    pub fn build(self) -> Result<Connection, Error>;                  // no network traffic
}

pub struct Credentials(/* private; Debug prints no secrets */);
impl Credentials { pub fn password(user: impl Into<String>, password: impl Into<String>) -> Self; }

pub enum Api { Automation, Vim }
```

- `blocking::Connection` and its builder have the same methods without `async`, and take a `BlockingTransport`.
- **Server name:** without a scheme, `https://` is added. Then `check_origin` applies: no path, no user info, and `http` only for localhost.
- **`build`** without a transport uses the default one. If no feature provides one, it returns `Error::Argument`.
- **`insecure`** applies to the default transport. The async builder has it with the feature `default-client`, the blocking one with `ureq` (`TlsConfig::builder().disable_verification(true)`). Together with `transport` it gives `Error::Argument`.
- **User agent:** exactly today's format, `app/version (vim_rs/0.8.0; os; arch; rustc/…)`. The library name is the fixed text `vim_rs`, also for `vc_auto`, so that vCenter's session list doesn't change. The version is `vc_core`'s, which is the same (§2, row 1). `user_agent`, `get_executable_name` and the `RUSTC_VERSION` part of `build.rs` move to `vc_core`. `app_details` stays recommended in all examples, because vCenter shows it in its session list.
- **Locale:** see "Locale" below.
- **Passwords** are not kept after the login.
- **Room for SAML and OAuth:** `Credentials` is opaque, so new constructors don't break anything. Any extra state, such as a token, will live in the private session struct below.

**For the client crates.** These items are `pub` and `#[doc(hidden)]`. They are not public API and can change in any release. This is intended: a fix in one crate means a release of all four (§2, row 1). So `vim_rs` and `vc_auto` must depend on exactly their own version, `vc_core = "=0.8.0"`; otherwise Cargo could combine `vim_rs` 0.8.0 with `vc_core` 0.8.1:

```rust
impl Connection {
    pub async fn __attach(&self, api: Api, kind: SessionKind) -> Result<(), Error>;
    /// The locale, and whether the application set it.
    pub fn __locale(&self) -> (&str, bool);
    pub async fn __send(&self, api: Api, request: Request, limits: Limits)
        -> Result<(Response, SessionUse), TransportError>;
    /// Before a VIM login: a new, empty session, in every slot that held the old one.
    pub fn __start_session(&self, api: Api, kind: SessionKind) -> Result<(), Error>;
    /// After a successful VIM login.
    pub fn __set_logout(&self, api: Api, logout: Request, observer: Option<LogoutObserver>);
    /// The server has accepted this release.
    pub fn __note_release(&self, release: &str);
    /// The server said that this session isn't valid.
    pub fn __reject(&self, used: &SessionUse);
}
impl blocking::Connection { pub fn __inner(&self) -> &crate::Connection; }
pub mod __private { pub fn wait<F: Future>(future: F) -> F::Output; }

pub enum SessionKind { Header, SoapCookie }
pub type LogoutObserver = Arc<dyn Fn(LogoutEvent<'_>) + Send + Sync>;
pub enum LogoutEvent<'a> {
    Request(&'a Request),
    Response(&'a Response, Duration),
    Failed(&'a TransportError, Duration),
}
pub struct SessionUse(/* the session and the ID that the request carried */);
```

### Sessions

| Server | VIM | Automation (`/api`) | Sessions |
|---|---|---|---|
| vCenter 8.0 U3 and newer | JSON, SOAP | yes | one for JSON and Automation |
| vCenter 8.0 U1, U2 | JSON, SOAP | yes | one per API |
| vCenter 7.0 U2 to 8.0 | SOAP | yes | one per API |
| older vCenter | SOAP | no | VIM only |
| ESXi | SOAP | no | VIM only |

A SOAP session is always treated as separate, also on 8.0 U3. Sharing its cookie is untested.

**Inside `Connection`** (*internal*) there is one slot per API, each holding an `Arc<Session>`. Sharing means that both slots hold the same one:

```rust
struct Session {
    kind: SessionKind,                  // Header | SoapCookie
    id: RwLock<Option<String>>,         // std lock, never held across an await
    logout: Mutex<Option<Request>>,     // present only if we logged in
}
```

**Sending:** `__send` adds the slot's session and the user agent, sends, then reads a new ID from the response:
- **`Header`:** sent and received as `vmware-api-session-id`. Taken from any 2xx response, as today.
- **`SoapCookie`:** sent as `Cookie: vmware_soap_session=<value>`. Look at every `Set-Cookie` header, compare the name without case, take the value up to the first `;` and keep its quotes. The last one wins. An empty value clears the ID. Ignore other cookies.

**Releases.** The VI JSON specification lists every release in order, newest first (`servers[0].variables.release.enum`). `vim_build` writes that list to `vc_core/src/releases.rs`, so nobody maintains it by hand:

```rust
/// Generated. Every release the specification knows, newest first.
pub const RELEASES: &[&str] = &["9.1.0.0", "9.0.0.0", "8.0.3.1", "8.0.3.0", "8.0.2.0", /* … */ "7.0.0.0"];
```

- **Comparing** two releases means comparing their positions in this list. Version numbers are never parsed.
- **`vim_rs::API_RELEASE`** is the first entry. **`COMPATIBLE_API_RELEASES`** is the part down to 8.0.1.0, where VI JSON begins. Today's list is written by hand and lacks 8.0.3.1.
- The generator fails if the list is missing or empty, its first entry isn't `info.version`, or 8.0.3.0 or 8.0.1.0 isn't in it.

**Replacing a session** (`__start_session`):
- If both slots hold the same `Arc<Session>` and the new session is a `Header` one, both get it. The other slot also gets it if the server is known to share sessions and that slot has no session ID: a VIM client that lost its session is then served by `conn.login`, even if no Automation client was attached before. A `SoapCookie` session only ever goes into the VIM slot. A new login through either API then serves the clients of both.
- The new session has its own logout request. So a lost injected session can be followed by one that we own.
- There is one VIM slot. If it holds an active session of the other kind, JSON or SOAP, the result is `Error::Argument`: use a second connection for the other protocol.

**`shares_session`** answers in this order, and remembers the result:
1. **From a release the server has accepted.** `vim_rs` reports its release with `__note_release` after the first 2xx answer from a VI JSON path, normally `ServiceContent`. An answer to `hello` doesn't count. If that release is in the list at 8.0.3.0 or newer, the session is shared.
2. **Otherwise it asks.** An older release proves nothing, because the application may have chosen it. A release that isn't in the list can't be compared. So the connection sends one `hello` that offers the list from its newest entry down to 8.0.3.0. It goes to the transport directly, without a session: an expired one could cause a 401, which would wrongly count as "separate". On 8.0 U1 and U2 this can be a second `hello`, once per connection. We accept that.

A server newer than our list, such as a future 9.1.2.1, needs no update here: it picks an older release from the offer, as `hello` is meant to work.

| Answer to `hello` | Result |
|---|---|
| 200 with a release from the offer | shared |
| 200 with an empty release, or 4xx | separate (`hello` itself exists only since 8.0.2) |
| 5xx or a transport error | returned as an error and not remembered |

A single-API application never sends this request. With `separate_sessions(true)` the answer is always "separate", nothing is asked, and `__note_release` doesn't change it.

**`__attach(api, kind)`** runs when a client is created on a connection:
1. The slot has a session ID of this kind: done.
2. The new client uses `Header` (so not SOAP), the other slot has a `Header` session ID, and `shares_session()` is true: use the same session.
3. Otherwise: `Error::LoginRequired`. Nothing is sent, and the other client keeps working.

**Login:**

| Start | Login call | Logout call |
|---|---|---|
| `Connection::login` | `POST /api/session` with basic authentication | `DELETE /api/session` |
| `vim_rs::ClientBuilder` over JSON | `SessionManager.Login`, as today, with the connection's locale | `SessionManager.Logout` |
| `vim_rs::ClientBuilder` over SOAP | the same methods over SOAP | the same |

- **`Connection::login` calls `__attach(Api::Automation, Header)` first,** and logs in only on `LoginRequired`. After a VIM login on 8.0 U3 it therefore opens no second session.
- Store the logout request in the session only after the login succeeded.
- A failed login returns the server's error and leaves the other slot untouched.

**`close`:**
1. Take the logout request out of each session, so a second `close` sends nothing. Skip a session without an ID.
2. Put the ID on it, then clear the ID.
3. Send it.

All sessions are tried, and the first error is returned. Later calls go out without a session and get the server's error.

**Drop:** when the last clone of a connection goes away, remaining logout requests go to `send_on_drop` with `limits.timeout` set to 5 seconds:
- `ReqwestTransport`: `block_in_place` on a multi-thread runtime, as today. Otherwise it returns `None`.
- Blocking transports: send directly.
- On `None`, log today's warning, and don't call the logout observer. On `Some`, call it with `Request` and then with `Response` or `Failed`. Existing tests check that an unsent logout writes no `kind=logout` line.

**Idle timeout:** from 8.0 U3 the one session lives in vpxd, so a call to either API keeps it alive. Separate sessions time out independently: an application that only waits for VIM updates can lose its Automation session. Document this. (Source: the owner.)

**No renewal.** Collectors, filters and views end with their session, and nobody can tell which changes were missed. Renewing the separate Automation session would mean keeping the password in memory, for old servers only.

**A lost session is forgotten,** so that the application can log in again itself. The ID is cleared when the server rejects it:

| Answer | Who clears it |
|---|---|
| Automation: status 401, and `GET /api/session` with the same session answers 401 too | `__send` |
| VI JSON and SOAP: fault `NotAuthenticated` | `vim_rs`, with `__reject` |

- A 401 alone proves nothing. About 30 Automation operations, such as those for guest files and processes or for adding a host, also use it for a wrong password of that guest or host. Seen live on 8.0.3: a wrong guest login gives 401 with the message ID `com.vmware.vcenter.vm.guest.invalid_login`, and the session stays valid. So `__send` asks before it forgets a session. Any other answer, or none, keeps it.
- `__reject` clears the ID only if it is still the one the request carried. A late answer can't end a newer session.
- `conn.login` then finds no usable session and logs in. Existing `vc_auto` clients use the new session.
- For VIM, the application calls `vim_rs::Client::from_connection` again, with credentials if the server doesn't share sessions. On a shared session, `conn.login` alone is enough. Clients made before the loss then work again for one-off calls, because the session belongs to the connection. Hubs, trackers, caches and views have to be created again.

### Locale

The locale is set once, on `ConnectionBuilder` or `ClientBuilder`, and is `en_US` if the application sets none. The two APIs take it differently:

| API | Where | Form |
|---|---|---|
| VIM, JSON and SOAP | in the session: a parameter of `Login` | `en_US` |
| Automation | the header `Accept-Language` on every request, including `hello` and the login | `en-US` |

- **Input:** two letters, optionally `_` or `-` and two more. Upper and lower case are corrected. Anything else is `Error::Argument` from `build`.
- **VIM client on an Automation login:** VIM's `Login` is never called, so the VIM side keeps the server's default locale. If the application set a locale itself, `__attach` logs a warning. An application that needs its locale in VIM logs in through VIM first.
- **Never call `SessionManager.SetLocale`.** On vCenter 8.0.3 it cut the connection both times we tried it, and both APIs answered 503 for a while. It isn't needed: `Login` takes the locale.
- **An injected session** keeps the locale it has.
- **The server rejects the locale** (`InvalidLocale`): if the application set it, that is the error of `build`. If it is our default, `vim_rs` logs in once more without a locale. The default must never prevent a login.
- **Automation translates only in part.** Measured on 8.0.3 with Japanese, French, Spanish and German: lifecycle calls (`/esx/settings`, `/esx/hcl`, `/vcenter/lcm`) translate errors and normal answers. VM, datastore, content library, task, deployment, services and appliance calls stay English. The documentation must say so.
- **Where the translation is:** in the field `localized` of a `LocalizableMessage`. `default_message` is always English. `Display` of `vc_auto::Error` therefore prints `localized` if present, else `default_message`.
- **`Accept-Language`** is added by `__send` for `Api::Automation`, unless the request already has one.
- **A change from 0.7:** without a locale, the server's own default was used. The comment on `ClientBuilder::locale` promised "en".

### Using it

```rust
// Automation first
let conn = Connection::builder("vc.example.com")
    .app_details(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
    .build()?;
conn.login(&Credentials::password(user, password)).await?;
let auto = vc_auto::Client::from_connection(&conn).await?;
let vim = vim_rs::Client::from_connection(&conn).await?;      // Arc<Client>

// VIM first
let vim = ClientBuilder::new("vc.example.com").basic_authn(user, password).build().await?;
let auto = vc_auto::Client::from_connection(&vim.connection()).await?;

// Two sessions, before 8.0 U3. Logs in only if needed.
let vim = ClientBuilder::from_connection(&conn).basic_authn(user, password).build().await?;
```

- **`vim_rs::Client::from_connection(&conn)`** is `ClientBuilder::from_connection(&conn).build()`. Transport mode, API release and wire logging can be set on that builder. `http_client`, `http_transport`, `insecure`, `app_details` and `locale` belong to the connection there and give `Error::InvalidArgument`.
- **Without credentials,** `ClientBuilder::new` still builds a client that isn't logged in, as today. `from_connection` returns `LoginRequired`.
- **`Client::connection(&self) -> Connection`** returns a clone, for JSON and SOAP. It is a method of the `Client` struct, not of the `VimClient` trait. `vim_rs::blocking::Client` returns a `vc_core::blocking::Connection`.
- **`vc_auto::Client`** has `connection()` and `close()` too, in both forms.
- **`vc_auto`:** `Client::new(transport)`, `Auth` and `UreqClient` go away. `vc_auto::Client` and `vc_auto::blocking::Client` attach to a connection. `SansIo` stays. The crate was never published, so nobody outside this repository is affected.

### The `vim_rs` clients

- **`JsonClient`** builds a `Request` with target `/sdk/vim25/{release}/…` and calls `Connection::__send(Api::Vim, …)`. Its `reqwest` fields, session key and `Drop` go away.
- **`SoapClient`** does the same with target `/sdk`. `soap_send_raw` and the copy of it in `logout_session` become one call. The copy always sends `SOAPAction: urn:vim25/9.1.0.0`; the new one uses the client's release. The feature `reqwest/cookies` goes away.
- **Release negotiation** stays in `vim_rs`, sent through the connection. `Auto` reuses the release from its probe instead of sending `hello` twice. As today, any failure of the probe leads to SOAP.
- **Wire logging** keeps its lines and its deny list. The logout is sent by `vc_core`, which knows nothing about wire logging. So `vim_rs` passes an observer to `__set_logout`, and that writes today's `kind=logout` lines, for `close` and for drop. `wire_log.rs` takes `u16` and `TransportError` instead of reqwest types.
- **`vim.api_release()`** is what to pass to `vc_auto`'s `with_api_release` when an Automation response carries VIM data, such as `config_target`.

## 5. Errors

```rust
// vc_core
#[derive(Debug, Clone)] #[non_exhaustive]
pub enum Error {
    #[non_exhaustive] Argument { name: &'static str, reason: &'static str },
    Transport(TransportError),
    Http(HttpError),
    LoginRequired,
}

#[derive(Clone)] pub struct TransportError { /* kind, flag, Arc<dyn Error + Send + Sync> */ }
impl TransportError {
    pub fn new(kind: TransportErrorKind, may_have_been_sent: bool, source: impl Into<BoxError>) -> Self;
    pub fn kind(&self) -> TransportErrorKind;
    /// False only when the request certainly didn't reach the server.
    pub fn may_have_been_sent(&self) -> bool;
}
#[non_exhaustive]
pub enum TransportErrorKind { Dns, Connect, Tls, Timeout, Io, NoRuntime, Other }

#[derive(Clone)] pub struct HttpError { /* status, Arc<[u8]>, truncated */ }
impl HttpError {
    pub fn status(&self) -> u16;
    pub fn body(&self) -> &[u8];          // the first 64 KiB
    pub fn is_truncated(&self) -> bool;   // by us or by `Limits::error_body`
}

// vim_rs::core::client
#[derive(Debug, Clone, thiserror::Error)] #[non_exhaustive]
pub enum Error {
    MethodFault(Arc<MethodFault>),
    Transport(TransportError),            // replaces ReqwestError
    Http(HttpError),                      // new: non-2xx without a fault we can read
    LoginRequired,                        // new
    InvalidArgument(String),              // new
    ParseError(String),
    MissingOrInvalidSessionKey,
    InvalidObjectType(String, String),
    CannotNegotiateAPIRelease(Vec<String>),
}
```

- **`source()`** returns the original `reqwest` or `ureq` error. Its type isn't covered by our semver promise.
- **No secrets in `Display` and `Debug`.** Call `without_url()` on a `reqwest::Error` before storing it. Replace ureq's `BadUri`, `InvalidProxyUrl`, `RequireHttpsOnly` and `ConnectProxyFailed` by a fixed text, because they can contain a URL with credentials. `HttpError` prints the status and the body length, not the body.
- **Two limits:** `vim_rs` first looks for a fault in the whole `Response`, up to 1 MiB. Only if there is none does it create an `HttpError`, which keeps the first 64 KiB.
- **`From<vc_core::Error> for client::Error`** tries to read a `MethodFault` from an `HttpError` body first: as JSON, then, with the feature `xml`, as a SOAP fault with the functions in `xml/client.rs`. This only concerns `close` and other calls that `vc_core` makes itself.
- **SOAP:** a body with only a `<faultstring>` stays `ParseError`. A body without any SOAP fault becomes `Http`.
- **`hello`** with a non-2xx answer becomes `Http`.
- **Perf:** `is_fatal` in `perf/client.rs` ends with `_ => true`. Add `Error::Http(_) => false`, because these answers are `ParseError` today and don't end a fetch.
- **`vc_auto::Error`:** `Transport(BoxError)` becomes `Transport(TransportError)`. New are `LoginRequired`, and `Http(HttpError)` for a failed `hello` while attaching.
- **`is_not_authenticated()`** exists on `client::Error` and `core::error::Error` (fault `NotAuthenticated`) and on `vc_auto::Error` (status 401, which can also mean a wrong guest or host password).
- **`From<reqwest::Error>`** goes away.

**Mapping.** The first match wins. With `ureq`, convert an `io::Error` from reading the body with `ureq::Error::from` first; otherwise a timeout there looks like `Io`. reqwest doesn't tell TLS failures apart, so they are `Connect` there and `Tls` with ureq. The documentation says so.

| `reqwest` 0.13 | Kind | May have been sent |
|---|---|---|
| no tokio runtime | `NoRuntime` | no |
| `is_builder` | `Other` | no |
| `is_timeout` and `is_connect` | `Timeout` | no |
| `is_dns` | `Dns` | no |
| `is_connect`, including failed TLS handshakes | `Connect` | no |
| `is_timeout` | `Timeout` | yes |
| the rest | `Io` | yes |

| `ureq` 3 | Kind | May have been sent |
|---|---|---|
| `HostNotFound` | `Dns` | no |
| `ConnectionFailed`, `ConnectProxyFailed`, `Io` with `ConnectionRefused` | `Connect` | no |
| `Timeout(Resolve)`, `Timeout(Connect)` | `Timeout` | no |
| other `Timeout` | `Timeout` | yes |
| `BadUri`, `Http`, `InvalidProxyUrl`, `RequireHttpsOnly`, `TlsRequired`, `Pem` | `Other` | no |
| `Tls`, `Rustls` | `Tls` | yes, since it isn't certain |
| the rest | `Io` | yes |

## 6. One-off operations

An `async fn` that awaits only the client runs on any stack. Three ways to run it: `.await` with tokio, `vim_rs::blocking` with `ureq` (§7), or step by step:

```rust
let outbox = Outbox::new();                                 // a Transport
let mut flow = Flow::new(retriever.retrieve_objects::<VmInfo>(objects)   /* Vec<ObjectSpec> */);
let vms = loop {
    if let Some(result) = flow.step() { break result?; }
    for out in outbox.take_requests() {
        let answer = my_http(&out.origin, &out.request);
        outbox.reply(out.id, answer);
    }
};
```

```rust
// vc_core::sans_io
#[derive(Clone)] pub struct Outbox(/* Arc<Mutex<…>> */);    // implements Transport
impl Outbox {
    pub fn new() -> Self;
    pub fn take_requests(&self) -> Vec<Outgoing>;
    /// `false` if nobody waits for this reply any more.
    pub fn reply(&self, id: RequestId, reply: Result<Response, TransportError>) -> bool;
}
pub struct Outgoing { pub id: RequestId, pub origin: String, pub request: Request, pub limits: Limits }

pub struct Flow<'a, T>(/* BoxFuture<'a, T> */);
impl<'a, T> Flow<'a, T> {
    pub fn new(future: impl Future<Output = T> + Send + 'a) -> Self;
    /// Polls once with `Waker::noop()`. Panics with a clear message if called after `Some`.
    pub fn step(&mut self) -> Option<T>;
}
```

- Replies may come in any order. Dropping a flow cancels it and removes its requests that weren't taken yet.
- This is for FFI, simulators and custom event loops. It isn't the everyday API.

**Rules for our code:** a one-off operation awaits only the client, its own child futures and tokio's `sync` types. No timers, and no `spawn` outside the one helper for parallel requests (*internal*, `vim_rs/src/core/join.rs`):

```rust
/// At most `limit` futures run at once. Results keep the input order. The first `Err` drops the rest.
pub(crate) async fn try_join_bounded<T, E, F>(limit: usize, futures: impl IntoIterator<Item = F>)
    -> Result<Vec<T>, E>
where F: Future<Output = Result<T, E>> + Send + 'static, T: Send + 'static,
      E: From<client::Error> + Send + 'static;          // a task that panicked, as today
```

- **On a multi-thread tokio runtime** (feature `reqwest`, found with `Handle::try_current()`) it uses `JoinSet`, as today. The replies are then decoded on several threads. Decoding is most of the work for large replies, so running it on one thread would make perf fetches clearly slower.
- **Everywhere else** it polls the futures itself, on the caller's thread.

## 7. Blocking bindings

```rust
// vim_rs::blocking::mo, generated, and re-exported from vim_rs::blocking
#[derive(Clone)]
pub struct VirtualMachine { client: Client, mo_id: String }
impl VirtualMachine {
    pub fn new(client: &Client, mo_id: &str) -> Self;
    #[inline]
    pub fn name(&self) -> Result<String> {
        let pv_opt = self.client.fetch_property_raw("", "VirtualMachine", &self.mo_id, "name")?;
        /* the same decoding as in the async method */
    }
}
```

- **Generator:** `vim_build/src/rs_emitter/mo.rs` emits both kinds from the same code. Only the client type and `.await` differ, and the blocking methods use the request types of the async module. Same name (`r#type` included), parameters, result and documentation.
- **Where it blocks:** in the four calls of `blocking::Client` that the bindings use (`invoke`, `invoke_optional`, `invoke_void`, `fetch_property_raw`), and in the helpers below. They run the shared async code with `wait`, so login, faults, logging and paging exist once.
- **`wait`** polls the future and blocks the thread while it is pending, with a `Mutex` and a `Condvar`. `thread::park` could swallow a wake-up meant for the application. It is private to our crates, because it would also accept futures of the async client.
- **`#[inline]`** on every method, so that only methods in use are compiled into an application.

**By hand,** with the same names and signatures minus `async`:

| In `vim_rs::blocking` | Wraps |
|---|---|
| `Client`, `ClientBuilder` | `core::client`. The builder supports JSON, SOAP and Auto. It has `http_transport(impl BlockingTransport)`, `from_connection(&blocking::Connection)`, and with the feature `ureq` also `agent(ureq::Agent)` and `insecure` |
| `ObjectRetriever`, `CacheManager`, `Monitor`, `RootObjects`, `VsanObjectCatalog` | the types of the same name |
| `TaskTracker`, `Hub`, `HubPoller`, `TaskWatch` | §8 |
| `perf` | `PerfClient`, and `fetch` on the query builders, which are shared |

- **No async type may leak out.** These methods return or take one today, so their blocking versions use the blocking types: `RootObjects::client` and all its factory methods, the same on `VsanObjectCatalog`, `PerfClient::raw`, `PreparedQuery::client`, and the closures of `PerfBatch::group` and `typed_group`.
- **Parallel perf requests:** a blocking connection sends one request at a time, so `concurrency(n)` has no effect in `blocking::perf`. Document it.
- `blocking::Client` is cheap to clone, so there is no `Arc<Client>` in the blocking API.
- `vim_retrievable!` and `vim_updatable!` types work with both kinds of client as they are.
- **`insecure(true)`** on `ureq` is `TlsConfig::builder().disable_verification(true)`.
- `ureq` trusts Mozilla's certificates, not the system's. Document `root_certs` for a private vCenter CA.

## 8. The update hub

Waiting for updates never ends, and new work arrives while a long poll is open. That is why this part is a hand-written state machine.

**What users know from `TaskTracker` stays:** the first task starts the wait, further tasks join the same one, also while it is open, and the wait stops when the last task finishes. One thing changes: the view and filter stay for another 30 seconds, so that tasks run one after another don't recreate them each time.

### Public API

```rust
#[derive(Clone)] pub struct Hub(/* handle */);

impl Hub {
    pub fn builder(client: VimClientHandle) -> HubBuilder;
    pub async fn add_cache(&self, cache: Box<dyn Cache + Send + Sync>, objects: Vec<ObjectSpec>)
        -> Result<CacheId>;
    pub async fn add_container_cache(&self, cache: Box<dyn Cache + Send + Sync>,
        container: &ManagedObjectReference) -> Result<CacheId>;
    pub async fn remove_cache(&self, id: CacheId) -> Result<()>;
    /// Stops the hub and removes its objects from the server.
    pub async fn shutdown(&self);
    /// Returns when the hub has ended: `Ok` after a shutdown, else the reason.
    pub async fn ended(&self) -> Result<()>;
}

impl HubBuilder {
    /// Use this collector instead of creating one.
    pub fn property_collector(self, collector: PropertyCollector) -> Self;
    pub fn max_wait(self, seconds: i32) -> Self;                          // default 10; not for `poller`
    pub fn idle_cleanup(self, after: Duration) -> Self;                   // default 30 s
    pub fn give_up_after(self, outage: Duration) -> Self;                 // default 5 min
    /// Only for `vcsim`, which doesn't notice new filters during a wait or repeat lost updates.
    pub fn for_vcsim(self, enabled: bool) -> Self;                        // default false
    pub fn spawn(self) -> Result<Hub>;            // feature reqwest: one tokio task
    pub fn poller(self) -> Result<HubPoller>;     // any stack: the caller drives it
}

/// Has no `Hub` handle. All work goes through `&mut self`, so it can't deadlock on itself.
impl HubPoller {
    pub async fn add_cache(&mut self, cache: Box<dyn Cache + Send + Sync>, objects: Vec<ObjectSpec>)
        -> Result<CacheId>;
    pub async fn add_container_cache(&mut self, cache: Box<dyn Cache + Send + Sync>,
        container: &ManagedObjectReference) -> Result<CacheId>;
    pub async fn remove_cache(&mut self, id: CacheId) -> Result<()>;
    /// Starts watching a task. `poll` completes the watch.
    pub async fn watch(&mut self, task: ManagedObjectReference) -> Result<TaskWatch>;
    /// Sends what is due, then waits for updates at most `max_wait`.
    /// An error means that the hub has ended.
    pub async fn poll(&mut self, max_wait: Duration) -> Result<Polled>;
    /// Cancels an open wait, removes the hub's objects from the server, and ends.
    pub async fn shutdown(self) -> Result<()>;
}
#[non_exhaustive]
pub struct Polled {
    /// Nothing to do before this time. `None`: poll again at once, or, if the hub is empty, whenever you add work.
    pub not_before: Option<Instant>,
    /// No caches, no tasks and nothing left to clean up.
    pub idle: bool,
}
impl TaskWatch {                                                          // dropping it stops the watch
    pub fn take(&mut self) -> Option<Result<Option<VimAny>>>;             // `None`: not finished yet
}
```

- **`blocking::Hub` and `blocking::HubPoller`** have the same methods without `async`. In place of `spawn` the builder has `run_in_threads()`.
- **A missing `ViewManager`** is an error of `spawn`, `run_in_threads` and `poller`, not of the first call.
- **Reading a cache:** keep an `Arc<RwLock<ObjectCache<T>>>` and hand the hub a `ReadWriteCacheProxy`, which exists today.
- **`HubPoller` has no timer,** because it must run without a runtime. During a retry pause, `poll` returns at once with `not_before`, and the caller sleeps in its own way. `blocking::HubPoller::poll` sleeps itself, at most `max_wait`. Only the blocking type also has `wait_task(&mut self, task) -> Result<Option<VimAny>>`, which watches one task and polls until it ends.
- **`add_cache`, `add_container_cache`, `remove_cache` and `watch` on a `HubPoller` never wait out a retry pause.** They send their calls at once and return a transport error or a 502, 503 or 504 to the caller. Only `poll` and the background runners retry (rule 6).
- **`max_wait` of `poll`** applies to that one call. It is rounded up to whole seconds and capped at `i32::MAX`. Zero makes the server answer after one check.
- **Dropping the last `Hub` handle** ends the hub, but never blocks and never sends a request itself. It only closes the command channel. A handle inside a `TaskTracker` counts. The cleanup on the server is best effort:

| Runner | After the last handle is dropped |
|---|---|
| `spawn` | the task cleans up in the background, unless the runtime stops first |
| `run_in_threads` | the hub thread cleans up and ends. Nobody joins it |
| `poller` | has no handles. Dropping the `HubPoller` cleans up nothing |

- **To be sure of the cleanup,** call `shutdown` and let it return. What is left over disappears with the session.
- **The runner holds the client,** so the connection isn't dropped, and doesn't log out, before the runner has ended.

**A supplied collector:**
- The hub never destroys it, only the filters and views it created on it.
- Nobody else may wait on it: updates go to whoever asks first, and a cancel hits every wait.
- Updates for filters the hub doesn't know are logged and dropped.
- The session's default collector is allowed under the same rules.

**Several hubs** on one session are safe, because each has its own collector. One is cheaper.

### `TaskTracker` on the hub

- `new(client)`, `wait_any`, `wait` and `shutdown` keep their signatures. `new` creates a private hub on the first wait. `with_hub(&hub)` is new and shares one.
- `shutdown` on a tracker with a shared hub fails that tracker's waiters and leaves the hub running.
- `CacheManager` and `Monitor` stay for applications that drive their own loop.
- `blocking::TaskTracker` uses `run_in_threads()`.

### Shutdown while calls are open

A shutdown can arrive while the hub waits for the server. Then:

1. **Everyone waiting is told at once.** All `wait_any` calls and open commands get "shutdown requested", before any cleanup. Task results that arrive later are dropped. The tasks themselves continue in vCenter.
2. **No new work starts.** A pending retry is cancelled.
3. **An open short call is allowed to finish.** Its answer may contain the ID of a new filter or view, which has to be removed. Aborting it would leave that object behind. `CancelWait` doesn't queue behind it (rule 1).
4. **The open `Wait` is cancelled** with `CancelWait`. The server ignores that while it calculates an update, so the wait may instead return updates, which are dropped, or run to its end, at most `max_wait` seconds.
5. **Cleanup:** destroy the filters, the views and the hub's own collector. Errors are logged and don't fail the shutdown.
6. **`shutdown` returns** and `ended` reports `Ok`.

| Runner | During steps 3 to 5 |
|---|---|
| `spawn` | Other requests go out while the wait is open. The whole shutdown takes at most `max_wait` + 10 seconds. Then open calls are dropped, with a warning |
| `run_in_threads` | The same, from the hub thread. A call that still hangs after the limit is left to its thread, because `ureq` can't abort it |
| `HubPoller`, async or sans-I/O | Drop the open `poll` future and call `shutdown`. Its first step hands out `CancelWait` while the `Wait` is still unanswered. It has no timer: it ends when the application has answered both, with replies or with errors |
| `HubPoller`, blocking | No wait can be open, because `poll` has returned. The cleanup starts at once |

- **Giving up on `shutdown`:** dropping its future doesn't stop the shutdown.
- **Dropping a `poll` future** in the middle loses nothing. Open calls live in the `HubPoller`, and the next `poll` continues with them.
- **`close` on the connection during a wait:** the hub ends with the "not authenticated" error (rule 7). So shut the hub down first, then close.
- **A second `shutdown`** waits for the first one.

### The core (*internal*)

```rust
struct HubCore { /* no I/O, no clock, no locks */ }
impl HubCore {
    fn command(&mut self, command: Command);
    fn next_call(&mut self, now: Instant) -> Option<(CallId, HubCall)>;
    fn reply(&mut self, id: CallId, now: Instant, reply: Result<HubValue, client::Error>);
    fn deadline(&self) -> Option<Instant>;
}
enum Command {
    AddCache { cache: Box<dyn Cache + Send + Sync>, target: CacheTarget, done: Done<CacheId> },
    RemoveCache { id: CacheId, done: Done<()> },
    WatchTask { task: ManagedObjectReference, done: Done<Option<VimAny>> },
    Shutdown,
}
enum HubCall {
    CreateCollector, DestroyCollector, CancelWait,
    CreateContainerView { container: ManagedObjectReference, kind: String },
    CreateListView, DestroyView(ManagedObjectReference),
    ModifyListView { view: ManagedObjectReference, add: Vec<ManagedObjectReference>, remove: Vec<ManagedObjectReference> },
    CreateFilter(PropertyFilterSpec), DestroyFilter(ManagedObjectReference),
    Wait { version: String, max_wait_seconds: i32 },
}
enum HubValue { None, Object(ManagedObjectReference), Unresolved(Vec<ManagedObjectReference>), Updates(Option<UpdateSet>) }
```

The hub thread and the pollers use `Instant::now()`. Only `HubCore` takes the time as a parameter.

`Done<T>` is a `tokio::sync::oneshot::Sender<Result<T>>`. It needs no runtime and tells the core when the receiver is gone. Tests make later times with `t0 + Duration`; no fake clock type is needed.

**Rules.** Each needs a test on `HubCore`:

1. **Calls:** at most one `Wait` and one other call are open at a time. `CancelWait` is the exception: it goes out at once. `Wait` asks for at most 256 object updates.
2. **Idle:** without caches and tasks no new `Wait` starts. After `idle_cleanup` the hub destroys its views, filters and own collector. New work before that reuses them.
3. **New filter during a wait:** the wait stays open. vCenter and ESXi deliver the new objects in it. With `for_vcsim`, send `CancelWait` after `CreateFilter` returns, and the next `Wait` has no version. `vcsim` then sends only the objects of the new filter, so this is no resync. After an outage, replace the collector, because `vcsim` sends lost updates only to a new one.
4. **Truncated updates:** apply them, then send the next `Wait` at once with the new version.
5. **Tasks:**
   - All tasks share one list view and one filter.
   - Several callers can wait for the same task, and all get the result. `VimAny` isn't `Clone`: make a copy through JSON for each further waiter, and give the original to the first. If a copy fails, only that waiter gets an error (`ErrorKind::Internal`). A failed task's error is cloned.
   - A task is finished in state `success` or `error`, as today. It leaves the cache and the view at once, because results can be large.
   - `ModifyListView` returns it as unresolved, or it leaves the view unfinished: its waiters get `ErrorKind::TaskNotFound`.
   - A `ManagedObjectNotFound` fault from `ModifyListView` can mean a dead task or a dead view. Look at `extra_fields_["obj"]`: the view leads to rule 9, a task of this call to `TaskNotFound` for it, and the other tasks are sent again. Without `obj`, send the tasks again one by one, and one that fails alone is `TaskNotFound`. Nothing of a failed call was added.
   - All waiters of a task are gone: stop watching it. The task itself continues in vCenter.
6. **Outage:** a transport error or HTTP 502, 503 or 504 is retried after 1, 2, 4, 8, 16 and then every 30 seconds. Waiters stay. After `give_up_after` without any successful call, the hub ends with the last error.
7. **Lost session:** `is_not_authenticated()` ends the hub at once with that error.
8. **Resync:** on `InvalidCollectorVersion`, or `RequestCanceled` that the hub didn't cause by shutting down:
   - Call `begin_resync` on every cache, and wait with version `""`.
   - The server sends all current objects, but no "leave" for deleted ones. After the first reply that isn't truncated, call `end_resync`, which removes the objects that didn't come back.
   - A watched task that didn't come back is `TaskNotFound`.
   - **Only judge what was there:** a cache or task counts as missing only if its `CreateFilter` or `ModifyListView` was answered before the resync `Wait` was sent. Later ones may not be in that snapshot, and simply stay.
9. **Lost server objects:** `ManagedObjectNotFound` for the hub's collector, view or filter: create them all again, then resync. For a supplied collector the hub ends with the error.
10. **Other faults:** on `Wait`, the hub ends with the fault. On another call, only the command that caused it fails.
11. **End:** after an error, every waiter and open command gets a clone of the error. `core::error::Error` becomes `Clone` for this (order A1). A shutdown follows "Shutdown while calls are open", and each cleanup call is tried once.
12. **A cache fails:** if `process_update` or `end_resync` returns an error, that cache may have missed updates. The hub logs it, calls the cache's `on_error`, and removes the cache. The other caches and tasks continue.

**`Cache` gets three methods** with empty defaults, so existing implementations compile: `begin_resync(&mut self)`, `end_resync(&mut self) -> Result<()>` and `on_error(&mut self, error: &Error)`. `ObjectCache` implements them, and `end_resync` reports removed objects through `on_remove`. `ReadWriteCacheProxy` forwards them. `Monitor` keeps its behavior.

**`TaskNotFound` doesn't say whether the task succeeded.** vCenter keeps finished tasks only for a short time, about 15 to 30 minutes (source: the owner). The documentation of `wait_any` must say: wait soon after starting the task. For the same reason `give_up_after` should stay well below 15 minutes.

### Runners (*internal*)

A runner owns its `HubCore`, so the core needs no lock. Handles only send commands through a channel. A cache listener may therefore call the hub, but must not wait for the answer.

| Runner | Structure |
|---|---|
| `spawn` | One task with `select!` over the command channel, the open wait, the open call and `deadline()`. Needs tokio's `rt` and `time` |
| `run_in_threads` | The hub thread owns the core, makes the short calls, and reads one `std::sync::mpsc` channel with `recv_timeout`. A second thread only makes `Wait` calls and reports back through the same channel |
| `poll` | On the caller's side: all due calls first, then one `Wait` of at most `max_wait`, in whole seconds, rounded up |

### Automation tasks: later

vpxd's Automation tasks are probably ordinary VIM tasks, but other services, such as the content library or lifecycle management, probably handle theirs differently, out of the PropertyCollector's reach. Nothing in this design depends on it. Applications poll `Cis.Tasks_get`, as the `vm_lifecycle` sample does.

## 9. Version 0.8.0 and migration

**What changes for users of `vim_rs` 0.7:**

| Change | What to do |
|---|---|
| `Error::ReqwestError` is now `Error::Transport` | use `kind()`, or downcast `source()` |
| `client::Error` is `#[non_exhaustive]` | add a `_` arm |
| A non-2xx answer without a readable fault is `Error::Http`, not `ParseError` | use `status()` |
| `From<reqwest::Error>` is gone | custom `VimClient`s use `TransportError::new` |
| With `default-features = false`, `ClientBuilder::new` takes only the server | enable `reqwest`, call `.http_client(client)` |
| SOAP no longer needs `cookie_store(true)` on your own `reqwest::Client`, and `xml` no longer enables reqwest's `cookies` | remove the call |
| Without a locale, messages come in English (`en_US`), not in the server's default language | call `locale` for another language |
| `COMPATIBLE_API_RELEASES` is a slice, `&[&str]`, not an array | remove an array type if you wrote one |
| Three cache methods, `core::error::Error: Clone`, a new `ErrorKind`, the 30-second cleanup | nothing |

`ClientBuilder` has one `new(server)` in every build. `http_client` needs the feature `reqwest`, `insecure` needs `default-client`. New: `http_transport(impl vc_core::Transport)`. The name `transport` is taken by `TransportMode`. `vim_rs` re-exports the crate as `vim_rs::vc_core`, because `client::Transport` already is another type.

**Features,** with the same names in all three crates. `vim_rs` and `vc_auto` forward to `vc_core`:

| Feature | Brings |
|---|---|
| `default-client` (default) | `reqwest` plus reqwest's default TLS. The connection can create its own client |
| `reqwest` | `ReqwestTransport` without choosing TLS, `Hub::spawn`, tokio's `rt-multi-thread` and `time` |
| `blocking` | `vim_rs::blocking`, `vc_auto::blocking`, `run_in_threads` |
| `ureq` | `blocking` plus `UreqTransport` with rustls |
| none | `Outbox`, your own `Transport`, `poller` |

- `xml`, `perf` and `defaults` work with each of them.
- `vim_rs` always depends on tokio with `sync` and `macros`. `tokio::select!` and `try_join!` need no runtime.
- `TaskTracker::new` without the feature `reqwest`: `wait_any` returns an error that points to `poller` and `vim_rs::blocking`.

**Publishing order:** `midiserde` 0.2.0 (published), `vim_macros`, `vc_core`, `vim_rs`, `vc_auto`.

**Before the release:**

- MCP server: build the API database again.

## 10. Work orders

One order, one review, one local commit, with all tests passing. Start the next order only from a committed state. Every order adds its entry to `CHANGELOG.md` under "Unreleased", and rustdoc for whatever it makes public. "Checks" are the commands that must succeed. Don't edit generated files by hand; run `vim_build`.

**Where to run cargo:** the repository root is not a workspace. Run every command in the crate's own folder, for example `cd vim_rs && cargo test`. `vim_build` uses paths relative to its own folder until B1 fixes that, so run it only there: `cd vim_build && cargo run`.

**Order:** A1, A2 and B1 are independent. Then B1 → B2, B1 → C1 → C2 → C3, C1 → D1, A1 + C1 → E1, E1 + C2 → E2. C3 also needs A2, and F1 needs B2 and C1. G1 comes last. 0.8.0 ships when all are done. A1 and A2 can ship earlier as 0.7.1.

**Not part of this plan, but due before 0.8.0:** regenerating the VI JSON bindings from the 9.1.2.0 spec. It adds fields to structs such as `VirtualMachineConfigSpec`, so it can't go into 0.7.1.

### A1. Fix the three `TaskTracker` bugs
- **Files:** `vim_rs/src/core/tasks.rs`, `core/error.rs`, `tests/task_tracker_integration.rs`, `tests/support/mock_vim_client.rs`.
- **Do:**
  - Keep a list of senders per task ID. Deliver to several waiters as in §8, rule 5.
  - Read the list that `modify_list_view` returns. If it contains the task, fail all its waiters with the new `ErrorKind::TaskNotFound`.
  - In each round of the loop, drop tasks whose senders are all closed (`oneshot::Sender::is_closed`), and remove them from the view.
  - Make `core::error::Error` `Clone` by keeping its `ErrorSource` in an `Arc`. Its public methods don't change. Applications need this too, when several consumers each want the error. A clone is cheap and shares the source.
  - Keep the original error when the loop fails, and give each waiter a clone.
- **Done when:** each of the three bugs has a test that fails before the fix and passes after it. A two-waiter test covers success with a value and a failed task.
- **Checks:** `cargo test`, also with `--features xml`.

### A2. Perf without `spawn`
- **Files:** `vim_rs/src/core/join.rs` (new), `perf/client.rs` (one `JoinSet`), `perf/engine.rs` (two), `benches/perf_fetch.rs` (new, with `required-features = ["perf"]`).
- **Do:** add `try_join_bounded` of §6, with tests for order, limit and first error on both paths. Use it in the three places. A fatal error is `Err` and stops the rest; other errors stay inside `Ok`, as today.
- **Measure:** a benchmark with canned replies, a large payload and the default concurrency of 4, before and after, on the same machine. On a multi-thread runtime it must stay within 10%, since the code there is the same as today. Also record the time on one thread, for the documentation. Put the medians in the commit message.
- **Done when:** the perf tests pass, and one test runs a perf fetch without a tokio runtime.
- **Checks:** `cargo test --features perf,perf-chrono,perf-polars` and `--features perf,xml`.

### B1. The new `vc_core`
- **Files:** `vim_build/src/generator.rs` for `releases.rs`, `vim_build/src/main.rs` (paths from `env!("CARGO_MANIFEST_DIR")`), `cargo-deny.yml` and `vim-rs-tests.yml` in `.github/workflows/`, and replace the contents of `vc_core/`. Look through the old crate first and list anything worth keeping in the review. Set `rust-version = "1.86"`, as in `vim_rs`.
- **Do:** §4 "Transport", "Connection" and "Sessions", the `vc_core` part of §5, and `sans_io` of §6. Copy code and tests from `vc_auto/src/core`.
- **Done when** tests with a fake transport cover:
  - every row of the `shares_session` table; no `hello` after an accepted 8.0.3.1; a `hello` after 8.0.2.0 and after a release that isn't in the list
  - shared session: one login, one logout, also after a second `close` and a drop
  - separate sessions: `LoginRequired` leaves the first one usable, and `close` logs out both
  - an injected session is never logged out, but one that replaces it is
  - VIM first, then `conn.login` on a sharing server: no second login
  - a new login on a shared session serves the clients of both APIs
  - JSON and SOAP on one connection: `Error::Argument`
  - `hello` for sharing carries no session
  - a failed login; a new login after a 401; a late rejection of an old session that leaves the new one alone; the cookie rules; ID updates from a response header
  - `Accept-Language` on Automation requests only, and the accepted and rejected forms of a locale
  - `Outbox`: replies out of order, and a dropped flow
  - both mapping tables, for the cases a local listener can produce
  - `Debug` and `Display` show no password, session ID or URL
- **Also:** compile-fail tests for the table of §4, built like `vim_rs/tests/perf_scope_fail.rs`.
- **Checks:** `cargo test` in `vc_core` with no features, `reqwest`, `ureq`, and all. Also `cargo run` in `vim_build`: `releases.rs` comes from the generator, and a second run changes nothing.

### B2. `vc_auto` on `vc_core`
- **Files:** `vc_auto/src/core/*`, `src/lib.rs`, `tests/clients.rs`, `examples/`, `vc_sweep/src/{main,probe}.rs`, and in `examples/snippets/src`: `tagging`, `content_library`, `library_item`, `vm_lifecycle`, `config_target`.
- **Do:** the changes for `vc_auto` in §4 and §5. The generated `src/api` doesn't change.
- **Done when:** the wire bytes in the existing tests are unchanged, except that the login no longer carries `api_release` (adapt those tests). `localhost_ignores_http_proxy` runs through `Connection::builder`. All listed programs compile.
- **Also:** the real repository URL in `vc_auto/Cargo.toml`.
- **Owner:** runs one snippet per client live.

### C1. `vim_rs` JSON on `Connection`
- **Files:** `vim_rs/src/core/{client,wire_log,error}.rs`, `perf/client.rs` (`is_fatal`), `lib.rs`, `Cargo.toml`, `tls_rustls_only/`, `README.md`, `CHANGELOG.md`.
- **Also build:** `examples/` (`snippets`, `perf-catalog`) and `mcp/evals/scaffold`, which use `vim_rs` by path. Add the new feature combinations to `cargo-deny.yml` and `vim-rs-tests.yml`.
- **Do:** `JsonClient`, `ClientBuilder`, `from_connection`, errors and features as in §4, §5 and §9. `SoapClient` moves too, because keeping it on `reqwest` until D1 would need a second HTTP client and error mapping.
- **Done when:** existing tests pass with only the changes of §9, including those that check the `kind=logout` lines after `close` and drop. New tests with a fake transport cover: negotiation; login with the default and a given locale; `InvalidLocale` for the default and for a given locale; an HTML 503 as `Http`; both orders of attaching; a new session after `NotAuthenticated`; logout on drop on a multi-thread runtime, and the warning on a `current_thread` one.
- **Checks:** the CI matrix, plus `--no-default-features` and `--no-default-features --features reqwest`. `tls_rustls_only` builds.

### C2. The blocking bindings
- **Files:** `vim_build/src/rs_emitter/mo.rs`, `vim_build/src/generator.rs`, `vim_rs/src/blocking/`, a new snippet.
- **Do:** §7 without `perf`, `TaskTracker` and `Hub`.
- **Done when:** a test counts the same methods in `mo` and `blocking::mo`. Compile-fail tests reject an async client in `blocking` and the reverse. A test reads a property and runs `ObjectRetriever` through a fake `BlockingTransport` without a runtime.
- **Checks:** `cargo tree --no-default-features --features ureq` lists no `reqwest` or `hyper`, and with `-e features` no tokio `rt`. Record `cargo build` times before and after.

### C3. Blocking perf
- **Files:** `vim_rs/src/blocking/perf.rs`.
- **Do:** wrap `PerfClient`. The query builders are generic over the client, with the async one as default, so only `fetch` exists twice. The blocking managed objects count as entity kinds too. Never hand out the inner async client.
- **Done when:** the canned-reply test of A2 also passes in its blocking form.

### D1. SOAP on `Transport`
- **Files:** `vim_rs/src/xml/client.rs`, `core/client.rs` (`Soap` and `Auto`), `Cargo.toml`.
- **Do:** SOAP over `ureq`. `SoapClient` on `Connection` is part of C1 already, with tests for the cookie, logout and `Auto` after a 404.
- **Done when:** the SOAP tests pass. New tests cover the cookie on later calls, a cookie change, logout, and `Auto` falling back after a 404 and after a transport error. A `ureq` snippet runs against `vcsim -esx`.
- **Found on the way:** SOAP wraps a fault inside of data in a `LocalizedMethodFault`, where the JSON API and the bindings have a plain `MethodFault` (104 fields). `xml/de.rs` unwraps it. Such faults in *requests* are still sent unwrapped; that concerns a few calls, such as `HttpNfcLease.abort`.
- **ureq's own cookies:** if anything in the build enables ureq's feature `cookies`, an agent shared by two connections mixes up their sessions. Documented; each client has its own agent by default.
- **Owner:** live check 3.

### E1. `HubCore` and the poller
- **Files:** `vim_rs/src/core/hub/`, `core/pc_cache.rs` (resync methods).
- **Do:** §8 except `spawn`, `run_in_threads` and `TaskTracker`.
- **Differences from §8, found while building it:**
  - *Early updates:* with a wait and `CreateFilter` open together, the server can send a new filter's objects before we know its ID. They are kept until `CreateFilter` is answered. Dropping them would lose the cache's first state.
  - *Task leaves the view:* it isn't reported as `TaskNotFound` at once, but added again. A deleted task is unresolved then. The update can also be from before the task was watched a second time.
  - *Old collector:* the reply to a wait on a replaced collector is ignored.
  - *Lost list view:* a new view and filter, without a resync. The other caches aren't affected.
  - *Lost answers:* after an outage the wait repeats the same version, and the server sends those updates again, as the API documents. A truncated version works only once, so the hub does a resync then. `vcsim` can't resend.
  - *Filter calls and tasks being added* are tied to their collector and their watch. An answer that belongs to an earlier one is ignored.
  - *Lost answer while adding tasks:* the server may have added them. They are added again and then read, see the next point.
  - *Watching a task again:* the server compares the state of our version with the current one, so it doesn't repeat what it has told us. Taking a task out of the view and adding it again between two waits sends nothing (seen on 8.0.3; `vcsim` does send it). So the hub reads such a task once directly. If it is still running, the next change comes as an update.
  - *`HubPoller::watch`* fails if the hub can't watch. What concerns the task, like `TaskNotFound`, comes from the `TaskWatch`.
  - *Endless restarts:* after 16 cancelled waits or lost collectors without a good answer in between, the hub ends with the error.
  - *`HubCall`* names the collector and view, and `ModifyListView` is split into one call that adds and one that removes. `next_call` has a parameter that says whether a wait can start.
  - `HubBuilder::new(client)` creates the builder. `Hub::builder` can follow with `Hub` in E2, and so do `max_wait`, `spawn` and `run_in_threads`.
  - `blocking::hub::HubPoller` is part of this order already.
- **Done when:** each of the 12 rules has a test on `HubCore`, and the poller runs on `Outbox` without a runtime, including `not_before` during a retry pause. Tests cover a shutdown that arrives during an open `Wait`, during an open `CreateFilter`, and during a retry pause. One test drops a `poll` future in the middle and continues.

### E2. Runners and `TaskTracker`
- **Files:** `core/hub/`, `core/tasks.rs`, `blocking/`.
- **Additions from the needs of vtui.** That application uses `CacheManager` and `Monitor` over tokio today, and moves to the hub after 0.8.0. A prototype showed that `HubPoller` fits it better than `Hub::spawn`, because its tables remember rows by their position in the cache.
  - *Change signal,* `Hub::changes`: one signal per batch of updates, so that a user interface redraws once and not once per object. In the background nobody sees that `poll` returned.
  - *Status,* `Hub::status`: working, retrying since a given time, or ended with an error. So an application can show that its data may be out of date.
  - *List caches:* `add_list_cache`, as `CacheManager` has.
  - *Timeout:* each request gets 2 minutes, and a wait its `max_wait` in addition (`VimClient::with_timeout`). The margin is large because the first state of a large inventory can take a while. Without one, a connection that goes silent hangs the wait, and `give_up_after` never starts.
  - *Not needed:* progress in `TaskWatch`. An `ObjectCache` over `Task` objects shows it, with `info.progress`.
- **Differences from §8:**
  - `Hub::wait_task` is public. `HubBuilder::max_wait` takes a `Duration`, like `poll`.
  - The handle sends a shutdown when the last one is dropped, instead of closing the channel.
  - `TaskTracker::shutdown` returns when the cleanup is done. Before, it only started it.
  - In threads, a short call that hangs delays a shutdown until its timeout, because the hub thread makes these calls itself.
  - Checked on vCenter 8.0.3, over JSON and SOAP, on both runners: the cancel ends an open wait within about 50 ms.
- **Done when:** the tests of A1 pass on the new implementation. Tests cover: a task added during an open wait on both runners; shutdown during an open wait, also when the server ignores the cancel; a network failure that ends before `give_up_after`; two trackers on one hub; a supplied collector that survives the shutdown; dropping the last handle returns at once, on both runners, and cleans up afterwards.
- **Owner:** live check 4, and the tracker over JSON and SOAP.

### F1. Both APIs on one connection
- **Files:** a new snippet in async and blocking form, `README.md`.
- **Done when:** the snippets read one VM through both APIs, attaching in both orders.
- **Done as** `both_apis` and `blocking_both_apis`. They count their own sessions through `SessionManager.sessionList`, and log in a second time after closing the first connection.
- **Owner:** on 8.0.3, the session list shows one session, and none after `close`. Before 8.0 U3, when a server is available: two sessions, both closed.

### G1. Documentation
- **Files:** `README.md`, `vim_rs/README.md`, `vc_auto/README.md`, `vc_core/README.md`, `docs/MIGRATION_0.7_TO_0.8.md` (new), `vim_rs/docs/REPOSITORY.md`, `CLAUDE.md`, `CHANGELOG.md`.
- **Do:**
  - Repository README: what each crate is for, and how to choose between `reqwest`, `ureq` and your own I/O.
  - `vim_rs`: blocking use, shared connections, the update hub, and the new features.
  - `vc_auto`: login, a first call, blocking use, and the supported vCenter versions.
  - `vc_core`: short. Point to the other two, and describe custom transports.
  - Migration guide: from the table in §9, with code before and after.
  - `REPOSITORY.md` and `CLAUDE.md`: the new crates, their commands and features.
- **Done as** `readme_tests`, a crate that compiles the Rust blocks of the four READMEs and of the migration guide.
- **Done when:** the code in all four READMEs compiles in a test. `vim_rs` has `doctest = false` because of the size of the generated docs, so its README needs a small doc-test crate next to it. Every public item of §4 to §8 has rustdoc. `cargo doc` gives no warnings about broken links in hand-written code.

## 11. Live checks for the owner

None of them blocks the start of an order. The last column says what happens if the answer differs.

| # | Needed by | Check | If it differs |
|---|---|---|---|
| 1 | A1 | `ModifyListView` with the ID of an expired task: is it returned as unresolved, or a fault? | A fault `ManagedObjectNotFound` for the task also becomes `TaskNotFound`. Handle both from the start |
| 2 | C1 | `_typeName` in the 500 answer without a session, and with an expired one, over JSON and SOAP. Expected: `NotAuthenticated` | Add the other type, such as `InvalidSession` or `SessionNotFound`, to `is_not_authenticated` |
| 3 | D1 | `ureq` against a real ESXi host: TLS, login with the default locale `en_US` (vCenter 8.0.3 accepts it), one retrieval, logout | A TLS provider or cipher setting in the `ureq` builder |
| 4 | E2 | A hub and an application's `CacheManager` on one session, on vCenter and ESXi. Both get all updates | Use the default collector through `property_collector` |
| 5 | F1 | A server before 8.0 U3, and 9.x. Does 9.x answer `hello` with a release if the offer holds nothing newer than 8.0.3.0? That stands for a server newer than our list | Only the `shares_session` rules |
