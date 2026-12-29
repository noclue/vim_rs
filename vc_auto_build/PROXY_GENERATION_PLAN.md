# Proxy Generation: Design and Implementation Plan

## Goals and Scope
- Generate Rust proxy interfaces for OpenAPI operations per tag.
- Expose async methods that:
  - Serialize parameters (path, query, header, body) correctly.
  - Execute requests via a shared HTTP client with authentication.
  - Deserialize success and error responses into generated model types.
- Integrate tightly with the already generated data model (`vc_auto` crate).
- Enforce stability and determinism of generated code.

## Generated Artifacts
- One proxy struct per OpenAPI tag within hierarchical modules:
  - Tag: `Appliance.LocalAccounts.Policy` → `appliance::local_accounts::Policy`
- One method per operation grouped into the matching proxy struct:
  - `operationId`: `Appliance.LocalAccounts.Policy_get` → `Policy::get`
- Required method signatures:
  - Async
  - Strongly typed parameters and return values
  - Parametrized error type `ApiError<E>` for vapi or oauth2 error families

## Module and Naming Rules
- Module naming: split tags by ".", convert to snake_case modules; last component becomes struct in PascalCase.
- Method naming: strip `<Tag>_` prefix from `operationId`, keep the suffix, convert to lower_snake_case (e.g., `get`, `create_vm`, `list`, `delete`).
- Type mapping:
  - Path parameters: always required; primitive or stringly typed IDs.
  - Query parameters:
    - Required vs optional per `required` flag.
    - Support arrays and simple structs if `style: form` and `explode: true`.
  - Header parameters: treated similarly to query; avoid auth headers (delegated to client).
  - Request body: resolve schema to generated struct type or primitive type; support `application/json` minimally; reserve hooks for multipart.
  - Success response: use the first 2xx entry; if 204, return `()`.
  - Error response: map to `ApiError<E>` with `E` chosen from vapi or oauth2 families.

## HTTP Client Integration with vc_core

Generated proxies will use the concrete `vc_core::CoreClient` type through a crate-private `AutoTransport` trait. This approach provides clean URL formatting abstraction while keeping the implementation details in the `vc_auto` crate.

### AutoTransport Trait Design
```rust
// In vc_auto::core module - crate private
pub(crate) trait AutoTransport {
    fn auto_request(&self, method: reqwest::Method, path: &str) -> vc_core::HttpRequestBuilder;
    
    /// Execute request expecting a JSON response with error handling
    async fn request_json<T, E>(&self, req: vc_core::HttpRequestBuilder) -> Result<T, vc_core::ApiError<E>>
    where
        T: serde::de::DeserializeOwned,
        E: serde::de::DeserializeOwned + Send + Sync + 'static + std::fmt::Debug;

    /// Execute request expecting an optional JSON response (handles 204 No Content)
    async fn request_optional_json<T, E>(&self, req: vc_core::HttpRequestBuilder) -> Result<Option<T>, vc_core::ApiError<E>>
    where
        T: serde::de::DeserializeOwned,
        E: serde::de::DeserializeOwned + Send + Sync + 'static + std::fmt::Debug;

    /// Execute request expecting no response body
    async fn request_void<E>(&self, req: vc_core::HttpRequestBuilder) -> Result<(), vc_core::ApiError<E>>
    where
        E: serde::de::DeserializeOwned + Send + Sync + 'static + std::fmt::Debug;

}

// Implementation for CoreClient
impl AutoTransport for vc_core::CoreClient {
    fn auto_request(&self, method: reqwest::Method, path: &str) -> vc_core::HttpRequestBuilder {
        let url = format!("https://{}/api{}", self.server(), path);
        self.http_request(method, &url)
    }
    
    async fn request_json<T, E>(&self, req: vc_core::HttpRequestBuilder) -> Result<T, vc_core::ApiError<E>>
    where
        T: serde::de::DeserializeOwned,
        E: serde::de::DeserializeOwned + Send + Sync + 'static + std::fmt::Debug,
    {
        todo!("Delegate to CoreClient send and then use Response json() to convert the result to the desired types")
    }
    
    async fn request_optional_json<T, E>(&self, req: vc_core::HttpRequestBuilder) -> Result<Option<T>, vc_core::ApiError<E>>
    where
        T: serde::de::DeserializeOwned,
        E: serde::de::DeserializeOwned + Send + Sync + 'static + std::fmt::Debug,
    {
        todo!("Delegate to CoreClient send and then use Response json() to convert the result to the desired types")
    }
    
    async fn request_void<E>(&self, req: vc_core::HttpRequestBuilder) -> Result<(), vc_core::ApiError<E>>
    where
        E: serde::de::DeserializeOwned + Send + Sync + 'static + std::fmt::Debug,
    {
        todo!("Delegate to CoreClient send and then use Response json() to convert the result to the desired error type")
    }
}

// Each proxy struct holds an Arc<CoreClient> for shared ownership
pub struct Policy {
    client: Arc<CoreClient>,
}

impl Policy {
    pub fn new(client: Arc<CoreClient>) -> Self {
        Self { client }
    }
}
```


### Authentication Requirements
- The client owns auth and attaches credentials automatically:
  - OAuth2 Bearer token support (with refresh).
  - vAPI session (session cookie or header).
  - Basic auth (optional).
- Generated proxies do not construct auth headers. They only set operation-specific headers when required by OpenAPI.
- The client may expose configuration/builders, but proxies only rely on `HttpClient::execute`.

### Behavioral Requirements
- JSON encoding/decoding, UTF-8-safe URL path encoding, percent-encoding for query pairs.
- Default headers: `Accept: application/json` set implicitly by the client.
- Timeouts handled at the reqwest Client level, not per-request.
- No interactive prompts; errors returned via `ClientError`.
- Provide response body bytes even on non-JSON errors for diagnostics (e.g., `WWW-Authenticate`).
- Centralized response processing:
  - 204 No Content → void success
  - Empty body + JSON expected → optional path returns `Ok(None)`
  - Non-2xx → parse error body as `E` or capture raw body
  - JSON responses → deserialize as requested type

### Explicit Rules and Policies
- **Error family selection**: 
  - Primary: Use the `$ref` schema from the first non-2xx response's `application/json` content
  - Fallback: If no content schema, infer from tag prefix (`Oauth2.*` → oauth2 family, else vapi family)
  - Generator error: If ambiguous (multiple error families possible), emit error with operation reference
- **Content negotiation defaults**:
  - Prefer `application/json` if present in response content
  - Generator error: If no JSON content type present
- **Base URL and path joining**: 
  - `base_url` has no trailing slash, `path` always starts with `/`
  - Client joins verbatim without normalization
- **Query style support**: 
  - Support `style: form` + `explode: true` only
  - Generator error: For other styles (`deepObject`, `pipeDelimited`, `spaceDelimited`, `explode: false`)
- **Response shape determination**:
  - 204 No Content → return `()` (void)
  - Empty body + JSON schema → return `Option<T>` (optional)
  - JSON body present → return `T` (required)

## Generation Algorithms

### A. Operation Discovery and Grouping
- Input: OpenAPI document already loaded by existing pipeline.
- Steps:
  1. Iterate paths and HTTP methods to collect operations.
  2. For each operation, ensure a single tag is present; if multiple tags, generate in all tagged structs (or prefer primary tag if spec defines one).
  3. Group operations by tag for proxy struct generation.

### B. Method Name Derivation
- Given `operationId = "<Tag>_<OpName>"`:
  - Validate `<Tag>` prefix matches the chosen tag.
  - Extract `<OpName>`, convert to lower_snake_case for the method name.
  - If conflict within the same struct, append verb or a numeric suffix deterministically.

### C. Parameter Classification
- Inspect `parameters[]` across operation and path item:
  - path: always required → positional fn parameters in method signature.
  - query:
    - required → positional or included in an options struct if many.
    - optional → in an options struct with `Option<T>`.
  - header:
    - treat like query; exclude auth headers.
- Request body:
  - If present and required → positional parameter.
  - If present and optional → `Option<T>` in options struct.

Recommendation: If total parameter count > 4, generate a single `Params` struct per operation to keep signatures reasonable.

### D. Types for Parameters
- Resolve schema refs to generated types in `vc_auto`.
- Primitives map to Rust primitives.
- Arrays map to `Vec<T>`; unique sets map to `std::collections::HashSet<T>` (if used).
- Struct query parameters require:
  - Assert `style: form` and `explode: true`.
  - Assert no nested structs beyond one level.
  - Serialize as flattened `key=value` pairs.

### E. Path Templating
- For a path template like `/vcenter/vm/{vm}`:
  - Replace `{vm}` with percent-encoded string value.
  - Use a function: `encode_path_segment(s: &str) -> String`.
- Algorithm:
  - For each `{name}` placeholder:
    - Find matching path parameter by `name`.
    - Convert value to string (for enums, use `serde(rename)` value via `serde_json::to_value` -> string).
    - Percent-encode reserved characters.
  - Reconstruct path.
- **Important**: Path formatting is done in generated proxies, not in the client. The client receives a complete, pre-built path string.
- The `Client` focuses on transport concerns; path templating semantics belong in the proxy codegen layer.
- **Path encoding helper**: `encode_path_segment(s: &str) -> String` percent-encodes RFC3986 reserved characters (`:/?#[]@!$&'()*+,;=`) and non-ASCII characters.

### F. Query Serialization
- For each query parameter:
  - If primitive:
    - Append `(name, value_string)`.
  - For array with `explode: true`:
    - Append multiple pairs `(name, item_string)` for each item.
  - For struct with `style: form` and `explode: true`:
    - For each field in struct:
      - Append `(field_name, field_value_string)`, skipping `None`.
- **Multi-valued parameters**: The `Vec<(String, String)>` approach naturally handles multi-valued query parameters by allowing duplicate keys:
  - `?q=a&q=b` becomes `vec![("q", "a"), ("q", "b")]`
  - This preserves order and handles both comma-collapsed and repeated header styles correctly
- Value conversion:
  - For enums, use wire names (`#[serde(rename)]`), not Rust variant names.
  - For booleans and numbers, use standard string formatting.
  - For date-time, uri, secret, use string value as-is.

### G. Request Body Handling
- Only `application/json` required for MVP:
  - Serialize request body value to `serde_json::Value` (avoid double-encoding).
  - Set `content_type = Some("application/json")`.
- Unsupported body media types:
  - Emit generator-time error with a clear message and operation reference.

### H. Success Response Handling
- Choose the first 2xx response:
  - If 204 → return `()`.
  - If JSON body present:
    - Parse into resolved schema type.
    - If schema `type: array`, return `Vec<T>`, etc.
  - If no body for 200 → return `()`.
- Generated return type:
  - `Result<T, ApiError<E>>` where `T` may be `()`, `Vec<_>`, struct, enum, etc.

### I. Error Response Handling
- Determine error family per operation (from `requirements.md`):
  - Either `vapi::std::errors::ErrorEnum` or `oauth2::errors::ErrorEnum` derivative.
- On non-2xx:
  - Populate `RemoteApiError<E>` with:
    - `status`, headers, and `ErrorPayload<E>`
    - `ErrorPayload::Parsed(E)` if JSON matches expected schema,
    - `ErrorPayload::Json(serde_json::Value)` if valid JSON but schema mismatch,
    - `ErrorPayload::Raw(Vec<u8>)` if not JSON or parse error.
  - Wrap in `ApiError::RemoteApiError`.
- Client/transport issues → `ApiError::ClientError`.

### J. Determinism and Stability
- Sort and generate in stable order:
  - Tags alphabetical.
  - Methods alphabetical by method name within struct.
- Stable options struct field ordering matches OpenAPI and `IndexMap` order.

## Generated Code Shape (Templates)

### Proxy Struct Template
```rust
use vc_core::{CoreClient, ApiError};
use crate::core::AutoTransport;
use std::sync::Arc;

pub mod appliance {
    pub mod local_accounts {
        pub struct Policy {
            client: Arc<CoreClient>,
        }

        impl Policy {
            pub fn new(client: Arc<CoreClient>) -> Self {
                Self { client }
            }

            // Example method with path + query and JSON response
            pub async fn get(&self) -> Result<crate::appliance::local_accounts::policy::Info, ApiError<crate::vapi::std::errors::ErrorEnum>> {
                let req = self.client.auto_request(reqwest::Method::GET, "/appliance/local-accounts/global-policy");
                
                // Use typed helper method - client handles response processing centrally
                self.client.request_json::<crate::appliance::local_accounts::policy::Info, crate::vapi::std::errors::ErrorEnum>(req)
                    .await
            }

            // Example method with no response body
            pub async fn delete(&self) -> Result<(), ApiError<crate::vapi::std::errors::ErrorEnum>> {
                let req = self.client.auto_request(reqwest::Method::DELETE, "/appliance/local-accounts/global-policy");
                
                // Client handles 204 No Content and other void responses
                self.client.request_void::<crate::vapi::std::errors::ErrorEnum>(req)
                    .await
            }

            // Example method with query parameters
            pub async fn list(&self, source_type: crate::appliance::update::pending::SourceType, url: Option<String>) -> Result<Vec<crate::appliance::update::pending::Summary>, ApiError<crate::vapi::std::errors::ErrorEnum>> {
                let mut query_pairs = vec![("source_type".to_string(), source_type.to_string())];
                if let Some(url) = url {
                    query_pairs.push(("url".to_string(), url));
                }

                let req = self.client.auto_request(reqwest::Method::GET, "/appliance/update/pending")
                    .query_pairs(query_pairs);
                
                self.client.request_json::<Vec<crate::appliance::update::pending::Summary>, crate::vapi::std::errors::ErrorEnum>(req)
                    .await
            }
        }
    }
}
```


## Diagrams

### Generation Flow
```mermaid
flowchart TD
  A[OpenAPI 3.0 Doc] --> B[Operation Collector]
  B --> C[Group by Tag]
  C --> D[Proxy Struct Generator]
  C --> E[Method Signature Generator]
  C --> F[Param Analyzer]
  C --> G[Response Analyzer]
  F --> H[Path Template + Query Serializer Code]
  G --> I[Return Type + Error Type]
  D --> J[Emit Files under vc_auto modules]
  E --> J
  H --> J
  I --> J
```

### Runtime Request Sequence
```mermaid
sequenceDiagram
  participant P as Proxy Method
  participant AT as AutoTransport
  participant C as CoreClient
  participant S as vSphere API

  P->>AT: auto_request(method, path)
  AT->>C: http_request(method, full_url)
  AT-->>P: HttpRequestBuilder
  P->>P: Add query parameters, body, headers
  P->>AT: request_json/request_void/etc(req)
  AT->>C: send(req)
  C->>C: Attach auth, default headers, tracing
  C->>S: HTTP request
  S-->>C: HTTP response (status, headers, body)
  C->>C: Process response centrally (status, error parsing, body handling)
  C-->>AT: Result<Response, TransportError>
  AT-->>P: Result<T, ApiError<E>>
  P-->>Caller: Result<T, ApiError<E>>
```

## Validation and Guardrails
- Multiple 2xx responses → use first but emit generator-time warning with path+verb.
- Unsupported media types in request/response → generator-time error with operation reference.
- Struct query params:
  - Require `style: form` and `explode: true`; else generator-time error.
  - No nested struct references; else generator-time error.
- Enum values:
  - Always use wire names via serde; `Other_(String)` handled by model layer.
- Deterministic ordering:
  - Ensure stable order of emitted files and items.
- **Error aggregation**: Generator collects all validation errors and reports them at the end rather than stopping on first error, ensuring comprehensive feedback.



## Request Workflow and Integration

### Request Options Pattern
When operations have many optional query/header/body fields, generate an options struct:
```rust
pub struct GetParams {
    pub url: Option<String>,
    pub source_type: appliance::update::pending::SourceType,
}

pub async fn list(&self, params: GetParams) -> Result<ReturnType, ApiError<E>> { /* ... */ }
```

### Integration Points
- **AutoTransport trait**: Provides clean URL formatting via `auto_request(method, path)` and typed response processing via `request_json`, `request_void`, etc.
- **Request workflow**: 1) Create `HttpRequestBuilder` with `auto_request()`, 2) Add query/body/headers, 3) Send with typed processing
- **Type reuse**: All generated types from `vc_auto` model via fully qualified names with `crate::` prefix
- **Client sharing**: All proxies use `Arc<CoreClient>` for shared ownership and thread safety
- **Path encoding**: Provide `encode_path_segment(s: &str) -> String` function for URL construction
- **Authentication**: CoreClient handles both vAPI session and OAuth2 authentication automatically
- **Tracing**: Uniform logging with method, path, status, duration keys across all operations

## Observability

### Tracing Integration
- Generated proxies include tracing spans with operation and tag metadata
- CoreClient provides structured logging for all HTTP requests (method, path, status, duration)
- Applications configure tracing output (console, JSON, OpenTelemetry) as needed
- Zero-cost tracing when no subscriber is configured

## Implementation Plan

### Phase 3: Proxy Generation
1. **Operation Analysis**: Parse operations, group by tag, resolve schemas
2. **AutoTransport Implementation**: Create trait in `vc_auto::core` with URL formatting and typed response methods
3. **Proxy Struct Generation**: Emit one struct per tag with `Arc<CoreClient>` field
4. **Method Generation**: Generate async methods with correct signatures and parameter handling
5. **Path & Query Processing**: Implement path templating and query serialization (form+explode only)
6. **Response Processing**: Map first 2xx response to return types, handle error families
7. **Testing**: Compile tests, golden tests for representative operations

### Acceptance Criteria
- Generated proxies compile in `vc_auto` with current model
- Correct path templating and query serialization for representative operations
- Proper JSON request/response handling
- Error family parsing for both vapi and oauth2 operations

### Dependencies
- **Runtime**: `serde`, `serde_json`, `indexmap`, `thiserror`, `tracing`
- **Generated**: Existing `vc_auto` model types, `vc_core` client and error types
- **Build-time**: `openapi30` for parsing specifications

## Required vc_core Enhancements

### 1. HttpRequestBuilder Extensions
```rust
impl HttpRequestBuilder {
    /// Add multiple query parameter pairs (for multi-valued parameters)
    pub fn query_pairs(mut self, pairs: Vec<(String, String)>) -> Self {
        for (key, value) in pairs {
            self = self.query_param(&key, &value);
        }
        self
    }
}
```

### 2. Typed Response Processing Methods
```rust
impl CoreClient {
    /// Execute request expecting a JSON response with error handling
    pub async fn request_json<T, E>(&self, req: HttpRequestBuilder) -> Result<T, ApiError<E>>
    where
        T: serde::de::DeserializeOwned,
        E: serde::de::DeserializeOwned + Send + Sync + 'static + std::fmt::Debug;

    /// Execute request expecting an optional JSON response (handles 204 No Content)
    pub async fn request_optional_json<T, E>(&self, req: HttpRequestBuilder) -> Result<Option<T>, ApiError<E>>
    where
        T: serde::de::DeserializeOwned,
        E: serde::de::DeserializeOwned + Send + Sync + 'static + std::fmt::Debug;

    /// Execute request expecting no response body
    pub async fn request_void<E>(&self, req: HttpRequestBuilder) -> Result<(), ApiError<E>>
    where
        E: serde::de::DeserializeOwned + Send + Sync + 'static + std::fmt::Debug;

}
```

### 3. Error Type Definitions
Add these types to `vc_auto::core`:
```rust
#[derive(thiserror::Error, Debug)]
pub enum ApiError<E: Send + Sync + 'static> {
    #[error("client error: {0}")]
    ClientError(#[from] TransportError),
    #[error("remote API error: {0}")]
    RemoteApiError(RemoteApiError<E>),
}

#[derive(Debug)]
pub struct RemoteApiError<E: Send + Sync + 'static> {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub payload: ErrorPayload<E>,
}

#[derive(Debug)]
pub enum ErrorPayload<E: Send + Sync + 'static> {
    /// Successfully parsed error into the expected error type
    Parsed(E),
    /// Error body is valid JSON but doesn't match the expected error type
    Json(serde_json::Value),
    /// Error body is not JSON or couldn't be parsed
    Raw(Vec<u8>),
}
```

### 4. OAuth2 Authentication Support
```rust
#[derive(Clone)]
struct OAuth2Token(String);

impl CoreClient {
    /// Set OAuth2 bearer token for Automation API requests
    pub async fn set_oauth2_token(&self, token: String) {
        self.extensions().insert(OAuth2Token(token));
    }

    /// Get OAuth2 token if available
    pub fn oauth2_token(&self) -> Option<String> {
        self.extensions().get::<OAuth2Token>().map(|t| t.0.clone())
    }
}
```

### 5. Path Encoding Utility
```rust
/// Percent-encode path segments for URL construction
pub fn encode_path_segment(s: &str) -> String {
    percent_encoding::percent_encode(
        s.as_bytes(),
        percent_encoding::NON_ALPHANUMERIC
    ).to_string()
}
```

## Future Enhancements
- Support for multipart form data and streaming responses
- Additional media types beyond `application/json` and `application/octet-stream`  
- Performance optimizations: parallel generation, incremental builds, OpenAPI caching
- Extended authentication flows and custom serialization formats
