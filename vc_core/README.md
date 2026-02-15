# vc_core

Core HTTP transport and session management for VMware vCenter APIs. Powers vim_rs and vc_auto with unified connectivity.

## Quick Start

```rust
use vc_core::ClientBuilder;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a client with basic authentication
    let client = ClientBuilder::new("vcenter.example.com")
        .basic_auth("administrator@vsphere.local", "secure_password")
        .build()
        .await?;

    println!("Connected to: {}", client.server());
    println!("API Release: {}", client.api_release());
    println!("User Agent: {}", client.user_agent());

    Ok(())
}
```

## Common Configurations

### Basic Connection

```rust
let client = ClientBuilder::new("vcenter.example.com")
    .basic_auth("admin@vsphere.local", "password")
    .build()
    .await?;
```

### Production Setup

```rust
let client = ClientBuilder::new("vcenter.example.com")
    .basic_auth("service_account@vsphere.local", "secure_password")
    .compatible_api_releases(vec!["8.0.3.0", "8.0.2.0"]),
    .app_details("MyService", "1.0.0")
    .build()
    .await?;
```


### Development Setup

```rust
let client = ClientBuilder::new("vcenter-dev.example.com")
    .basic_auth("admin@vsphere.local", "dev_password")
    .insecure(true)  // Allow self-signed certificates
    .build()
    .await?;
```

### Custom HTTP Client

```rust
use reqwest::Client;
use std::time::Duration;

let http_client = Client::builder()
    .timeout(Duration::from_secs(30))
    .pool_max_idle_per_host(10)
    .build()?;

let client = ClientBuilder::new("vcenter.example.com")
    .http_client(http_client)
    .basic_auth("admin@vsphere.local", "password")
    .build()
    .await?;
```

## Core Purpose & Architecture

`vc_core` manages the fundamental aspects of vCenter connectivity:

- **API Release Negotiation**: Automatically negotiates compatible API versions
- **Shared Connectivity**: Single HTTP client instance shared across all API interactions
- **Authentication & Session Management**: Handles login, session tokens, and logout
- **Transport Abstraction**: Unified `Transport` trait for both VIM and Automation APIs

### Key Benefits

- **Single Connection**: One HTTP client serves both VIM and Automation APIs
- **Shared Authentication**: Login once, use everywhere across the ecosystem
- **Resource Optimization**: Connection pooling and keep-alive shared between APIs
- **Consistent Behavior**: Unified error handling and logging across APIs

### Design Philosophy

- **Single Client**: One `CoreClient` instance can serve both VIM and Automation APIs
- **No Buffering**: Support streaming responses to handle large payloads efficiently
- **Extensible**: Per-API state stored via typed extensions
- **Async-First**: Built on `tokio` with proper async initialization patterns
- **Header Preservation**: Full access to HTTP headers for REST API requirements

## Dependencies

- `reqwest`: HTTP client
- `tokio`: Async runtime
- `serde`: Serialization
- `dashmap`: Thread-safe hash map for extensions
- `futures-core`: Stream traits
- `thiserror`: Error handling
- `bytes`: Byte handling utilities

## MSRV

Minimum Supported Rust Version: 1.70.0

## License

Apache 2.0
