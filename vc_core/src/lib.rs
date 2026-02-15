//! Core HTTP transport and session management for VMware vCenter APIs.
//!
//! This crate provides a unified, streaming-capable HTTP transport layer that can be used
//! by both VIM and Automation APIs. It centralizes authentication, session management,
//! user agent composition, and HTTP client configuration.

use std::{any::Any, sync::{Arc, OnceLock}};
use bytes::Bytes;
use reqwest::Method;
use tokio::sync::RwLock;
use thiserror::Error;

const LIB_NAME: &str = env!("CARGO_PKG_NAME");
const LIB_VERSION: &str = env!("CARGO_PKG_VERSION");
// See build.rs for the RUSTC_VERSION
const RUSTC_VERSION: &str = env!("RUSTC_VERSION");

/// The header key for the session key
const SESSION_HEADER: &str = "vmware-api-session-id";

/// Compatible API releases i.e. current and older API releases that can be negotiated with a server
pub const COMPATIBLE_API_RELEASES: [&str; 4] = ["9.0.0.0", "8.0.3.0", "8.0.2.0", "8.0.1.0"];

/// The default API version found in the OpenAPI specification
pub const API_RELEASE: &str = "9.0.0.0";

pub mod builder;
pub mod extensions;
pub mod request;
pub mod response;
pub mod structs;
pub mod bindings;

pub use builder::{ClientBuilder, ClientConfig};
// CoreClient is defined in this file, not in client.rs
pub use extensions::Extensions;
pub use extensions::ExtensionsError;
pub use request::HttpRequestBuilder;
pub use response::Response;

use crate::{bindings::{content_bytes, vim_path}, structs::{HelloSpec, LoginRequestType, ServiceContent}};
use tracing::{warn, debug};

/// Transport errors
#[derive(Debug, Error)]
pub enum TransportError {
    #[error("HTTP error {status}: {message}")]
    Http {
        status: u16,
        message: String,
        body: Option<bytes::Bytes>,
        headers: Option<reqwest::header::HeaderMap>,
    },

    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Extensions error: {0}")]
    Extensions(#[from] extensions::ExtensionsError),

    #[error("Other error: {0}")]
    Other(String),
}

// Typed helpers are provided as inherent methods on CoreClient below

pub struct ServiceContentBytes(pub Arc<Bytes>);

/// Core client implementation
#[derive(Debug)]
pub struct CoreClient {
    http_client: reqwest::Client,
    server_address: String,
    api_release: String,
    user_agent: String,
    vim_path: String,
    sm_id: String,
    session_key: Arc<RwLock<Option<String>>>,
    extensions: Extensions,
    service_content: OnceLock<Box<dyn Any + Send + Sync>>,
}

impl CoreClient {
    /// Create a new CoreClient with the given configuration
    pub async fn new(config: ClientConfig) -> Result<Self, TransportError> {
        let http_client = config.http_client.unwrap_or_else(|| {
            let mut builder = reqwest::ClientBuilder::new();
            if let Some(insecure) = config.insecure {
                if insecure {
                    builder = builder
                        .danger_accept_invalid_certs(true)
                        .danger_accept_invalid_hostnames(true);
                }
            }
            builder.build().expect("Failed to create HTTP client")
        });

        let user_agent = build_user_agent(
            config.app_name.as_deref(),
            config.app_version.as_deref(),
        );
        debug!("User agent: {}", user_agent);

        let api_release = compute_api_release(&config.api_release, &config.compatible_api_releases, &config.server_address, &http_client, &user_agent).await?;

        let vim_path = vim_path(&config.server_address, &api_release);

        let service_content_bytes = content_bytes(&http_client, &vim_path).await?;

        let sc: ServiceContent = serde_json::from_slice(&service_content_bytes)?;

        let sm_id = sc.session_manager
            .as_ref()
            .ok_or_else(|| TransportError::Other("Missing session_manager in ServiceContent".to_string()))?
            .value
            .to_string();

        let sc_bytes = ServiceContentBytes(Arc::new(service_content_bytes));

        let extensions = Extensions::new();
        extensions.get_or_init(|| sc_bytes)?;

        // TODO: vCenter prior to some of 8.0.x versions does not support single session management.
        // We need to be having VIM and Automation API sessions separately.
        let session_id = if let (Some(user_name), Some(password)) = (config.user_name, config.password)  {
            let locale = config.locale.as_deref();
            Some(authenticate_vim(&http_client, &vim_path, &user_agent, &sm_id, &user_name, &password, locale).await?)
        } else {
            None
        };

        let client = Self {
            http_client,
            server_address: config.server_address,
            api_release,
            user_agent,
            vim_path,
            sm_id,
            session_key: Arc::new(RwLock::new(session_id)),
            extensions,
            service_content: OnceLock::new(),
        };

        Ok(client)
    }

    /// Get access to the extensions for storing typed data
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use vc_core::CoreClient;
    /// # async fn example(client: CoreClient) {
    /// // Store typed data
    /// client.extensions().insert("config_value".to_string());
    /// 
    /// // Retrieve typed data
    /// let config = client.extensions().get::<String>().unwrap().unwrap();
    /// println!("Config: {}", config);
    /// 
    /// // Lazy initialization
    /// let service_content = client.extensions().get_or_init(|| {
    ///     // Expensive initialization only happens once
    ///     "ServiceContent".to_string()
    /// });
    /// # }
    /// ```
    pub fn extensions(&self) -> &Extensions {
        &self.extensions
    }

    /// Get service content internal
    pub fn get_or_init_service_content<F>(&self, f: F) -> &Box<dyn Any + Send + Sync>
    where F: FnOnce() -> Box<dyn Any + Send + Sync> {
        self.service_content.get_or_init(f)
    }

    /// Get server address
    pub fn server(&self) -> &str {
        &self.server_address
    }

    /// Get API release
    pub fn api_release(&self) -> &str {
        &self.api_release
    }

    /// Get user agent
    pub fn user_agent(&self) -> &str {
        &self.user_agent
    }

    /// Get current session key
    pub async fn vim_session_key(&self) -> Option<String> {
        self.session_key.read().await.clone()
    }

    /// Set session key
    pub async fn set_vim_session_key(&self, key: String) {
        *self.session_key.write().await = Some(key);
    }

    /// Get vim path
    pub fn vim_path(&self) -> &str {
        &self.vim_path
    }

    /// Get session manager ID
    pub fn session_manager(&self) -> &str {
        &self.sm_id
    }

    /// Create an HTTP request builder
    pub fn http_request(&self, verb: Method, url: &str) -> HttpRequestBuilder {
        HttpRequestBuilder::new(self.http_client.request(verb, url))
    }

    /// Prepare a request with authentication and user agent headers
    async fn prepare(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        let session_key = self.session_key.read().await;
        let mut request = req;
        if let Some(value) = session_key.as_ref() {
            request = request.header(SESSION_HEADER, value);
        }
        request = request.header(reqwest::header::USER_AGENT, &self.user_agent);
        request
    }

    /// Process response to update session key from headers
    async fn process_response(&self, response: reqwest::Response) -> Result<reqwest::Response, TransportError> {
        // Update session key if present in successful response
        if response.status().is_success() && response.headers().contains_key(SESSION_HEADER) {
            if let Some(header_value) = response.headers().get(SESSION_HEADER) {
                if let Ok(session_key) = header_value.to_str() {
                    *self.session_key.write().await = Some(session_key.to_string());
                }
            }
        }
        Ok(response)
    }

    /// Send a request and return a response
    pub async fn send(&self, req: HttpRequestBuilder) -> Result<Response, TransportError> {
        let prepared_req = self.prepare(req.into_inner()).await;
        let response = prepared_req.send().await?;
        let processed_response = self.process_response(response).await?;
        Ok(Response::new(processed_response))
    }

}

impl Drop for CoreClient {
    fn drop(&mut self) {
        debug!("Disposing VC Core client.");

        let session_key = Arc::clone(&self.session_key);
        let http_client = self.http_client.clone();
        let vim_path = self.vim_path.clone();
        let sm_id = self.sm_id.clone();

        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async move {
                debug!("Terminating VC session as needed.");
                let key = {
                    let session_key = session_key.read().await;
                    session_key.clone()
                };
                let Some(key) = key else {
                    debug!("No session key present. Skipping logout.");
                    return;
                };
                debug!("Session is present. Sending logout request...");

                match bindings::logout(&http_client, &vim_path, &sm_id, &key).await {
                    Ok(_) => {
                        debug!("Session logged out successfully");
                    },
                    Err(e) => {
                        warn!("Failed to logout session: {}", e);
                    }
                }
            });
        });
    }
}

async fn compute_api_release(api_release: &Option<String>, compatible_api_releases: &Option<Vec<String>>, server_address: &str, http_client: &reqwest::Client, user_agent: &String) -> Result<String, TransportError> {
    Ok(match api_release {
        Some(release) => release.clone(),
        None => {
            let releases: Vec<String> = compatible_api_releases.clone().unwrap_or_else(|| COMPATIBLE_API_RELEASES.iter().map(|s| s.to_string()).collect());
            let spec = HelloSpec {
                api_releases: &releases,
            };
            let result = bindings::hello(http_client, server_address, &user_agent, &spec).await?;
            let api_release = result.api_release;
            if api_release.is_empty() {
                warn!("Cannot negotiate compatible API release. Falling back to default API release: {API_RELEASE}", );
                return Ok(API_RELEASE.to_string());
            }
            debug!("Negotiated API release: {}", api_release);
            api_release

        }
    })
}

/// Build user agent string
fn build_user_agent(app_name: Option<&str>, app_version: Option<&str>) -> String {
    let app_name: String = if app_name.is_some() {
        app_name.unwrap().to_string()
    } else {
        get_executable_name().unwrap_or_else(|| "unknown".to_string())
    };
    let Some(appv) = app_version else {
        return format!(
            "{} ({}/{}; {}; {}; rustc/{})",
            app_name,
            LIB_NAME,
            LIB_VERSION,
            std::env::consts::OS,
            std::env::consts::ARCH,
            RUSTC_VERSION
        );
    };
    format!(
        "{}/{} ({}/{}; {}; {}; rustc/{})",
        app_name,
        appv,
        LIB_NAME,
        LIB_VERSION,
        std::env::consts::OS,
        std::env::consts::ARCH,
        RUSTC_VERSION
    )
}

/// Authenticate with the server and return the session ID
async fn authenticate_vim(http_client: &reqwest::Client, vim_path: &str, user_agent: &str, sm_id: &str, user_name: &str, password: &str, locale: Option<&str>) -> Result<String, TransportError> {
    let login_request = LoginRequestType { user_name, password, locale };
    let result = bindings::login(http_client, vim_path, user_agent, &sm_id, &login_request).await?;
    let session_id = result.1;
    Ok(session_id)
}


fn get_executable_name() -> Option<String> {
    std::env::current_exe()
        .ok()
        .as_ref()
        .and_then(|path| path.file_name())
        .and_then(|s| s.to_str())
        .map(|s| s.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
    // async fn test_lifecycle() {
    //     let client = CoreClient::new(ClientConfig {
    //         server_address: "vc8.home".to_string(),
    //         insecure: Some(true),
    //         compatible_api_releases: Some(vec!["8.0.3.0".to_string(), "8.0.2.0".to_string()]),
    //         // user_name: Some("peter@vsphere.local".to_string()),
    //         // password: Some("St3@mD3ck".to_string()),
    //         ..Default::default()
    //     }).await.unwrap();

    //     // Test extensions functionality
    //     client.extensions().get_or_init(|| "test_value".to_string()).unwrap();
        
    //     {
    //         let value = client.extensions().get::<String>().unwrap().unwrap();
    //         assert_eq!(value, "test_value");
    //     }
        
    //     // Test lazy initialization
    //     let computed = client.extensions().get_or_init(|| {
    //         "computed_value".to_string()
    //     }).unwrap().unwrap();
    //     assert_eq!(computed, "computed_value");
    // }

}
