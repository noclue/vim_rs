// Auto-generated API structs

/// This resource was added in __vSphere API 8.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Cores<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Cores<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Lists all the core files exists on storage.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// `GET /api/appliance/support-bundle/cores`
    ///
    /// Operation ID: `Appliance.Cores_list`
    ///
    /// ## Returns:
    ///
    /// List of core files details.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn list(&self) -> C::Output<Vec<crate::api::appliance::cores::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/support-bundle/cores")
                .json(),
        )
    }
}

/// The Appliance.Health resource provides operations to retrieve the appliance health information.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Health<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Health<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get health messages.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/health/{item}/messages`
    ///
    /// Operation ID: `Appliance.Health_messages`
    ///
    /// ## Parameters:
    ///
    /// ### item
    /// ID of the data item
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.health`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of the health messages
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: Unknown health item
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn messages(&self, item: &str) -> C::Output<Vec<crate::api::appliance::Notification>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/health/{item}/messages")
                .path(&item)
                .json(),
        )
    }
}

/// This resource is deprecated as of __vSphere API 9.1.0.0__. The DB health check tool has been removed from 9.0 release.
///
/// The Appliance.HealthCheckSettings resource provides operations to enable/disable health check settings in vCenter Server.
///
/// This resource was added in __vSphere API 7.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct HealthCheckSettings<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> HealthCheckSettings<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Get health settings for vCenter Server.
    ///
    /// This operation was added in __vSphere API 7.0.0.1__.
    ///
    /// `GET /api/appliance/health/settings`
    ///
    /// Operation ID: `Appliance.HealthCheckSettings_get`
    ///
    /// ## Returns:
    ///
    /// health settings.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    #[deprecated]
    pub fn get(&self) -> C::Output<crate::api::appliance::health_check_settings::SettingSpec> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/health/settings")
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Set health settings based on provided healthSpec
    ///
    /// This operation was added in __vSphere API 7.0.0.1__.
    ///
    /// `PATCH /api/appliance/health/settings`
    ///
    /// Operation ID: `Appliance.HealthCheckSettings_update`
    ///
    /// ## Parameters:
    ///
    /// ### body
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: Error!
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    #[deprecated]
    pub fn update(
        &self,
        body: &crate::api::appliance::health_check_settings::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/appliance/health/settings")
                .body(&body)
                .empty(),
        )
    }
}

/// The Appliance.LocalAccounts resource provides operations to manage local user account.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LocalAccounts<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LocalAccounts<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Create a new local user account.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/local-accounts`
    ///
    /// Operation ID: `Appliance.LocalAccounts_create`
    ///
    /// ## Parameters:
    ///
    /// ### username
    /// User login name
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.local_accounts`.
    ///
    /// ### config
    /// The Appliance.LocalAccounts.Config schema defines the information required for the account.
    ///
    /// This schema was added in __vSphere API 6.7__.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** If an account already exists
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** If a username is invalid (username is validated against [a-zA-Z0-9][a-zA-Z0-9\-\.@]*[a-zA-Z0-9] pattern)
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn create(
        &self,
        username: &str,
        config: &crate::api::appliance::local_accounts::Config,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/local-accounts")
                .field("username", &username)
                .field("config", &config)
                .empty(),
        )
    }

    /// Delete a local user account.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `DELETE /api/appliance/local-accounts/{username}`
    ///
    /// Operation ID: `Appliance.LocalAccounts_delete`
    ///
    /// ## Parameters:
    ///
    /// ### username
    /// User login name
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.local_accounts`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the account is not found
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn delete(&self, username: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/appliance/local-accounts/{username}")
                .path(&username)
                .empty(),
        )
    }

    /// Get the local user account information.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/local-accounts/{username}`
    ///
    /// Operation ID: `Appliance.LocalAccounts_get`
    ///
    /// ## Parameters:
    ///
    /// ### username
    /// User login name
    ///
    ///
    /// ## Returns:
    ///
    /// Local user account information
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the account is not found
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self, username: &str) -> C::Output<crate::api::appliance::local_accounts::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/local-accounts/{username}")
                .path(&username)
                .json(),
        )
    }

    /// Get a list of the local user accounts.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/local-accounts`
    ///
    /// Operation ID: `Appliance.LocalAccounts_list`
    ///
    /// ## Returns:
    ///
    /// List of identifiers
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.appliance.local_accounts`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/local-accounts")
                .json(),
        )
    }

    /// Set local user account properties.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PUT /api/appliance/local-accounts/{username}`
    ///
    /// Operation ID: `Appliance.LocalAccounts_set`
    ///
    /// ## Parameters:
    ///
    /// ### username
    /// User login name
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.local_accounts`.
    ///
    /// ### body
    /// User configuration
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the account is not found
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn set(
        &self,
        username: &str,
        body: &crate::api::appliance::local_accounts::Config,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/local-accounts/{username}")
                .path(&username)
                .body(&body)
                .empty(),
        )
    }

    /// Update selected fields in local user account properties.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PATCH /api/appliance/local-accounts/{username}`
    ///
    /// Operation ID: `Appliance.LocalAccounts_update`
    ///
    /// ## Parameters:
    ///
    /// ### username
    /// User login name
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.local_accounts`.
    ///
    /// ### body
    /// User configuration
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the account is not found
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn update(
        &self,
        username: &str,
        body: &crate::api::appliance::local_accounts::UpdateConfig,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/appliance/local-accounts/{username}")
                .path(&username)
                .body(&body)
                .empty(),
        )
    }
}

/// Appliance.Monitoring resource provides operations Get and list monitoring data for requested item.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Monitoring<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Monitoring<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get monitored item info
    ///
    /// `GET /api/appliance/monitoring/{statId}`
    ///
    /// Operation ID: `Appliance.Monitoring_get`
    ///
    /// ## Parameters:
    ///
    /// ### stat_id
    /// statistic item id
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.monitoring`.
    ///
    ///
    /// ## Returns:
    ///
    /// MonitoredItem structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self, stat_id: &str) -> C::Output<crate::api::appliance::monitoring::MonitoredItem> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/monitoring/{statId}")
                .path(&stat_id)
                .json(),
        )
    }

    /// Get monitored items list
    ///
    /// `GET /api/appliance/monitoring`
    ///
    /// Operation ID: `Appliance.Monitoring_list`
    ///
    /// ## Returns:
    ///
    /// list of names
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn list(&self) -> C::Output<Vec<crate::api::appliance::monitoring::MonitoredItem>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/monitoring")
                .json(),
        )
    }

    /// Get monitoring data.
    ///
    /// `GET /api/appliance/monitoring/query`
    ///
    /// Operation ID: `Appliance.Monitoring_query`
    ///
    /// ## Parameters:
    ///
    /// ### item
    /// MonitoredItemDataRequest Structure
    ///
    /// ### names
    /// monitored item IDs Ex: CPU, MEMORY
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.appliance.monitoring`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.appliance.monitoring`.
    ///
    ///
    /// ## Returns:
    ///
    /// list of MonitoredItemData structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn query(
        &self,
        item: &crate::api::appliance::monitoring::MonitoredItemDataRequest,
        names: &[String],
    ) -> C::Output<Vec<crate::api::appliance::monitoring::MonitoredItemData>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/monitoring/query")
                .query("item", &item)
                .query("names", &names)
                .json(),
        )
    }
}

/// The Appliance.Networking resource provides operations Get Network configurations.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Networking<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Networking<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Changes the Hostname/IP of the management network of vCenter appliance. The Hostname/IP change invokes the PNID change process which involves LDAP entry modification, updating registry entries, configuration files modification and network configuration changes. vCenter server is expected to be down for few minutes during these changes
    ///
    /// This operation was added in __vSphere API 6.7.3__.
    ///
    /// `POST /api/appliance/networking?action=change&vmw-task=true`
    ///
    /// Operation ID: `Appliance.Networking_change$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Information required to change the hostname.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Unsupported*** if it's not embedded node
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if passed arguments are invalid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if another change task is in progress
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user is not authenticated.
    pub fn change_task(
        &self,
        body: &crate::api::appliance::networking::ChangeSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/networking?action=change&vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// Get Networking information for all configured interfaces.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/networking`
    ///
    /// Operation ID: `Appliance.Networking_get`
    ///
    /// ## Returns:
    ///
    /// The Map of network configuration info for all interfaces.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn get(&self) -> C::Output<crate::api::appliance::networking::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/networking")
                .json(),
        )
    }

    /// Reset and restarts network configuration on all interfaces, also this will renew the DHCP lease for DHCP IP address.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/networking?action=reset`
    ///
    /// Operation ID: `Appliance.Networking_reset`
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn reset(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/networking?action=reset")
                .empty(),
        )
    }

    /// Enable or Disable ipv6 on all interfaces
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PATCH /api/appliance/networking`
    ///
    /// Operation ID: `Appliance.Networking_update`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// update spec with optional boolean value
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn update(
        &self,
        body: &crate::api::appliance::networking::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/appliance/networking")
                .body(&body)
                .empty(),
        )
    }
}

/// Appliance.Ntp resource provides operations Gets NTP configuration status and tests connection to ntp servers.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Ntp<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Ntp<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get the NTP configuration status. If you run the 'timesync.get' command, you can retrieve the current time synchronization method (NTP- or VMware Tools-based). The 'ntp' command always returns the NTP server information, even when the time synchronization mode is not set to NTP. If the time synchronization mode is not NTP-based, the NTP server status is displayed as down.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/ntp`
    ///
    /// Operation ID: `Appliance.Ntp_get`
    ///
    /// ## Returns:
    ///
    /// List of NTP servers.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/ntp")
                .json(),
        )
    }

    /// Set NTP servers. This method updates old NTP servers from configuration and sets the input NTP servers in the configuration. If NTP based time synchronization is used internally, the NTP daemon will be restarted to reload given NTP configuration. In case NTP based time synchronization is not used, this method only replaces servers in the NTP configuration.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PUT /api/appliance/ntp`
    ///
    /// Operation ID: `Appliance.Ntp_set`
    ///
    /// ## Parameters:
    ///
    /// ### servers
    /// List of host names or ip addresses of ntp servers.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn set(&self, servers: &[String]) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/ntp")
                .field("servers", &servers)
                .empty(),
        )
    }

    /// Test the connection to a list of ntp servers.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/ntp?action=test`
    ///
    /// Operation ID: `Appliance.Ntp_test`
    ///
    /// ## Parameters:
    ///
    /// ### servers
    /// List of host names or IP addresses of NTP servers.
    ///
    ///
    /// ## Returns:
    ///
    /// List of test run statuses.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn test(&self, servers: &[String]) -> C::Output<Vec<crate::api::appliance::ntp::TestRunStatus>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/ntp?action=test")
                .field("servers", &servers)
                .json(),
        )
    }
}

/// The Appliance.Recovery resource provides operations to invoke an appliance recovery (backup and restore).
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Recovery<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Recovery<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gets the properties of the appliance Recovery subsystem.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/recovery`
    ///
    /// Operation ID: `Appliance.Recovery_get`
    ///
    /// ## Returns:
    ///
    /// Structure containing the properties of the Recovery subsystem.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn get(&self) -> C::Output<crate::api::appliance::recovery::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/recovery")
                .json(),
        )
    }
}

/// The Service resource provides operations to manage a single/set of appliance services.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Services<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Services<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the state of a service.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/services/{service}`
    ///
    /// Operation ID: `Appliance.Services_get`
    ///
    /// ## Parameters:
    ///
    /// ### service
    /// identifier of the service whose state is being queried.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.services`.
    ///
    ///
    /// ## Returns:
    ///
    /// Service Info structure.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service associated with service does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any other error occurs during the execution of the operation.
    pub fn get(&self, service: &str) -> C::Output<crate::api::appliance::services::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/services/{service}")
                .path(&service)
                .json(),
        )
    }

    /// Lists details of vCenter services.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/services`
    ///
    /// Operation ID: `Appliance.Services_list`
    ///
    /// ## Returns:
    ///
    /// Map of service identifiers to service Info structures.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.appliance.services`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn list(&self) -> C::Output<::std::collections::BTreeMap<String, crate::api::appliance::services::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/services")
                .json(),
        )
    }

    /// Restarts a service
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/services/{service}?action=restart`
    ///
    /// Operation ID: `Appliance.Services_restart`
    ///
    /// ## Parameters:
    ///
    /// ### service
    /// identifier of the service to restart
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.services`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the operation is denied in the current state of the service. If a stop or start operation is in progress, issuing a restart operation will lead to this error.
    ///
    /// if a restart operation is issued on a service which has startup type StartupType#DISABLED
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service associated with service does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.TimedOut*** if any timeout occurs during the execution of the restart operation.
    ///
    /// ***Vapi.Std.Errors.Error*** if any other error occurs during the execution of the operation.
    pub fn restart(&self, service: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/services/{service}?action=restart")
                .path(&service)
                .empty(),
        )
    }

    /// Starts a service
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/services/{service}?action=start`
    ///
    /// Operation ID: `Appliance.Services_start`
    ///
    /// ## Parameters:
    ///
    /// ### service
    /// identifier of the service to start
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.services`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the operation is denied in the current state of the service. If a stop or restart operation is in progress, the start operation will not be allowed.
    ///
    /// if start operation is issued on a service which has startup type StartupType#DISABLED.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service associated with service does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.TimedOut*** if any timeout occurs during the execution of the start operation. Timeout occurs when the service takes longer than StartTimeout to start.
    ///
    /// ***Vapi.Std.Errors.Error*** if any other error occurs during the execution of the operation.
    pub fn start(&self, service: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/services/{service}?action=start")
                .path(&service)
                .empty(),
        )
    }

    /// Stops a service
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/services/{service}?action=stop`
    ///
    /// Operation ID: `Appliance.Services_stop`
    ///
    /// ## Parameters:
    ///
    /// ### service
    /// identifier of the service to stop
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.services`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the operation is denied in the current state of the service. If a stop operation is in progress, issuing another stop operation will lead to this error.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service associated with service does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any other error occurs during the execution of the operation.
    pub fn stop(&self, service: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/services/{service}?action=stop")
                .path(&service)
                .empty(),
        )
    }
}

/// Appliance.Shutdown resource provides operations Performs reboot/shutdown operations on appliance.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Shutdown<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Shutdown<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Cancel pending shutdown action.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/shutdown?action=cancel`
    ///
    /// Operation ID: `Appliance.Shutdown_cancel`
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn cancel(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/shutdown?action=cancel")
                .empty(),
        )
    }

    /// Get details about the pending shutdown action.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/shutdown`
    ///
    /// Operation ID: `Appliance.Shutdown_get`
    ///
    /// ## Returns:
    ///
    /// Configuration of pending shutdown action.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::shutdown::ShutdownConfig> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/shutdown")
                .json(),
        )
    }

    /// Power off the appliance.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/shutdown?action=poweroff`
    ///
    /// Operation ID: `Appliance.Shutdown_poweroff`
    ///
    /// ## Parameters:
    ///
    /// ### delay
    /// Minutes after which poweroff should start. If 0 is specified, poweroff will start immediately.
    ///
    /// ### reason
    /// Reason for peforming poweroff.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn poweroff(
        &self,
        delay: i64,
        reason: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/shutdown?action=poweroff")
                .field("delay", &delay)
                .field("reason", &reason)
                .empty(),
        )
    }

    /// Reboot the appliance.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/shutdown?action=reboot`
    ///
    /// Operation ID: `Appliance.Shutdown_reboot`
    ///
    /// ## Parameters:
    ///
    /// ### delay
    /// Minutes after which reboot should start. If 0 is specified, reboot will start immediately.
    ///
    /// ### reason
    /// Reason for peforming reboot.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn reboot(
        &self,
        delay: i64,
        reason: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/shutdown?action=reboot")
                .field("delay", &delay)
                .field("reason", &reason)
                .empty(),
        )
    }
}

/// The Appliance.SupportBundle resource provides operations to create support bundle, list and delete generated support bundle.
///
/// This resource was added in __vSphere API 7.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SupportBundle<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SupportBundle<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Create a support bundle.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// `POST /api/appliance/support-bundle?vmw-task=true`
    ///
    /// Operation ID: `Appliance.SupportBundle_create$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** If already a support bundle task is in progress.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn create_task(
        &self,
        body: &crate::api::appliance::support_bundle::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/support-bundle?vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// Deletes the support bundle.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// `DELETE /api/appliance/support-bundle/{id}`
    ///
    /// Operation ID: `Appliance.SupportBundle_delete`
    ///
    /// ## Parameters:
    ///
    /// ### id
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.supportbundle`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If support bundle Not Found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn delete(&self, id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/appliance/support-bundle/{id}")
                .path(&id)
                .empty(),
        )
    }

    /// Get list of support-bundles generated.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// `GET /api/appliance/support-bundle`
    ///
    /// Operation ID: `Appliance.SupportBundle_list`
    ///
    /// ## Returns:
    ///
    /// List of support bundle details.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn list(&self, options: &crate::api::appliance::support_bundle::ListOptions) -> C::Output<crate::api::appliance::support_bundle::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/support-bundle")
                .query("iteration", &options.iteration)
                .query("filter", &options.filter)
                .json(),
        )
    }
}

/// Appliance.Timesync resource provides operations Performs time synchronization configuration.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Timesync<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Timesync<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get time synchronization mode.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/timesync`
    ///
    /// Operation ID: `Appliance.Timesync_get`
    ///
    /// ## Returns:
    ///
    /// Time synchronization mode.
    ///
    /// Possible values:
    ///   - `DISABLED`: Time synchronization is disabled.
    ///   - `NTP`: NTP-based time synchronization.
    ///   - `HOST`: VMware Tool-based time synchronization.
    ///
    ///
    /// For more information see: *Appliance.Timesync.TimeSyncMode*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::timesync::TimeSyncMode> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/timesync")
                .json(),
        )
    }

    /// Set time synchronization mode.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PUT /api/appliance/timesync`
    ///
    /// Operation ID: `Appliance.Timesync_set`
    ///
    /// ## Parameters:
    ///
    /// ### mode
    /// Time synchronization mode.
    ///
    /// Possible values:
    ///   - `DISABLED`: Time synchronization is disabled.
    ///   - `NTP`: NTP-based time synchronization.
    ///   - `HOST`: VMware Tool-based time synchronization.
    ///
    ///
    /// For more information see: *Appliance.Timesync.TimeSyncMode*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn set(
        &self,
        mode: &crate::api::appliance::timesync::TimeSyncMode,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/timesync")
                .field("mode", &mode)
                .empty(),
        )
    }
}

/// The Appliance.Update resource provides operations to get the status of the appliance update.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Update<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Update<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Request the cancellation the update operation that is currently in progress.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/update?action=cancel`
    ///
    /// Operation ID: `Appliance.Update_cancel`
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: Current task is not cancellable
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn cancel(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/update?action=cancel")
                .empty(),
        )
    }

    /// Gets the current status of the appliance update.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/update`
    ///
    /// Operation ID: `Appliance.Update_get`
    ///
    /// ## Returns:
    ///
    /// Info structure containing the status information about the appliance.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::update::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/update")
                .json(),
        )
    }
}

