use thiserror::Error;

/// API error that can be either a client error or a remote API error
#[derive(Error, Debug)]
pub enum ApiError<E: Send + Sync + std::fmt::Debug + 'static> {
    /// Client-side errors (transport, timeout, invalid response, etc.)
    #[error("client error: {0}")]
    ClientError(ClientError),
    
    /// Remote API errors (HTTP non-2xx responses)
    #[error("remote API error: {0}")]
    RemoteApiError(RemoteApiError<E>),
}

/// Client-side errors that occur during HTTP operations
#[derive(Error, Debug)]
pub enum ClientError {
    /// Transport errors (network, TLS, etc.)
    #[error("transport: {0}")]
    Transport(String),
    
    /// Request timeout
    #[error("timeout")]
    Timeout,
    
    /// Invalid response (decode, content-type mismatch, etc.)
    #[error("invalid response: {0}")]
    InvalidResponse(String),

    /// Invalid request (invalid body, invalid query parameters, etc.)
    #[error("invalid request: {0}")]
    InvalidRequest(String),
}

/// Remote API error details from HTTP non-2xx responses
#[derive(Debug)]
pub struct RemoteApiError<E: Send + Sync + std::fmt::Debug + 'static> {
    /// HTTP status code
    pub status: u16,
    /// Response headers
    pub headers: Vec<(String, String)>,
    /// Parsed error if it matches the expected schema
    pub parsed_error: Option<E>,
    /// Raw JSON if the error doesn't match the expected schema
    pub raw_json: Option<serde_json::Value>,
    /// Raw body bytes if the error is not JSON
    pub raw_body: Option<Vec<u8>>,
}

impl<E: Send + Sync + std::fmt::Debug + 'static> std::fmt::Display for RemoteApiError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HTTP {} - Remote API error", self.status)
    }
}

impl<E: Send + Sync + std::fmt::Debug + 'static> std::error::Error for RemoteApiError<E> {}

/// HTTP method enum
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Patch,
}

impl std::fmt::Display for HttpMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HttpMethod::Get => write!(f, "GET"),
            HttpMethod::Post => write!(f, "POST"),
            HttpMethod::Put => write!(f, "PUT"),
            HttpMethod::Delete => write!(f, "DELETE"),
            HttpMethod::Patch => write!(f, "PATCH"),
        }
    }
}

/// HTTP request body content
#[derive(Clone, Debug)]
pub enum HttpBody {
    /// Empty body
    Empty,
    /// JSON body
    Json(serde_json::Value),
    /// Binary body
    Bytes(Vec<u8>),
}

/// HTTP request structure
#[derive(Clone, Debug)]
pub struct HttpRequest {
    /// HTTP method
    pub method: HttpMethod,
    /// Request path (always starts with /)
    pub path: String,
    /// Query parameters as (key, value) pairs
    pub query: Vec<(String, String)>,
    /// Additional headers as (key, value) pairs
    pub headers: Vec<(String, String)>,
    /// Request body
    pub body: HttpBody,
    /// Accept header value
    pub accept: Option<String>,
    /// Content-Type header value
    pub content_type: Option<String>,
    /// Request timeout in milliseconds
    pub timeout_ms: Option<u64>,
}

/// HTTP response structure
#[derive(Debug, Clone)]
pub struct HttpResponse {
    /// HTTP status code
    pub status: u16,
    /// Response headers
    pub headers: Vec<(String, String)>,
    /// Response body as raw bytes
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// Check if the response status indicates success (2xx)
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }
    
    /// Check if the response has no content (204)
    pub fn is_no_content(&self) -> bool {
        self.status == 204
    }
}
