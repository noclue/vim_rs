# vc_core

The connection that the vSphere clients [`vim_rs`](https://crates.io/crates/vim_rs) (VIM API) and `vc_auto` (Automation API) share: server, HTTP stack and sessions. You rarely need it directly.

- **One connection for both APIs.** From vCenter 8.0 U3 they also share one session.
- **Your choice of HTTP stack.** Async with reqwest, blocking with ureq, or your own.
- **Async and blocking don't mix.** The wrong combination doesn't compile.

## Async, with reqwest

```rust,no_run
use vc_core::{Connection, Credentials};

# async fn run() -> Result<(), vc_core::Error> {
let conn = Connection::builder("vc.example.com")
    .app_details(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
    .build()?;
conn.login(&Credentials::password("user", "password")).await?;
// Attach clients to `conn` here.
conn.close().await?;
# Ok(())
# }
```

## Blocking, with ureq

```toml
vc_core = { version = "0.8", default-features = false, features = ["ureq"] }
```

```rust,no_run
use vc_core::{blocking::Connection, Credentials};

# fn run() -> Result<(), vc_core::Error> {
let conn = Connection::builder("vc.example.com").build()?;
conn.login(&Credentials::password("user", "password"))?;
conn.close()?;
# Ok(())
# }
```

## Your own HTTP stack

Implement `Transport` or `BlockingTransport`. If your code can do neither, for example behind an FFI, `sans_io::Outbox` hands you the requests and takes the answers.

## Features

| Feature | Provides |
|---|---|
| `default-client` (on by default) | reqwest with its default TLS |
| `reqwest` | `ReqwestTransport`, without choosing a TLS library |
| `ureq` | `blocking::Connection` and `UreqTransport` |
| `blocking` | `blocking::Connection` for your own `BlockingTransport` |

## License

Apache-2.0
