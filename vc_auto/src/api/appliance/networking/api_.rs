// Auto-generated API structs

/// Appliance.Networking.Interfaces resource provides operations Provides information about network interface.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Interfaces<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Interfaces<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get information about a particular network interface.
    ///
    /// `GET /api/appliance/networking/interfaces/{interface_name}`
    ///
    /// Operation ID: `Appliance.Networking.Interfaces_get`
    ///
    /// ## Parameters:
    ///
    /// ### interface_name
    /// Network interface, for example, "nic0".
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.networking.interfaces`.
    ///
    ///
    /// ## Returns:
    ///
    /// Network interface information.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified interface is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self, interface_name: &str) -> C::Output<crate::api::appliance::networking::interfaces::InterfaceInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/networking/interfaces/{interface_name}")
                .path(&interface_name)
                .json(),
        )
    }

    /// Get list of available network interfaces, including those that are not yet configured.
    ///
    /// `GET /api/appliance/networking/interfaces`
    ///
    /// Operation ID: `Appliance.Networking.Interfaces_list`
    ///
    /// ## Returns:
    ///
    /// List of InterfaceInfo structures.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn list(&self) -> C::Output<Vec<crate::api::appliance::networking::interfaces::InterfaceInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/networking/interfaces")
                .json(),
        )
    }
}

/// The Appliance.Networking.NoProxy resource provides operations to configure a connection that does not need a proxy.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct NoProxy<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> NoProxy<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns servers for which no proxy configuration will be applied.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/networking/noproxy`
    ///
    /// Operation ID: `Appliance.Networking.NoProxy_get`
    ///
    /// ## Returns:
    ///
    /// List of servers for which no proxy configuration will be applied.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn get(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/networking/noproxy")
                .json(),
        )
    }

    /// Sets servers for which no proxy configuration should be applied. This operation sets environment variables. In order for this operation to take effect, a logout from appliance or a service restart is required. If IPv4 is enabled, "127.0.0.1" and "localhost" will always bypass the proxy (even if they are not explicitly configured).
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PUT /api/appliance/networking/noproxy`
    ///
    /// Operation ID: `Appliance.Networking.NoProxy_set`
    ///
    /// ## Parameters:
    ///
    /// ### servers
    /// List of strings representing servers to bypass proxy. A server can be a FQDN, IP address, FQDN:port or IP:port combinations.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn set(&self, servers: &[String]) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/networking/noproxy")
                .field("servers", &servers)
                .empty(),
        )
    }
}

/// The Appliance.Networking.Proxy resource provides operations Proxy configuration.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Proxy<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Proxy<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Deletes a proxy configuration for a specific protocol.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `DELETE /api/appliance/networking/proxy/{protocol}`
    ///
    /// Operation ID: `Appliance.Networking.Proxy_delete`
    ///
    /// ## Parameters:
    ///
    /// ### protocol
    /// ID whose proxy is to be deleted.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn delete(&self, protocol: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/appliance/networking/proxy/{protocol}")
                .path(&protocol)
                .empty(),
        )
    }

    /// Gets the proxy configuration for a specific protocol.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/networking/proxy/{protocol}`
    ///
    /// Operation ID: `Appliance.Networking.Proxy_get`
    ///
    /// ## Parameters:
    ///
    /// ### protocol
    /// The protocol whose proxy configuration is requested.
    ///
    ///
    /// ## Returns:
    ///
    /// Proxy configuration for a specific protocol.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn get(&self, protocol: &str) -> C::Output<crate::api::appliance::networking::proxy::Config> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/networking/proxy/{protocol}")
                .path(&protocol)
                .json(),
        )
    }

    /// Gets proxy configuration for all configured protocols.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/networking/proxy`
    ///
    /// Operation ID: `Appliance.Networking.Proxy_list`
    ///
    /// ## Returns:
    ///
    /// Proxy configuration for all configured protocols.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn list(&self) -> C::Output<::std::collections::BTreeMap<String, crate::api::appliance::networking::proxy::Config>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/networking/proxy")
                .json(),
        )
    }

    /// Configures which proxy server to use for the specified protocol. This operation sets environment variables for using proxy. In order for this configuration to take effect a logout / service restart is required.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PUT /api/appliance/networking/proxy/{protocol}`
    ///
    /// Operation ID: `Appliance.Networking.Proxy_set`
    ///
    /// ## Parameters:
    ///
    /// ### protocol
    /// The protocol for which proxy should be set.
    ///
    /// ### body
    /// Proxy configuration for the specific protocol.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn set(
        &self,
        protocol: &str,
        body: &crate::api::appliance::networking::proxy::Config,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/networking/proxy/{protocol}")
                .path(&protocol)
                .body(&body)
                .empty(),
        )
    }

    /// Tests a proxy configuration by testing the connection to the proxy server and test host.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/networking/proxy/{protocol}?action=test`
    ///
    /// Operation ID: `Appliance.Networking.Proxy_test`
    ///
    /// ## Parameters:
    ///
    /// ### protocol
    /// Protocol whose proxy is to be tested.
    ///
    /// ### host
    /// A hostname, IPv4 or Ipv6 address.
    ///
    /// ### config
    /// The Appliance.Networking.Proxy.Config schema defines proxy configuration.
    ///
    /// This schema was added in __vSphere API 6.7__.
    ///
    ///
    /// ## Returns:
    ///
    /// Status of proxy settings.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn test(
        &self,
        protocol: &str,
        host: &str,
        config: &crate::api::appliance::networking::proxy::Config,
    ) -> C::Output<crate::api::appliance::networking::proxy::TestResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/networking/proxy/{protocol}?action=test")
                .path(&protocol)
                .field("host", &host)
                .field("config", &config)
                .json(),
        )
    }
}

