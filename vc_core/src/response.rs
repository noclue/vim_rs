//! HTTP response wrapper

use reqwest::{header::HeaderMap, StatusCode};
use serde::de::DeserializeOwned;
use futures_core::Stream;
use bytes::Bytes;

/// HTTP response wrapper that preserves headers and supports streaming
pub struct Response(reqwest::Response);

impl Response {
    /// Create a new response wrapper
    pub fn new(response: reqwest::Response) -> Self {
        Self(response)
    }

    /// Get the HTTP status code
    pub fn status(&self) -> StatusCode {
        self.0.status()
    }

    /// Get response headers
    pub fn headers(&self) -> &HeaderMap {
        self.0.headers()
    }

    /// Get a specific header value
    pub fn header(&self, name: &str) -> Option<&str> {
        self.0.headers().get(name)?.to_str().ok()
    }

    /// Check if the response is successful
    pub fn is_success(&self) -> bool {
        self.0.status().is_success()
    }

    /// Check if the response is a client error within the 400 range
    pub fn is_client_error(&self) -> bool {
        self.0.status().is_client_error()
    }

    /// Check if the response is a server error within the 500 range
    pub fn is_server_error(&self) -> bool {
        self.0.status().is_server_error()
    }

    /// Deserialize JSON response (buffers in memory)
    pub async fn json<T: DeserializeOwned>(self) -> Result<T, crate::TransportError> {
        Ok(self.0.json().await?)
    }

    /// Get streaming bytes iterator
    pub fn bytes_stream(self) -> impl Stream<Item = Result<Bytes, reqwest::Error>> {
        self.0.bytes_stream()
    }

    /// Get the response as text (buffers in memory)
    pub async fn text(self) -> Result<String, reqwest::Error> {
        self.0.text().await
    }

    /// Get the response as bytes (buffers in memory)
    pub async fn bytes(self) -> Result<Bytes, reqwest::Error> {
        self.0.bytes().await
    }

    /// Get the underlying reqwest Response
    pub fn into_inner(self) -> reqwest::Response {
        self.0
    }
}
