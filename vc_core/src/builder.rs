//! Client builder and configuration

use crate::{CoreClient, TransportError};
// Removed unused import

/// Client configuration
#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub server_address: String,
    pub api_release: Option<String>,
    pub compatible_api_releases: Option<Vec<String>>,
    pub http_client: Option<reqwest::Client>,
    pub insecure: Option<bool>,
    pub app_name: Option<String>,
    pub app_version: Option<String>,
    pub user_name: Option<String>,
    pub password: Option<String>,
    pub locale: Option<String>,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            server_address: String::new(),
            api_release: None,
            compatible_api_releases: None,
            http_client: None,
            insecure: None,
            app_name: None,
            app_version: None,
            user_name: None,
            password: None,
            locale: None,
        }
    }
}

/// Client builder
pub struct ClientBuilder {
    config: ClientConfig,
}

impl ClientBuilder {
    /// Create a new client builder
    pub fn new(server_address: &str) -> Self {
        Self {
            config: ClientConfig {
                server_address: server_address.to_string(),
                ..Default::default()
            },
        }
    }

    /// Set the API release version. This will suppress release negotiation with the server and
    /// use the provided version instead. Use this with caution as the server will reject the
    /// request if the version is not known to the server e.g. 8.0.2.0 server will reject 8.0.3.0
    /// requests. API release numbers are opaque strings and should not be compared to each other or
    /// parsed to infer compatibility.
    pub fn api_release(mut self, release: &str) -> Self {
        self.config.api_release = Some(release.to_string());
        self
    }

    /// Set compatible API releases for negotiation. The default is set from the openapi spec.
    /// Setting this manually can narrow the set of API Releases that can be negotiated with the
    /// server. This is useful to lock to the tested API Releases and limit the logic necessary to
    /// handle old and new servers. One can alternatively set `api_release` to a specific version to
    /// avoid negotiation altogether.
    pub fn compatible_api_releases(mut self, releases: Vec<&str>) -> Self {
        self.config.compatible_api_releases = Some(
            releases.iter().map(|s| s.to_string()).collect()
        );
        self
    }

    /// Set a custom HTTP client
    pub fn http_client(mut self, client: reqwest::Client) -> Self {
        self.config.http_client = Some(client);
        self
    }

    /// Enable insecure mode (disable TLS verification)
    pub fn insecure(mut self, insecure: bool) -> Self {
        self.config.insecure = Some(insecure);
        self
    }

    /// Set application name and version
    pub fn app_details(mut self, name: &str, version: &str) -> Self {
        self.config.app_name = Some(name.to_string());
        self.config.app_version = Some(version.to_string());
        self
    }

    /// Set basic authentication credentials
    pub fn basic_auth(mut self, username: &str, password: &str) -> Self {
        self.config.user_name = Some(username.to_string());
        self.config.password = Some(password.to_string());
        self
    }

    /// Set locale
    pub fn locale(mut self, locale: &str) -> Self {
        self.config.locale = Some(locale.to_string());
        self
    }

    /// Build the client
    pub async fn build(self) -> Result<std::sync::Arc<CoreClient>, TransportError> {
        let client = CoreClient::new(self.config).await?;
        Ok(std::sync::Arc::new(client))
    }
}
