// Auto-generated API structs

/// Appliance.Networking.Dns.Domains resource provides operations DNS search domains.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Domains<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Domains<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Add domain to DNS search domains.
    ///
    /// `POST /api/appliance/networking/dns/domains`
    ///
    /// Operation ID: `Appliance.Networking.Dns.Domains_add`
    ///
    /// ## Parameters:
    ///
    /// ### domain
    /// Domain to add.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn add(&self, domain: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/networking/dns/domains")
                .field("domain", &domain)
                .empty(),
        )
    }

    /// Get list of DNS search domains.
    ///
    /// `GET /api/appliance/networking/dns/domains`
    ///
    /// Operation ID: `Appliance.Networking.Dns.Domains_list`
    ///
    /// ## Returns:
    ///
    /// List of domains.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/networking/dns/domains")
                .json(),
        )
    }

    /// Set DNS search domains.
    ///
    /// `PUT /api/appliance/networking/dns/domains`
    ///
    /// Operation ID: `Appliance.Networking.Dns.Domains_set`
    ///
    /// ## Parameters:
    ///
    /// ### domains
    /// List of domains.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn set(&self, domains: &[String]) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/networking/dns/domains")
                .field("domains", &domains)
                .empty(),
        )
    }
}

/// Appliance.Networking.Dns.Hostname resource provides operations Performs operations on Fully Qualified Doman Name.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Hostname<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Hostname<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get the Fully Qualified Doman Name.
    ///
    /// `GET /api/appliance/networking/dns/hostname`
    ///
    /// Operation ID: `Appliance.Networking.Dns.Hostname_get`
    ///
    /// ## Returns:
    ///
    /// FQDN.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/networking/dns/hostname")
                .json(),
        )
    }

    /// Set the Fully Qualified Domain Name.
    ///
    /// `PUT /api/appliance/networking/dns/hostname`
    ///
    /// Operation ID: `Appliance.Networking.Dns.Hostname_set`
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// FQDN.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn set(&self, name: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/networking/dns/hostname")
                .field("name", &name)
                .empty(),
        )
    }

    /// Test the Fully Qualified Domain Name.
    ///
    /// `POST /api/appliance/networking/dns/hostname?action=test`
    ///
    /// Operation ID: `Appliance.Networking.Dns.Hostname_test`
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// FQDN.
    ///
    ///
    /// ## Returns:
    ///
    /// FQDN status
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn test(&self, name: &str) -> C::Output<crate::api::appliance::networking::dns::hostname::TestStatusInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/networking/dns/hostname?action=test")
                .field("name", &name)
                .json(),
        )
    }
}

/// Appliance.Networking.Dns.Servers resource provides operations DNS server configuration.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Servers<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Servers<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Add a DNS server. This method fails if mode argument is "dhcp"
    ///
    /// `POST /api/appliance/networking/dns/servers`
    ///
    /// Operation ID: `Appliance.Networking.Dns.Servers_add`
    ///
    /// ## Parameters:
    ///
    /// ### server
    /// DNS server.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn add(&self, server: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/networking/dns/servers")
                .field("server", &server)
                .empty(),
        )
    }

    /// Get DNS server configuration.
    ///
    /// `GET /api/appliance/networking/dns/servers`
    ///
    /// Operation ID: `Appliance.Networking.Dns.Servers_get`
    ///
    /// ## Returns:
    ///
    /// DNS server configuration.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::networking::dns::servers::DnsServerConfig> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/networking/dns/servers")
                .json(),
        )
    }

    /// Set the DNS server configuration. If you set the mode argument to "DHCP", a DHCP refresh is forced.
    ///
    /// `PUT /api/appliance/networking/dns/servers`
    ///
    /// Operation ID: `Appliance.Networking.Dns.Servers_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// DNS server configuration.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn set(
        &self,
        body: &crate::api::appliance::networking::dns::servers::DnsServerConfig,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/networking/dns/servers")
                .body(&body)
                .empty(),
        )
    }

    /// Test if dns servers are reachable.
    ///
    /// `POST /api/appliance/networking/dns/servers?action=test`
    ///
    /// Operation ID: `Appliance.Networking.Dns.Servers_test`
    ///
    /// ## Parameters:
    ///
    /// ### servers
    /// DNS servers.
    ///
    ///
    /// ## Returns:
    ///
    /// DNS reacable status
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn test(&self, servers: &[String]) -> C::Output<crate::api::appliance::networking::dns::servers::TestStatusInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/networking/dns/servers?action=test")
                .field("servers", &servers)
                .json(),
        )
    }
}

