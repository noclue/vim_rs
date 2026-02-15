# vCenter API Proxy Test Implementation

This crate contains handcrafted proxy implementations for the vCenter API that demonstrate the patterns and structures specified in `PROXY_GENERATION_PLAN.md`.

## Overview

The proxy implementation provides:

- **Clean, minimal API**: Async methods with strongly typed parameters and return values
- **Proper error handling**: Uses `ApiError<ErrorBase>` for vAPI error family responses  
- **HTTP client abstraction**: Generic over `HttpClient` trait for flexibility
- **Path templating**: URL construction with proper percent-encoding
- **Request serialization**: JSON body and query parameter handling
- **Response deserialization**: Typed response parsing with error handling

## Architecture

### Proxy Structure

```rust
pub struct Roles<C: HttpClient> {
    client: C,
}

impl<C: HttpClient> Roles<C> {
    pub async fn create(&self, spec: &CreateSpec) -> Result<String, ApiError<ErrorBase>> {
        // Implementation follows PROXY_GENERATION_PLAN.md patterns
    }
}
```

### Key Design Patterns

1. **Generic HTTP Client**: Uses `HttpClient` trait for testability and flexibility
2. **Typed Parameters**: All inputs use generated model types (e.g., `CreateSpec`)
3. **Error Family Mapping**: Maps to appropriate vAPI or OAuth2 error types
4. **Request Construction**: Follows OpenAPI specification exactly
5. **Response Processing**: Delegates to client extension methods

## Example Usage

### Basic Role Creation

```rust
use vc_auto_test::proxies::vcenter::authorization::roles::Roles;
use vc_auto::bindings::vcenter::authorization::roles::CreateSpec;
use indexmap::IndexMap;

// Create the proxy with your HTTP client
let roles = Roles::new(your_http_client);

// Prepare role specification
let spec = CreateSpec {
    name: "CustomRole".to_string(),
    description: "A custom role for specific operations".to_string(),
    privileges: vec!["VirtualMachine.Interact.PowerOn".to_string()],
    additional_properties_: IndexMap::new(),
};

// Create the role
let role_id = roles.create(&spec).await?;
println!("Created role with ID: {}", role_id);
```

### Error Handling

The proxy properly handles different error conditions:

```rust
match roles.create(&spec).await {
    Ok(role_id) => {
        println!("Created role: {}", role_id);
    }
    Err(ApiError::RemoteApiError(remote_error)) => {
        match remote_error.parsed_error {
            Some(ErrorBase::AlreadyExists(_)) => {
                println!("Role already exists");
            }
            Some(ErrorBase::InvalidArgument(_)) => {
                println!("Invalid role specification");
            }
            Some(ErrorBase::Unauthorized(_)) => {
                println!("Insufficient privileges");
            }
            _ => {
                println!("Other API error: status {}", remote_error.status);
            }
        }
    }
    Err(ApiError::ClientError(client_error)) => {
        println!("Client error: {}", client_error);
    }
}
```

## API Mapping

This implementation covers the vCenter Authorization Roles API:

### POST /vcenter/authorization/roles

- **Operation ID**: `Vcenter.Authorization.Roles_create`
- **Method**: `Roles::create`
- **Request Body**: `CreateSpec`
- **Success Response**: `String` (role ID)
- **Error Family**: vAPI (`ErrorBase`)

#### Request Structure

```json
{
    "name": "string",
    "description": "string", 
    "privileges": ["string"]
}
```

#### Success Response (201)

```json
"role-12345"
```

#### Error Responses

- **400 Bad Request**: `AlreadyExists` or `InvalidArgument`
- **401 Unauthorized**: `Unauthenticated`
- **403 Forbidden**: `Unauthorized`
- **500 Internal Server Error**: `InternalServerError`

## Helper Functions

The implementation includes utility functions for common proxy operations:

### Path Encoding

```rust
use vc_auto_test::proxies::helpers::encode_path_segment;

let encoded = encode_path_segment("vm-123"); // "vm%2D123"
```

### Query Parameter Serialization

```rust
use vc_auto_test::proxies::helpers::serialize_query_params;
use std::collections::HashMap;

let mut params = HashMap::new();
params.insert("filter".to_string(), vec!["active".to_string()]);
let query_pairs = serialize_query_params(&params);
```

## Testing

The implementation includes comprehensive tests:

```bash
cargo test
```

### Test Coverage

- ✅ Successful role creation
- ✅ Error response handling (AlreadyExists)
- ✅ Request structure validation
- ✅ Helper function behavior
- ✅ Serialization/deserialization

### Mock Client

Tests use a `MockHttpClient` that allows pre-configured responses:

```rust
let mut client = MockHttpClient::new("https://vcenter.example.com".to_string());
client.add_response("/vcenter/authorization/roles", mock_response);
let roles = Roles::new(client);
```

## Running the Demo

A complete example is available:

```bash
cargo run --example roles_proxy_demo
```

This demonstrates:
- Proxy instantiation
- Request preparation
- API call execution
- Response handling
- Error scenarios

## Integration with vc_auto

The proxy uses generated types from the `vc_auto` crate:

- **Request Types**: `vc_auto::bindings::vcenter::authorization::roles::CreateSpec`
- **Error Types**: `vc_auto::bindings::vapi::std::errors::ErrorBase`
- **HTTP Client**: `vc_auto::core::client::{HttpClient, HttpClientExt}`
- **Error Handling**: `vc_auto::core::errors::ApiError`

## Future Enhancements

This handcrafted implementation serves as a template for generated proxies. Future improvements may include:

- Support for additional operations (list, get, update, delete)
- Query parameter handling for filtering and pagination
- Path parameter templating for resource-specific operations
- Multipart form data support
- Streaming response handling
- Request/response middleware hooks

## Compliance

This implementation follows the specifications in `PROXY_GENERATION_PLAN.md`:

- ✅ Module hierarchy matches OpenAPI tags
- ✅ Method names derived from operation IDs
- ✅ Proper error family mapping
- ✅ Request/response type mapping
- ✅ HTTP client abstraction
- ✅ Path and query parameter handling
- ✅ JSON content negotiation
- ✅ Comprehensive error handling