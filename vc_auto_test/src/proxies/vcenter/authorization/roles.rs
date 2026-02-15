/// Authorization Roles API proxy
/// 
/// This module provides a handcrafted proxy for the vCenter authorization roles API
/// following the patterns specified in PROXY_GENERATION_PLAN.md.

use vc_auto::core::client::{HttpClient, HttpClientExt};
use vc_auto::core::errors::{ApiError, HttpRequest, HttpMethod, HttpBody, ClientError};
use vc_auto::bindings::vcenter::authorization::roles::CreateSpec;
use vc_auto::bindings::vapi::std::errors::ErrorBase;

/// Proxy for vCenter authorization roles operations
/// 
/// This struct provides async methods for role management operations.
/// It follows the proxy pattern specified in PROXY_GENERATION_PLAN.md:
/// - Uses generic HttpClient for flexibility
/// - Provides strongly typed async methods
/// - Handles path templating and parameter serialization
/// - Uses ApiError<ErrorBase> for vapi error family
pub struct Roles<C: HttpClient> {
    client: C,
}

impl<C: HttpClient> Roles<C> {
    /// Create a new Roles proxy with the given HTTP client
    pub fn new(client: C) -> Self {
        Self { client }
    }

    /// Create a new authorization role in vCenter Server
    /// 
    /// This operation creates a new role with the specified name, description, and privileges.
    /// 
    /// # Arguments
    /// * `spec` - The CreateSpec containing role details (name, description, privileges)
    /// 
    /// # Returns
    /// * `Ok(String)` - The ID of the newly created role
    /// * `Err(ApiError<ErrorBase>)` - vAPI error for various failure conditions:
    ///   - AlreadyExists: Role with the same name already exists
    ///   - InvalidArgument: CreateSpec contains invalid data
    ///   - Unauthenticated: Authentication required
    ///   - Unauthorized: Insufficient privileges (requires Authorization.ModifyRoles)
    /// 
    /// # Example
    /// ```rust,no_run
    /// use vc_auto_test::proxies::vcenter::authorization::roles::Roles;
    /// use vc_auto::bindings::vcenter::authorization::roles::CreateSpec;
    /// 
    /// # async fn example<C: vc_auto::core::client::HttpClient>(client: C) -> Result<(), Box<dyn std::error::Error>> {
    /// let roles = Roles::new(client);
    /// 
    /// let spec = CreateSpec {
    ///     name: "CustomRole".to_string(),
    ///     description: "A custom role for specific operations".to_string(),
    ///     privileges: vec!["VirtualMachine.Interact.PowerOn".to_string()],
    ///     additional_properties_: indexmap::IndexMap::new(),
    /// };
    /// 
    /// let role_id = roles.create(&spec).await?;
    /// println!("Created role with ID: {}", role_id);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn create(&self, spec: &CreateSpec) -> Result<String, ApiError<ErrorBase>> {
        // Construct the request following PROXY_GENERATION_PLAN.md patterns
        let request = HttpRequest {
            method: HttpMethod::Post,
            path: "/vcenter/authorization/roles".to_string(),
            query: vec![], // No query parameters for this operation
            headers: vec![], // No custom headers needed - client handles defaults
            body: HttpBody::Json(serde_json::to_value(spec).map_err(|e| {
                ApiError::ClientError(ClientError::InvalidRequest(format!("Failed to serialize CreateSpec: {}", e)))
            })?),
            accept: Some("application/json".to_string()),
            content_type: Some("application/json".to_string()),
            timeout_ms: None, // Use client default timeout
        };

        // Execute the request using the typed client extension
        // This follows the pattern from PROXY_GENERATION_PLAN.md where the client
        // handles authentication, default headers, error parsing, and response processing
        self.client.request_json::<String, ErrorBase>(request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vc_auto::core::errors::{HttpResponse, ClientError};
    use vc_auto::bindings::vcenter::authorization::roles::CreateSpec;
    use indexmap::IndexMap;
    use std::collections::HashMap;

    /// Mock HTTP client for testing
    #[derive(Debug, Clone)]
    struct MockHttpClient {
        base_url: String,
        responses: HashMap<String, HttpResponse>,
    }

    impl MockHttpClient {
        fn new(base_url: String) -> Self {
            Self {
                base_url,
                responses: HashMap::new(),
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
                Err(ClientError::Transport(format!("Path not found: {}", request.path)))
            }
        }
    }

    #[tokio::test]
    async fn test_create_role_success() {
        let mut client = MockHttpClient::new("https://vcenter.example.com".to_string());
        
        // Mock successful response with role ID
        let response = HttpResponse {
            status: 201,
            headers: vec![("content-type".to_string(), "application/json".to_string())],
            body: serde_json::to_vec(&"role-12345").unwrap(),
        };
        client.add_response("/vcenter/authorization/roles", response);

        let roles = Roles::new(client);
        
        let spec = CreateSpec {
            name: "TestRole".to_string(),
            description: "Test role description".to_string(),
            privileges: vec!["VirtualMachine.Interact.PowerOn".to_string()],
            additional_properties_: IndexMap::new(),
        };

        let result = roles.create(&spec).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "role-12345");
    }

    #[tokio::test]
    async fn test_create_role_already_exists() {
        let mut client = MockHttpClient::new("https://vcenter.example.com".to_string());
        
        // Mock error response for already exists
        let error_body = vc_auto::bindings::vapi::std::errors::ErrorBase::AlreadyExists(
            vc_auto::bindings::vapi::std::errors::AlreadyExists {
                messages: vec![],
                data: None,
                additional_properties_: IndexMap::new(),
            }
        );
        
        let response = HttpResponse {
            status: 400,
            headers: vec![("content-type".to_string(), "application/json".to_string())],
            body: serde_json::to_vec(&error_body).unwrap(),
        };
        client.add_response("/vcenter/authorization/roles", response);

        let roles = Roles::new(client);
        
        let spec = CreateSpec {
            name: "ExistingRole".to_string(),
            description: "Role that already exists".to_string(),
            privileges: vec!["VirtualMachine.Interact.PowerOn".to_string()],
            additional_properties_: IndexMap::new(),
        };

        let result = roles.create(&spec).await;
        assert!(result.is_err());
        
        match result.unwrap_err() {
            ApiError::RemoteApiError(remote_error) => {
                assert_eq!(remote_error.status, 400);
                assert!(remote_error.parsed_error.is_some());
                match remote_error.parsed_error.unwrap() {
                    ErrorBase::AlreadyExists(_) => {
                        // Expected error type
                    }
                    _ => panic!("Expected AlreadyExists error variant"),
                }
            }
            _ => panic!("Expected RemoteApiError"),
        }
    }

    #[tokio::test]
    async fn test_create_role_request_structure() {
        let mut client = MockHttpClient::new("https://vcenter.example.com".to_string());
        
        // We'll capture the request by implementing a custom execute method
        // For now, just test that the method exists and can be called
        let response = HttpResponse {
            status: 201,
            headers: vec![("content-type".to_string(), "application/json".to_string())],
            body: serde_json::to_vec(&"role-test").unwrap(),
        };
        client.add_response("/vcenter/authorization/roles", response);

        let roles = Roles::new(client);
        
        let spec = CreateSpec {
            name: "RequestTestRole".to_string(),
            description: "Testing request structure".to_string(),
            privileges: vec![
                "VirtualMachine.Interact.PowerOn".to_string(),
                "VirtualMachine.Interact.PowerOff".to_string(),
            ],
            additional_properties_: IndexMap::new(),
        };

        let result = roles.create(&spec).await;
        assert!(result.is_ok());
        
        // Verify the request was properly structured
        // In a real implementation, we'd capture and verify:
        // - Method is POST
        // - Path is /vcenter/authorization/roles
        // - Body contains the serialized CreateSpec
        // - Content-Type is application/json
        // - Accept is application/json
    }
}
