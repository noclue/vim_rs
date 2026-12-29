# Client architecture

A small public `Client` facade, crate-private transport implementations (`JsonClient` and `SoapClient`), optional SOAP when the `xml` feature is enabled, and generated code against `VimClient`. Neither transport type is public API.

---

## 1. Public `Client` (facade)

| Method | Role |
|--------|------|
| `service_content()` | Root `ServiceContent` (managers, root folder, etc.). |
| `api_release()` | Negotiated / effective API release string. |
| `fetch_property<T>(obj, property)` | Typed property read, over JSON and SOAP. |
| `connection()` | The `vc_core::Connection`, to attach a client for the Automation API. |
| `from_connection(&conn)` | A client on a connection that already exists. |
| `close()` | Logs out, for every client on the connection. |

`ClientBuilder::build()` returns `Arc<Client>` for all transport modes.

`transport()` is a method of `VimClient`. With an `Arc<Client>`, use `VimClient::transport(&*client)`.

`vim_rs::blocking::Client` has the same methods without `async`. It contains the async client over a transport that blocks, so there is only one implementation.

---

## 2. Crate-private transport types

### `JsonClient`

VI JSON API: release negotiation, JSON calls and faults. Built only from `ClientBuilder::build` (or the JSON branch of **Auto**).

### `SoapClient`

Defined under the crate-private `xml::client` module. SOAP to `/sdk`, built only from `ClientBuilder::build` with `TransportMode::Soap` or **Auto** (when the `xml` feature is enabled).

### `vc_core::Connection`

Both send through a connection, which owns the HTTP stack, the user agent and the sessions. `Client::connection` returns it, and `ClientBuilder::from_connection` starts with one that already exists.

---

## 3. `VimClient` and `fetch_property_raw`

Generated `mo::*` types hold `Arc<dyn VimClient>`. They call:

- `invoke` / `invoke_optional` / `invoke_void`
- **`fetch_property_raw(svc, mo_type, mo_id, property)`** → `Option<Bytes>` (wire payload)
- then `unmarshal(self.transport(), &bytes)`.

The name **`fetch_property_raw`** avoids clashing with the public facade method **`fetch_property`**, which is **typed** and uses `fetch_property_raw("", type, id, prop)` + `unmarshal` internally.

The public `Client` **also** implements `VimClient` by delegating to its `inner: Arc<dyn VimClient>`, so `Arc<Client>` coerces cleanly where `Arc<dyn VimClient>` is required.

---

## 4. `ClientBuilder`

- Configures address, TLS, user-agent, credentials, locale, API releases, and **transport** (`TransportMode`: Json / Soap / Auto with `xml`).
- **`build().await` → `Result<Arc<Client>>`** for all modes (Soap/Auto require feature `xml`).

---

## 5. Close and logout

Call **`client.close().await`** to end the vSphere session. `close` is non-consuming and idempotent: live `Arc` clones of the handle are fine; a second `close` is `Ok` and does not send another Logout.

The session belongs to the connection, so `close` ends it for every client on it, also those for the Automation API. If `close` was never called, dropping the last clone of the connection logs out.

That fallback runs only on a **multi-thread** Tokio runtime (with the reqwest transport). On a `current_thread` runtime (or with no Tokio handle), Drop **warns** and does not panic. Call `close` at shutdown.

A clone of the connection that you keep, or a second client on it, keeps the session alive when a client is dropped.

Stop PropertyCollector waiters (`Monitor::cancel_wait`, `TaskTracker::shutdown`, `Hub::shutdown`) and `CacheManager::destroy().await` **before** `close`.

---

## 6. Helpers (`ObjectRetriever`, `RootObjects`, …)

They take **`Arc<Client>`** (the facade). SOAP/JSON both work wherever the underlying `VimClient` and `unmarshal` paths support the operation.

---

## 7. SOAP limitations

The crate-private SOAP client still rejects non-empty **`svc`** on invoke / raw property fetch for paths that assume auxiliary JSON services (PBM, VSAN, …). Those remain **vCenter JSON**-oriented until mapped explicitly for SOAP.
