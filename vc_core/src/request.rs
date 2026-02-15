//! HTTP request builder

use reqwest::{header::HeaderMap, RequestBuilder};
use serde::Serialize;

/// HTTP request builder with fluent API
pub struct HttpRequestBuilder(reqwest::RequestBuilder);

impl HttpRequestBuilder {
    /// Create a new request builder
    pub fn new(request: RequestBuilder) -> Self {
        Self(request)
    }

    /// Add a header to the request
    pub fn header<K, V>(mut self, key: K, value: V) -> Self
    where
        K: TryInto<reqwest::header::HeaderName>,
        V: TryInto<reqwest::header::HeaderValue>,
    {
        if let (Ok(k), Ok(v)) = (key.try_into(), value.try_into()) {
            self.0 = self.0.header(k, v);
        }
        self
    }

    /// Add multiple headers
    pub fn headers(mut self, headers: HeaderMap) -> Self {
        self.0 = self.0.headers(headers);
        self
    }

    /// Add a query parameter
    pub fn query<T: Serialize + ?Sized>(mut self, query: &T) -> Self {
        self.0 = self.0.query(query);
        self
    }

    /// Add a single query parameter
    pub fn query_param<K, V>(mut self, key: K, value: V) -> Self
    where
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let mut params = std::collections::HashMap::new();
        params.insert(key.as_ref().to_string(), value.as_ref().to_string());
        self.0 = self.0.query(&params);
        self
    }

    /// Set JSON body
    pub fn json<T: Serialize>(mut self, body: &T) -> Self {
        self.0 = self.0
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .json(body);
        self
    }

    /// Set raw body
    pub fn body(mut self, body: impl Into<reqwest::Body>) -> Self {
        self.0 = self.0.body(body);
        self
    }

    /// Set content type
    pub fn content_type(mut self, content_type: &str) -> Self {
        self.0 = self.0.header(reqwest::header::CONTENT_TYPE, content_type);
        self
    }

    /// Set user agent
    pub fn user_agent(mut self, user_agent: &str) -> Self {
        self.0 = self.0.header(reqwest::header::USER_AGENT, user_agent);
        self
    }

    /// Set authorization header
    pub fn auth(mut self, auth: &str) -> Self {
        self.0 = self.0.header(reqwest::header::AUTHORIZATION, auth);
        self
    }

    /// Set session header (for VMware APIs)
    pub fn session(mut self, session_id: &str) -> Self {
        self.0 = self.0.header("vmware-api-session-id", session_id);
        self
    }

    /// Get the underlying reqwest RequestBuilder
    pub fn into_inner(self) -> RequestBuilder {
        self.0
    }
}
