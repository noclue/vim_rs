# vSphere Automation API client for Rust

`vc_auto` is a type-safe client, async, [blocking](#without-async) or [sans I/O](#sans-io), for the vSphere Automation API, the REST API below `/api` on a vCenter Server. It covers what the older VIM API doesn't have, such as tags, content libraries and the lifecycle management of hosts and clusters.

For inventory, live state, events and performance use [`vim_rs`](https://crates.io/crates/vim_rs), the client for the VIM API. The two can share [one connection](#together-with-vim_rs).

```toml
vc_auto = "0.8"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## First call

```rust
use vc_auto::api::cis::tagging::Category;
use vc_auto::{Client, Connection, Credentials};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let conn = Connection::builder("vcenter.example.com")
        .app_details(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
        .insecure(true) // self-signed certificates
        .build()?; // sends nothing yet
    conn.login(&Credentials::password("administrator@vsphere.local", "password")).await?;

    let client = Client::from_connection(&conn).await?;
    let categories = Category::new(&client);
    for id in categories.list().await? {
        println!("{}", categories.get(&id).await?.name);
    }

    client.close().await?; // logs out
    Ok(())
}
```

`.app_details` names your application in vCenter's list of sessions.

## Finding an operation

The modules follow the paths of the API: `/api/vcenter/vm` is `api::vcenter::Vm`, and `/api/cis/tagging/category` is `api::cis::tagging::Category`. Required values are arguments of `new`, optional ones are fields:

```rust
use vc_auto::api::vcenter::{vm, Vm};

let vms = Vm::new(&auto)
    .list(&vm::ListOptions {
        names: vec!["router1".to_string()],
        ..Default::default()
    })
    .await?;
for vm in vms {
    println!("{} is {}", vm.name, vm.vm); // for example `vm-42`, the same ID as in the VIM API
}
```

## Errors

```rust
use vc_auto::api::vcenter::Vm;
use vc_auto::ErrorType;

match Vm::new(&auto).get("vm-42").await {
    Ok(vm) => println!("{}", vm.name),
    Err(e) if e.error_type() == Some(&ErrorType::NotFound) => println!("no such VM"),
    Err(e) if e.is_not_authenticated() => println!("log in again"),
    Err(e) => return Err(e.into()),
}
```

- After a lost session, call `conn.login` again. Existing clients then use the new session.
- Sessions aren't renewed for you.
- `Error::Transport` means that there was no usable answer. Its `may_have_been_sent()` tells whether the operation may have run anyway.

## Without async

With the feature `ureq`, `vc_auto::blocking` has the same operations without `async` and without a runtime:

```toml
vc_auto = { version = "0.8", default-features = false, features = ["ureq"] }
```

```rust
use vc_auto::api::cis::tagging::Category;
use vc_auto::blocking::{Client, Connection};
use vc_auto::Credentials;

let conn = Connection::builder("vcenter.example.com").build()?;
conn.login(&Credentials::password("administrator@vsphere.local", "password"))?;
let client = Client::from_connection(&conn)?;
println!("{} categories", Category::new(&client).list()?.len());
client.close()?;
```

Don't use it inside an `async fn`: it blocks the thread.

## Sans I/O

`vc_auto` also works without any HTTP library, for example in simulators or plugins: it puts its requests into an `Outbox`, and your code sends them. How that works is in the [`vc_core` README](https://github.com/noclue/vim_rs/blob/main/vc_core/README.md#no-http-stack-at-all), and [`sans_io_both_apis.rs`](https://github.com/noclue/vim_rs/blob/main/examples/snippets/src/sans_io_both_apis.rs) is a complete program.

## Together with `vim_rs`

```rust
use vc_auto::{Connection, Credentials};

let conn = Connection::builder("vcenter.example.com").build()?;
let credentials = Credentials::password("administrator@vsphere.local", "password");
conn.login(&credentials).await?;

let auto = vc_auto::Client::from_connection(&conn).await?;
let vim = vim_rs::core::ClientBuilder::from_connection(&conn)
    .basic_authn("administrator@vsphere.local", "password") // used only before 8.0 U3
    .build()
    .await?;

auto.close().await?; // logs out both
```

From vCenter 8.0 U3 both APIs use one session. Older servers need one for each, and the code above then logs in twice.

## Supported servers

- **vCenter 7.0 U2 and newer** have this API. ESXi doesn't.
- The bindings are generated from the **9.1.2.0** specification. An operation that your server doesn't have yet fails with an HTTP error, usually 404.
- Tested live on vCenter 8.0.3.
- A few operations need the API release that your code understands, for example those of `EnvironmentBrowser`. Set it with `Client::with_api_release`. See [`config_target.rs`](https://github.com/noclue/vim_rs/blob/main/examples/snippets/src/config_target.rs).

## Features

| Feature | Default | Provides |
|---|---|---|
| `default-client` | on | reqwest with its default TLS |
| `reqwest` | on | `ReqwestTransport` for your own `reqwest::Client`, without choosing a TLS library |
| `ureq` | off | `vc_auto::blocking` with [ureq](https://docs.rs/ureq) and rustls |
| `blocking` | off | `vc_auto::blocking` for an HTTP stack of your own |

How to write your own transport is in the [`vc_core` README](https://github.com/noclue/vim_rs/blob/main/vc_core/README.md).

## Examples

The programs [`tagging`, `content_library`, `library_item`, `config_target`, `vm_lifecycle` and `both_apis`](https://github.com/noclue/vim_rs/blob/main/examples/README.md) use this crate.

## Working on this crate

`src/api` is generated. Don't edit it by hand. Change the generator in `vc_auto_build`, then run it and commit the result:

```bash
cd vc_auto_build
cargo run --release -- --spec data/vcenter.json --out ../vc_auto
```

## License

Apache-2.0
