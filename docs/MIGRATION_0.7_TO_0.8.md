# Migration guide: vim_rs 0.7 → 0.8

Most applications only need to change the version number. You have work to do if you match on `client::Error`, bring your own `reqwest::Client`, or rely on the server's default language.

New in 0.8, and optional: [blocking bindings](../vim_rs/README.md#without-async), [sans I/O](../vim_rs/README.md#sans-io), the [update hub](../vim_rs/README.md#update-hub), and [one connection](../vim_rs/README.md#one-connection-for-both-apis) for `vim_rs` and `vc_auto`.

| If you … | Go to |
|---|---|
| match on `client::Error` | [Errors](#errors) |
| use `default-features = false` or your own `reqwest::Client` | [Your own HTTP client](#your-own-http-client) |
| show the server's messages to users | [Language](#language) |
| reach vCenter through a redirect | [Redirects](#redirects) |
| use `TaskTracker` | [TaskTracker](#tasktracker) |
| implement `VimClient` or `Cache` yourself, or use `COMPATIBLE_API_RELEASES` | [Smaller changes](#smaller-changes) |

## Errors

`Error::ReqwestError` is now `Error::Transport`, because the HTTP library no longer has to be reqwest. An HTTP error without a vSphere fault in it, such as the 503 page of a proxy, is `Error::Http`. Such answers were `ParseError` before.

```rust,ignore
// 0.7
match error {
    Error::ReqwestError(e) if e.is_timeout() => retry(),
    Error::MethodFault(fault) => report(&fault),
    Error::ParseError(text) => log(&text),
    // …
}
```

```rust
// 0.8
use vim_rs::core::client::Error;
use vim_rs::vc_core::TransportErrorKind;

match error {
    Error::Transport(e) if e.kind() == TransportErrorKind::Timeout => println!("timeout"),
    Error::Http(e) if e.status() == 503 => println!("try again later"),
    Error::MethodFault(fault) => println!("{:?}", fault.type_),
    Error::ParseError(text) => println!("{text}"),
    other => println!("{other}"), // required now: the enum can grow
}
```

- `e.may_have_been_sent()` tells whether the call may have run on the server. If it returns `false`, repeating the call is safe.
- To get the `reqwest::Error`, downcast `std::error::Error::source(&e)`. Its type can change with any release.
- `From<reqwest::Error>` for `client::Error` is gone.
- Use `error.is_not_authenticated()` to recognize a lost session.

## Your own HTTP client

`ClientBuilder::new` takes only the server, whatever the features are. Enable `reqwest` and pass your client separately:

```toml
# 0.7
vim_rs = { version = "0.7", default-features = false }

# 0.8
vim_rs = { version = "0.8", default-features = false, features = ["reqwest"] }
```

```rust,ignore
// 0.7
let client = ClientBuilder::new("vcenter.example.com", http)
```

```rust
// 0.8
use vim_rs::core::ClientBuilder;

let http = reqwest::Client::builder().build()?;
let client = ClientBuilder::new("vcenter.example.com")
    .http_client(http)
    .basic_authn("administrator@vsphere.local", "password")
    .build()
    .await?;
```

- With default features nothing changes: `ClientBuilder::new(server)` stays as it is.
- Without the feature `reqwest`, `TaskTracker` can't start its background task, and waiting for a task returns an error. `vim_rs::blocking::TaskTracker` works without it.
- SOAP needs no cookie store any more: remove `cookie_store(true)`. The feature `xml` no longer enables reqwest's `cookies` feature, so the call may not even compile now.

## Language

Without a locale, messages now come in English. Before, the server used its own default language. For another one:

```rust
let client = vim_rs::core::ClientBuilder::new("vcenter.example.com")
    .locale("de_DE")
    .basic_authn("administrator@vsphere.local", "password")
    .build()
    .await?;
```

A locale must look like `de`, `de_DE` or `de-DE`.

## Redirects

The client no longer follows HTTP redirects, because they could carry the session to another host. Use the final host name in `ClientBuilder::new`. A `reqwest::Client` of your own keeps its redirect policy.

## TaskTracker

Your code compiles unchanged. What behaves differently:

- `shutdown` returns when the cleanup on the server is done, not when it starts.
- The tracker uses a PropertyCollector of its own, and keeps its objects on the server for 30 seconds after the last task.
- Network outages of up to 5 minutes no longer fail a wait. Use your own timeout if you want to give up earlier.
- A task that the server doesn't know fails with `ErrorKind::TaskNotFound`. Before, the wait never returned.
- When the tracker fails, you get the original error instead of `Internal` with "TaskTracker loop terminated."

## Smaller changes

- **`COMPATIBLE_API_RELEASES`** is a slice, `&[&str]`. Remove an array type if you wrote one.
- **Your own `VimClient`:** there is a new method, `with_timeout`, with a default. Without it the hub can't limit the time of its requests. Create errors with `TransportError::new`.
- **Your own `Cache` or `ObjectCacheListener`:** new methods with empty defaults. Only the update hub calls them.
- **Faults over SOAP** now carry the server's text in `extra_fields_["faultstring"]`, as they do over JSON.
- **`vim_rs::perf`** treats subtypes of a fault like the fault itself. For example, `PasswordExpired` now ends a fetch, as `InvalidLogin` does.
- **Logs:** at level `trace`, 0.7 wrote the login request with the password to the log. If you kept such logs, delete them and change the password.

The full list is in the [changelog](../CHANGELOG.md).
