/// Example demonstrating the handcrafted Authorization Roles proxy
/// 
/// This example shows how to use the Roles proxy to create authorization roles
/// in vCenter Server following the patterns specified in PROXY_GENERATION_PLAN.md.

use vc_auto_test::proxies::vcenter::authorization::roles::Roles;
use vc_auto::bindings::vcenter::authorization::roles::CreateSpec;
use vc_auto::core::client::HttpClient;
use vc_auto::core::errors::{HttpRequest, HttpResponse, ClientError};
use indexmap::IndexMap;

/// Example HTTP client implementation for demonstration
/// 
/// In a real application, this would be replaced with a proper HTTP client
/// that handles authentication, TLS, retries, etc.
#[derive(Debug, Clone)]
struct ExampleHttpClient {
    base_url: String,
}

impl ExampleHttpClient {
    fn new(base_url: String) -> Self {
        Self { base_url }
    }
}

impl HttpClient for ExampleHttpClient {
    fn base_url(&self) -> &str {
        &self.base_url
    }

    async fn execute(&self, request: HttpRequest) -> Result<HttpResponse, ClientError> {
        // In a real implementation, this would make actual HTTP requests
        println!("Would execute HTTP request:");
        println!("  Method: {:?}", request.method);
        println!("  Path: {}", request.path);
        println!("  Headers: {:?}", request.headers);
        println!("  Body: {:?}", request.body);
        
        // Mock successful response
        Ok(HttpResponse {
            status: 201,
            headers: vec![("content-type".to_string(), "application/json".to_string())],
            body: serde_json::to_vec(&"role-12345").unwrap(),
        })
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Authorization Roles Proxy Demo ===");
    
    // Create an HTTP client
    let client = ExampleHttpClient::new("https://vcenter.example.com".to_string());
    
    // Create the Roles proxy
    let roles = Roles::new(client);
    
    // Prepare a role creation specification
    let spec = CreateSpec {
        name: "CustomDeveloperRole".to_string(),
        description: "A custom role for developer operations".to_string(),
        privileges: vec![
            "VirtualMachine.Interact.PowerOn".to_string(),
            "VirtualMachine.Interact.PowerOff".to_string(),
            "VirtualMachine.Interact.Reset".to_string(),
            "VirtualMachine.Config.AddExistingDisk".to_string(),
        ],
        additional_properties_: IndexMap::new(),
    };
    
    println!("\nCreating role with specification:");
    println!("  Name: {}", spec.name);
    println!("  Description: {}", spec.description);
    println!("  Privileges: {:?}", spec.privileges);
    
    // Create the role
    match roles.create(&spec).await {
        Ok(role_id) => {
            println!("\n✅ Successfully created role with ID: {}", role_id);
        }
        Err(error) => {
            println!("\n❌ Failed to create role: {}", error);
            // In a real application, you might want to handle specific error types
            // For the demo, we'll just continue
        }
    }
    
    println!("\n=== Demo completed successfully ===");
    Ok(())
}
