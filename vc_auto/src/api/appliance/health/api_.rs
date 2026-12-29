// Auto-generated API structs

/// Appliance.Health.Applmgmt resource provides operations Get health status of applmgmt services.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Applmgmt<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Applmgmt<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get health status of applmgmt services.
    ///
    /// `GET /api/appliance/health/applmgmt`
    ///
    /// Operation ID: `Appliance.Health.Applmgmt_get`
    ///
    /// ## Returns:
    ///
    /// health status
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/health/applmgmt")
                .json(),
        )
    }
}

/// Appliance.Health.Certificates resource provides operations Get vCenter certificates health.
///
/// This resource was added in __vSphere API 9.1.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Certificates<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Certificates<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get certificates health.
    ///
    /// This operation was added in __vSphere API 9.1.2.0__.
    ///
    /// `GET /api/appliance/health/certificates`
    ///
    /// Operation ID: `Appliance.Health.Certificates_get`
    ///
    /// ## Returns:
    ///
    /// vCenter certificates health.
    ///
    /// Possible values:
    ///   - `orange`: Some of the certificates are expiring within 30 days
    ///   - `gray`: No data is available for some of the certificates.
    ///   - `green`: Certificates are valid.
    ///   - `red`: Some of the certificates had expired.
    ///
    ///
    /// For more information see: *Appliance.Health.Certificates.HealthLevel*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::health::certificates::HealthLevel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/health/certificates")
                .json(),
        )
    }
}

/// This resource is deprecated as of __vSphere API 9.1.0.0__. The DB health check tool has been removed from 9.0 release.
///
/// The Appliance.Health.Database resource provides operations to retrieve the health status of the vcdb.
///
/// This resource was added in __vSphere API 7.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Database<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Database<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Returns the health status of the database.
    ///
    /// This operation was added in __vSphere API 7.0.0.1__.
    ///
    /// `GET /api/appliance/health/database`
    ///
    /// Operation ID: `Appliance.Health.Database_get`
    ///
    /// ## Returns:
    ///
    /// Health status of the database
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: if issue in retrieving health of the database
    #[deprecated]
    pub fn get(&self) -> C::Output<crate::api::appliance::health::database::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/health/database")
                .json(),
        )
    }
}

/// Appliance.Health.Databasestorage resource provides operations Get database storage health.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Databasestorage<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Databasestorage<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get database storage health.
    ///
    /// `GET /api/appliance/health/database-storage`
    ///
    /// Operation ID: `Appliance.Health.Databasestorage_get`
    ///
    /// ## Returns:
    ///
    /// Database storage health
    ///
    /// Possible values:
    ///   - `orange`: The service health is degraded. The service might have serious problems.
    ///   - `gray`: No health data is available for this service.
    ///   - `green`: The service is healthy.
    ///   - `red`: The service is unavaiable, not functioning properly, or will stop functioning soon.
    ///   - `yellow`: The service is healthy but experiencing some problems.
    ///
    ///
    /// For more information see: *Appliance.Health.Databasestorage.HealthLevel*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::health::databasestorage::HealthLevel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/health/database-storage")
                .json(),
        )
    }
}

/// Appliance.Health.Load resource provides operations Get load health.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Load<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Load<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get load health.
    ///
    /// `GET /api/appliance/health/load`
    ///
    /// Operation ID: `Appliance.Health.Load_get`
    ///
    /// ## Returns:
    ///
    /// Load health.
    ///
    /// Possible values:
    ///   - `orange`: The service health is degraded. The service might have serious problems.
    ///   - `gray`: No health data is available for this service.
    ///   - `green`: Service is healthy.
    ///   - `red`: The service is unavaiable, not functioning properly, or will stop functioning soon.
    ///   - `yellow`: The service is healthy state, but experiencing some levels of problems.
    ///
    ///
    /// For more information see: *Appliance.Health.Load.HealthLevel*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::health::load::HealthLevel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/health/load")
                .json(),
        )
    }
}

/// Appliance.Health.Mem resource provides operations Get memory health.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Mem<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Mem<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get memory health.
    ///
    /// `GET /api/appliance/health/mem`
    ///
    /// Operation ID: `Appliance.Health.Mem_get`
    ///
    /// ## Returns:
    ///
    /// Memory health.
    ///
    /// Possible values:
    ///   - `orange`: The service health is degraded. The service might have serious problems
    ///   - `gray`: No health data is available for this service.
    ///   - `green`: Service is healthy.
    ///   - `red`: The service is unavaiable, not functioning properly, or will stop functioning soon.
    ///   - `yellow`: The service is healthy state, but experiencing some levels of problems.
    ///
    ///
    /// For more information see: *Appliance.Health.Mem.HealthLevel*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::health::mem::HealthLevel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/health/mem")
                .json(),
        )
    }
}

/// Appliance.Health.Services resource provides operations Get vCenter Services overall health.
///
/// This resource was added in __vSphere API 9.1.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Services<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Services<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get vCenter services overall health.
    ///
    /// This operation was added in __vSphere API 9.1.2.0__.
    ///
    /// `GET /api/appliance/health/services`
    ///
    /// Operation ID: `Appliance.Health.Services_get`
    ///
    /// ## Returns:
    ///
    /// Services health.
    ///
    /// Possible values:
    ///   - `orange`: The health is degraded for some of the services. The services might have serious problems
    ///   - `gray`: No health data is available for services.
    ///   - `green`: Services are healthy.
    ///   - `red`: Some of the services are unhealthy.
    ///
    ///
    /// For more information see: *Appliance.Health.Services.HealthLevel*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::health::services::HealthLevel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/health/services")
                .json(),
        )
    }
}

/// Appliance.Health.Softwarepackages resource provides operations Get information on available software updates available in remote VUM repository.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Softwarepackages<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Softwarepackages<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get information on available software updates available in the remote vSphere Update Manager repository. Red indicates that security updates are available. Orange indicates that non-security updates are available. Green indicates that there are no updates available. Gray indicates that there was an error retreiving information on software updates.
    ///
    /// `GET /api/appliance/health/software-packages`
    ///
    /// Operation ID: `Appliance.Health.Softwarepackages_get`
    ///
    /// ## Returns:
    ///
    /// software updates available.
    ///
    /// Possible values:
    ///   - `orange`: The service health is degraded. The service might have serious problems.
    ///   - `gray`: No health data is available for this service.
    ///   - `green`: Service is healthy.
    ///   - `red`: The service is unavaiable, not functioning properly, or will stop functioning soon.
    ///   - `yellow`: The service is healthy state, but experiencing some levels of problems.
    ///
    ///
    /// For more information see: *Appliance.Health.Softwarepackages.HealthLevel*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::health::softwarepackages::HealthLevel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/health/software-packages")
                .json(),
        )
    }
}

/// Appliance.Health.Storage resource provides operations Get storage health.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Storage<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Storage<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get storage health.
    ///
    /// `GET /api/appliance/health/storage`
    ///
    /// Operation ID: `Appliance.Health.Storage_get`
    ///
    /// ## Returns:
    ///
    /// Storage health.
    ///
    /// Possible values:
    ///   - `orange`: The service health is degraded. The service might have serious problems.
    ///   - `gray`: No health data is available for this service.
    ///   - `green`: Service is healthy.
    ///   - `red`: The service is unavaiable, not functioning properly, or will stop functioning soon.
    ///   - `yellow`: The service is healthy state, but experiencing some levels of problems.
    ///
    ///
    /// For more information see: *Appliance.Health.Storage.HealthLevel*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::health::storage::HealthLevel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/health/storage")
                .json(),
        )
    }
}

/// Appliance.Health.Swap resource provides operations Get swap health.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Swap<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Swap<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get swap health.
    ///
    /// `GET /api/appliance/health/swap`
    ///
    /// Operation ID: `Appliance.Health.Swap_get`
    ///
    /// ## Returns:
    ///
    /// Swap health
    ///
    /// Possible values:
    ///   - `orange`: The service health is degraded. The service might have serious problems.
    ///   - `gray`: No health data is available for this service.
    ///   - `green`: Service is healthy.
    ///   - `red`: The service is unavaiable, not functioning properly, or will stop functioning soon.
    ///   - `yellow`: The service is healthy state, but experiencing some levels of problems.
    ///
    ///
    /// For more information see: *Appliance.Health.Swap.HealthLevel*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::health::swap::HealthLevel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/health/swap")
                .json(),
        )
    }
}

/// Appliance.Health.System resource provides operations Get overall health of the system.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct System<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> System<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get overall health of system.
    ///
    /// `GET /api/appliance/health/system`
    ///
    /// Operation ID: `Appliance.Health.System_get`
    ///
    /// ## Returns:
    ///
    /// System health
    ///
    /// Possible values:
    ///   - `orange`: The service health is degraded. The service might have serious problems.
    ///   - `gray`: No health data is available for this service.
    ///   - `green`: Service is healthy.
    ///   - `red`: The service is unavaiable, not functioning properly, or will stop functioning soon.
    ///   - `yellow`: The service is healthy state, but experiencing some levels of problems.
    ///
    ///
    /// For more information see: *Appliance.Health.System.HealthLevel*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::health::system::HealthLevel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/health/system")
                .json(),
        )
    }

    /// Get last check timestamp of the health of the system.
    ///
    /// `GET /api/appliance/health/system/lastcheck`
    ///
    /// Operation ID: `Appliance.Health.System_lastcheck`
    ///
    /// ## Returns:
    ///
    /// System health last check timestamp
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn lastcheck(&self) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/health/system/lastcheck")
                .json(),
        )
    }
}

