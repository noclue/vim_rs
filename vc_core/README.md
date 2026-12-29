# vc_core

The connection that the vSphere clients [`vim_rs`](https://crates.io/crates/vim_rs) (VIM API) and [`vc_auto`](https://crates.io/crates/vc_auto) (Automation API) share: server, HTTP stack and sessions.

**You rarely need this crate directly.** Both clients re-export it, as `vim_rs::vc_core` and `vc_auto::vc_core`. Read on if you want to bring your own HTTP stack.

- **One connection for both APIs.** From vCenter 8.0 U3 they also share one session.
- **Your choice of HTTP stack.** Async with reqwest, blocking with ureq, or your own.
- **Async and blocking don't mix.** The wrong combination doesn't compile.

```rust
use vc_core::{Connection, Credentials};

let conn = Connection::builder("vc.example.com")
    .app_details(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
    .build()?; // sends nothing yet
conn.login(&Credentials::password("user", "password")).await?;
// Attach clients to `conn` here.
conn.close().await?; // logs out, for all of them
```

`vc_core::blocking::Connection` is the same without `async`.

## Your own HTTP stack

Implement `Transport`, or `BlockingTransport` for `vc_core::blocking`. A transport only moves bytes: session, credentials and user agent are already on the request. The [documentation of `Transport`](https://docs.rs/vc_core/latest/vc_core/trait.Transport.html) lists what it must do. The most important points: don't follow redirects, don't retry, and return HTTP errors as a `Response`.

This one prints each request and leaves the work to another transport:

```rust
use vc_core::{BoxFuture, Connection, Limits, Request, ReqwestTransport, Response, Transport, TransportError};

struct Print<T>(T);

impl<T: Transport> Transport for Print<T> {
    fn send(
        &self,
        origin: &str,
        request: Request,
        limits: Limits,
    ) -> BoxFuture<'_, Result<Response, TransportError>> {
        println!("{:?} {origin}{}", request.method, request.target);
        self.0.send(origin, request, limits)
    }
}

let http = ReqwestTransport::from_client(reqwest::Client::new());
let conn = Connection::builder("vc.example.com").transport(Print(http)).build()?;
```

## No HTTP stack at all

If your code can't implement either trait, for example in a simulator or behind an FFI, `sans_io::Outbox` hands you the requests and takes the answers. `sans_io::Flow` runs an operation step by step, without a runtime:

```rust
use vc_core::sans_io::{Flow, Outbox};
use vc_core::{Connection, Credentials, Response};

let outbox = Outbox::new();
let conn = Connection::builder("vc.example.com").transport(outbox.clone()).build()?;
let credentials = Credentials::password("user", "password");
let mut flow = Flow::new(conn.login(&credentials));
loop {
    if let Some(result) = flow.step() {
        result?;
        break;
    }
    for out in outbox.take_requests() {
        // Send `out.request` to `out.origin` here.
        let body = br#""session-id""#.to_vec();
        outbox.reply(out.id, Ok(Response::from_parts(201, vec![], body, out.limits)));
    }
}
```

A complete program is [`sans_io_both_apis.rs`](https://github.com/noclue/vim_rs/blob/main/examples/snippets/src/sans_io_both_apis.rs).

## Features

| Feature | Provides |
|---|---|
| `default-client` (on by default) | reqwest with its default TLS |
| `reqwest` | `ReqwestTransport`, without choosing a TLS library |
| `ureq` | `blocking::Connection` and `UreqTransport` |
| `blocking` | `blocking::Connection` for your own `BlockingTransport` |

`vim_rs` and `vc_auto` have features of the same names, so set them there.

## License

Apache-2.0
