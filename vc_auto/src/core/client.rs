use crate::core::errors::{ApiError, ClientError, HttpRequest, HttpResponse, RemoteApiError};
use serde::de::DeserializeOwned;
use tracing;

/// Core HTTP client trait that generated proxies depend on
/// 
/// This trait provides the minimal interface required for HTTP operations.
/// Implementers handle authentication, default headers, retries, and other transport concerns.
pub trait HttpClient: Send + Sync + Clone + 'static {
    /// Get the base URL for the API
    fn base_url(&self) -> &str;

    /// Execute an HTTP request
    /// 
    /// This method handles the actual HTTP transport, authentication, and default headers.
    /// Generated proxies call this method with fully constructed requests.
    async fn execute(
        &self,
        request: HttpRequest,
    ) -> Result<HttpResponse, ClientError>;
}

/// Extension trait providing typed request methods
/// 
/// This trait provides convenience methods for common response types while maintaining
/// object safety. The implementation centralizes response processing logic.
pub trait HttpClientExt: HttpClient {
    /// Execute request expecting a JSON response
    async fn request_json<T, E>(&self, req: HttpRequest) -> Result<T, ApiError<E>>
    where
        T: DeserializeOwned,
        E: DeserializeOwned + Send + Sync + std::fmt::Debug + 'static;

    /// Execute request expecting an optional JSON response (handles 204 No Content)
    async fn request_optional_json<T, E>(&self, req: HttpRequest) -> Result<Option<T>, ApiError<E>>
    where
        T: DeserializeOwned,
        E: DeserializeOwned + Send + Sync + std::fmt::Debug + 'static;

    /// Execute request expecting no response body
    async fn request_void<E>(&self, req: HttpRequest) -> Result<(), ApiError<E>>
    where
        E: DeserializeOwned + Send + Sync + std::fmt::Debug + 'static;

    /// Execute request expecting raw bytes response
    async fn request_bytes<E>(&self, req: HttpRequest) -> Result<Vec<u8>, ApiError<E>>
    where
        E: DeserializeOwned + Send + Sync + std::fmt::Debug + 'static;

    /// Prepare request headers with defaults
    async fn prepare_headers(&self, req: HttpRequest) -> HttpRequest;
}

impl<C: HttpClient + ?Sized> HttpClientExt for C {
    async fn request_json<T, E>(&self, req: HttpRequest) -> Result<T, ApiError<E>>
    where
        T: DeserializeOwned,
        E: DeserializeOwned + Send + Sync + std::fmt::Debug + 'static,
    {
        let _span = tracing::info_span!("http_request", 
            method = format!("{:?}", req.method),
            path = req.path.as_str(),
            accept = req.accept.as_deref().unwrap_or("application/json"),
            has_body = !matches!(req.body, crate::core::errors::HttpBody::Empty),
            timeout_ms = req.timeout_ms
        ).entered();
        
        tracing::debug!("Preparing request");
        
        // Add default headers
        let req = self.prepare_headers(req).await;
        
        let start = std::time::Instant::now();
        let response = self.execute(req).await.map_err(ApiError::ClientError)?;
        let duration = start.elapsed();
        
        tracing::info!("Response received: status={}, content_length={}, duration_ms={}", 
            response.status,
            response.body.len(),
            duration.as_millis()
        );
        
        if response.is_success() {
            match serde_json::from_slice::<T>(&response.body) {
                Ok(data) => {
                    tracing::debug!("Successfully deserialized response");
                    Ok(data)
                }
                Err(e) => {
                    tracing::warn!("Failed to deserialize response: {}", e);
                    Err(ApiError::ClientError(ClientError::InvalidResponse(e.to_string())))
                }
            }
        } else {
            // Handle error responses with error span
            let error_span = tracing::error_span!("api_error", 
                status = response.status,
                content_type = response.headers.iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
                    .map(|(_, v)| v.as_str())
            );
            
            let _error_enter = error_span.enter();
            
            // Parse error body as E
            let parsed_error = serde_json::from_slice::<E>(&response.body).ok();
            let has_parsed_error = parsed_error.is_some();
            
            tracing::warn!("API error response: parsed_error={}, raw_body_size={}", 
                has_parsed_error,
                response.body.len()
            );
            
            Err(ApiError::RemoteApiError(RemoteApiError {
                status: response.status,
                headers: response.headers,
                parsed_error,
                raw_json: serde_json::from_slice(&response.body).ok(),
                raw_body: if !has_parsed_error { Some(response.body) } else { None },
            }))
        }
    }

    async fn request_optional_json<T, E>(&self, req: HttpRequest) -> Result<Option<T>, ApiError<E>>
    where
        T: DeserializeOwned,
        E: DeserializeOwned + Send + Sync + std::fmt::Debug + 'static,
    {
        let _span = tracing::info_span!("http_request", 
            method = format!("{:?}", req.method),
            path = req.path.as_str(),
            accept = req.accept.as_deref().unwrap_or("application/json"),
            has_body = !matches!(req.body, crate::core::errors::HttpBody::Empty),
            timeout_ms = req.timeout_ms
        ).entered();
        
        tracing::debug!("Preparing request");
        
        // Add default headers
        let req = self.prepare_headers(req).await;
        
        let start = std::time::Instant::now();
        let response = self.execute(req).await.map_err(ApiError::ClientError)?;
        let duration = start.elapsed();
        
        tracing::info!("Response received: status={}, content_length={}, duration_ms={}", 
            response.status,
            response.body.len(),
            duration.as_millis()
        );
        
        if response.is_success() {
            if response.is_no_content() || response.body.is_empty() {
                tracing::debug!("No content response");
                Ok(None)
            } else {
                match serde_json::from_slice::<T>(&response.body) {
                    Ok(data) => {
                        tracing::debug!("Successfully deserialized response");
                        Ok(Some(data))
                    }
                    Err(e) => {
                        tracing::warn!("Failed to deserialize response: {}", e);
                        Err(ApiError::ClientError(ClientError::InvalidResponse(e.to_string())))
                    }
                }
            }
        } else {
            // Handle error responses with error span
            let error_span = tracing::error_span!("api_error", 
                status = response.status,
                content_type = response.headers.iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
                    .map(|(_, v)| v.as_str())
            );
            
            let _error_enter = error_span.enter();
            
            // Parse error body as E
            let parsed_error = serde_json::from_slice::<E>(&response.body).ok();
            let has_parsed_error = parsed_error.is_some();
            
            tracing::warn!("API error response: parsed_error={}, raw_body_size={}", 
                has_parsed_error,
                response.body.len()
            );
            
            Err(ApiError::RemoteApiError(RemoteApiError {
                status: response.status,
                headers: response.headers,
                parsed_error,
                raw_json: serde_json::from_slice(&response.body).ok(),
                raw_body: if !has_parsed_error { Some(response.body) } else { None },
            }))
        }
    }

    async fn request_void<E>(&self, req: HttpRequest) -> Result<(), ApiError<E>>
    where
        E: DeserializeOwned + Send + Sync + std::fmt::Debug + 'static,
    {
        let _span = tracing::info_span!("http_request", 
            method = format!("{:?}", req.method),
            path = req.path.as_str(),
            accept = req.accept.as_deref().unwrap_or("application/json"),
            has_body = !matches!(req.body, crate::core::errors::HttpBody::Empty),
            timeout_ms = req.timeout_ms
        ).entered();
        
        tracing::debug!("Preparing request");
        
        // Add default headers
        let req = self.prepare_headers(req).await;
        
        let start = std::time::Instant::now();
        let response = self.execute(req).await.map_err(ApiError::ClientError)?;
        let duration = start.elapsed();
        
        tracing::info!("Response received: status={}, content_length={}, duration_ms={}", 
            response.status,
            response.body.len(),
            duration.as_millis()
        );
        
        if response.is_success() {
            tracing::debug!("Request completed successfully");
            Ok(())
        } else {
            // Handle error responses with error span
            let error_span = tracing::error_span!("api_error", 
                status = response.status,
                content_type = response.headers.iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
                    .map(|(_, v)| v.as_str())
            );
            
            let _error_enter = error_span.enter();
            
            // Parse error body as E
            let parsed_error = serde_json::from_slice::<E>(&response.body).ok();
            let has_parsed_error = parsed_error.is_some();
            
            tracing::warn!("API error response: parsed_error={}, raw_body_size={}", 
                has_parsed_error,
                response.body.len()
            );
            
            Err(ApiError::RemoteApiError(RemoteApiError {
                status: response.status,
                headers: response.headers,
                parsed_error,
                raw_json: serde_json::from_slice(&response.body).ok(),
                raw_body: if !has_parsed_error { Some(response.body) } else { None },
            }))
        }
    }

    async fn request_bytes<E>(&self, req: HttpRequest) -> Result<Vec<u8>, ApiError<E>>
    where
        E: DeserializeOwned + Send + Sync + std::fmt::Debug + 'static,
    {
        let _span = tracing::info_span!("http_request", 
            method = format!("{:?}", req.method),
            path = req.path.as_str(),
            accept = req.accept.as_deref().unwrap_or("application/octet-stream"),
            has_body = !matches!(req.body, crate::core::errors::HttpBody::Empty),
            timeout_ms = req.timeout_ms
        ).entered();
        
        tracing::debug!("Preparing request");
        
        // Add default headers
        let req = self.prepare_headers(req).await;
        
        let start = std::time::Instant::now();
        let response = self.execute(req).await.map_err(ApiError::ClientError)?;
        let duration = start.elapsed();
        
        tracing::info!("Response received: status={}, content_length={}, duration_ms={}", 
            response.status,
            response.body.len(),
            duration.as_millis()
        );
        
        if response.is_success() {
            tracing::debug!("Successfully received bytes response");
            Ok(response.body)
        } else {
            // Handle error responses with error span
            let error_span = tracing::error_span!("api_error", 
                status = response.status,
                content_type = response.headers.iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
                    .map(|(_, v)| v.as_str())
            );
            
            let _error_enter = error_span.enter();
            
            // Parse error body as E
            let parsed_error = serde_json::from_slice::<E>(&response.body).ok();
            let has_parsed_error = parsed_error.is_some();
            
            tracing::warn!("API error response: parsed_error={}, raw_body_size={}", 
                has_parsed_error,
                response.body.len()
            );
            
            Err(ApiError::RemoteApiError(RemoteApiError {
                status: response.status,
                headers: response.headers,
                parsed_error,
                raw_json: serde_json::from_slice(&response.body).ok(),
                raw_body: if !has_parsed_error { Some(response.body) } else { None },
            }))
        }
    }

    /// Prepare request headers with defaults
    async fn prepare_headers(&self, req: HttpRequest) -> HttpRequest {
        // Set default Accept header if not provided
        let mut req = req;
        if req.accept.is_none() {
            req.accept = Some("application/json".to_string());
        }
        
        // Add default headers
        let mut headers = req.headers;
        headers.push(("User-Agent".to_string(), format!("vc_auto/{}", env!("CARGO_PKG_VERSION"))));
        
        // Add Content-Type for JSON bodies
        if let crate::core::errors::HttpBody::Json(_) = &req.body {
            if req.content_type.is_none() {
                req.content_type = Some("application/json".to_string());
            }
        }
        
        req.headers = headers;
        req
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::errors::{HttpBody, HttpMethod};
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    struct TestData {
        id: u32,
        name: String,
        active: bool,
    }

    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    struct TestError {
        code: String,
        message: String,
    }

    #[derive(Debug, Clone)]
    struct MockHttpClient {
        base_url: String,
        responses: std::collections::HashMap<String, HttpResponse>,
    }

    impl MockHttpClient {
        fn new(base_url: String) -> Self {
            Self {
                base_url,
                responses: std::collections::HashMap::new(),
            }
        }

        fn add_response(&mut self, path: &str, response: HttpResponse) {
            self.responses.insert(path.to_string(), response);
        }
    }

    impl HttpClient for MockHttpClient {
        fn base_url(&self) -> &str {
            &self.base_url
        }

        async fn execute(&self, request: HttpRequest) -> Result<HttpResponse, ClientError> {
            if let Some(response) = self.responses.get(&request.path) {
                Ok(response.clone())
            } else {
                Err(ClientError::Transport("Path not found".to_string()))
            }
        }
    }

    #[tokio::test]
    async fn test_request_json_success() {
        let test_data = TestData {
            id: 123,
            name: "test".to_string(),
            active: true,
        };

        let response = HttpResponse {
            status: 200,
            headers: vec![("content-type".to_string(), "application/json".to_string())],
            body: serde_json::to_vec(&test_data).unwrap(),
        };

        let mut client = MockHttpClient::new("https://example.com".to_string());
        client.add_response("/test", response);

        let request = HttpRequest {
            method: HttpMethod::Get,
            path: "/test".to_string(),
            query: vec![],
            headers: vec![],
            body: HttpBody::Empty,
            accept: None,
            content_type: None,
            timeout_ms: None,
        };

        let result: TestData = client.request_json::<TestData, TestError>(request).await.unwrap();
        assert_eq!(result, test_data);
    }

    #[tokio::test]
    async fn test_request_void_success() {
        let response = HttpResponse {
            status: 204,
            headers: vec![],
            body: vec![],
        };

        let mut client = MockHttpClient::new("https://example.com".to_string());
        client.add_response("/test", response);

        let request = HttpRequest {
            method: HttpMethod::Post,
            path: "/test".to_string(),
            query: vec![],
            headers: vec![],
            body: HttpBody::Empty,
            accept: None,
            content_type: None,
            timeout_ms: None,
        };

        let result = client.request_void::<TestError>(request).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_request_optional_json_with_content() {
        let test_data = TestData {
            id: 456,
            name: "optional".to_string(),
            active: false,
        };

        let response = HttpResponse {
            status: 200,
            headers: vec![("content-type".to_string(), "application/json".to_string())],
            body: serde_json::to_vec(&test_data).unwrap(),
        };

        let mut client = MockHttpClient::new("https://example.com".to_string());
        client.add_response("/test", response);

        let request = HttpRequest {
            method: HttpMethod::Post,
            path: "/test".to_string(),
            query: vec![],
            headers: vec![],
            body: HttpBody::Empty,
            accept: None,
            content_type: None,
            timeout_ms: None,
        };

        let result = client.request_optional_json::<TestData, TestError>(request).await.unwrap();
        assert_eq!(result, Some(test_data));
    }

    #[tokio::test]
    async fn test_request_optional_json_no_content() {
        let response = HttpResponse {
            status: 204,
            headers: vec![],
            body: vec![],
        };

        let mut client = MockHttpClient::new("https://example.com".to_string());
        client.add_response("/test", response);

        let request = HttpRequest {
            method: HttpMethod::Post,
            path: "/test".to_string(),
            query: vec![],
            headers: vec![],
            body: HttpBody::Empty,
            accept: None,
            content_type: None,
            timeout_ms: None,
        };

        let result = client.request_optional_json::<TestData, TestError>(request).await.unwrap();
        assert_eq!(result, None);
    }

    #[tokio::test]
    async fn test_request_error_response() {
        let error_data = TestError {
            code: "NOT_FOUND".to_string(),
            message: "Resource not found".to_string(),
        };

        let response = HttpResponse {
            status: 404,
            headers: vec![("content-type".to_string(), "application/json".to_string())],
            body: serde_json::to_vec(&error_data).unwrap(),
        };

        let mut client = MockHttpClient::new("https://example.com".to_string());
        client.add_response("/test", response);

        let request = HttpRequest {
            method: HttpMethod::Get,
            path: "/test".to_string(),
            query: vec![],
            headers: vec![],
            body: HttpBody::Empty,
            accept: None,
            content_type: None,
            timeout_ms: None,
        };

        let result = client.request_json::<TestData, TestError>(request).await;
        match result {
            Err(ApiError::RemoteApiError(remote_error)) => {
                assert_eq!(remote_error.status, 404);
                assert!(remote_error.parsed_error.is_some());
                let parsed = remote_error.parsed_error.unwrap();
                assert_eq!(parsed.code, "NOT_FOUND");
                assert_eq!(parsed.message, "Resource not found");
            }
            _ => panic!("Expected RemoteApiError"),
        }
    }

    #[tokio::test]
    async fn test_prepare_headers() {
        let client = MockHttpClient::new("https://example.com".to_string());
        
        let request = HttpRequest {
            method: HttpMethod::Post,
            path: "/test".to_string(),
            query: vec![],
            headers: vec![("custom".to_string(), "value".to_string())],
            body: HttpBody::Json(serde_json::json!({"key": "value"})),
            accept: None,
            content_type: None,
            timeout_ms: None,
        };

        let prepared = client.prepare_headers(request).await;
        
        // Check that default Accept header was added
        assert_eq!(prepared.accept, Some("application/json".to_string()));
        
        // Check that Content-Type was added for JSON body
        assert_eq!(prepared.content_type, Some("application/json".to_string()));
        
        // Check that User-Agent was added
        let has_user_agent = prepared.headers.iter()
            .any(|(k, v)| k == "User-Agent" && v.starts_with("vc_auto/"));
        assert!(has_user_agent);
        
        // Check that custom header was preserved
        let has_custom = prepared.headers.iter()
            .any(|(k, v)| k == "custom" && v == "value");
        assert!(has_custom);
    }
}
