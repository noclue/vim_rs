// Auto-generated API structs

/// The Appliance.System.CryptoHash resource provides operations to switch systems global crypto one-way hash algorithms.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct CryptoHash<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> CryptoHash<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get current system crypto one-way hash settings.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `GET /api/appliance/system/crypto-hash`
    ///
    /// Operation ID: `Appliance.System.CryptoHash_get`
    ///
    /// ## Returns:
    ///
    /// Current one-way hash settings.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::system::crypto_hash::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/system/crypto-hash")
                .json(),
        )
    }
}

/// Appliance.System.Storage resource provides operations Appliance storage configuration
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Storage<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Storage<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get disk to partition mapping.
    ///
    /// `GET /api/appliance/system/storage`
    ///
    /// Operation ID: `Appliance.System.Storage_list`
    ///
    /// ## Returns:
    ///
    /// list of mapping items
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn list(&self) -> C::Output<Vec<crate::api::appliance::system::storage::StorageMapping>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/system/storage")
                .json(),
        )
    }

    /// Resize all partitions to 100 percent of disk size.
    ///
    /// `POST /api/appliance/system/storage?action=resize`
    ///
    /// Operation ID: `Appliance.System.Storage_resize`
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn resize(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/system/storage?action=resize")
                .empty(),
        )
    }

    /// Resize all partitions to 100 percent of disk size.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/system/storage?action=resize-ex`
    ///
    /// Operation ID: `Appliance.System.Storage_resizeEx`
    ///
    /// ## Returns:
    ///
    /// List of the partitions with the size before and after resizing
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn resize_ex(&self) -> C::Output<::std::collections::BTreeMap<String, crate::api::appliance::system::storage::StorageChange>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/system/storage?action=resize-ex")
                .json(),
        )
    }
}

/// Appliance.System.Time resource provides operations Gets system time.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Time<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Time<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get system time.
    ///
    /// `GET /api/appliance/system/time`
    ///
    /// Operation ID: `Appliance.System.Time_get`
    ///
    /// ## Returns:
    ///
    /// System time
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::system::time::SystemTimeStruct> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/system/time")
                .json(),
        )
    }
}

/// Appliance.System.Uptime resource provides operations Get the system uptime.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Uptime<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Uptime<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get the system uptime.
    ///
    /// `GET /api/appliance/system/uptime`
    ///
    /// Operation ID: `Appliance.System.Uptime_get`
    ///
    /// ## Returns:
    ///
    /// system uptime
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<f64> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/system/uptime")
                .json(),
        )
    }
}

/// Appliance.System.Version resource provides operations Get the appliance version.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Version<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Version<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get the version.
    ///
    /// `GET /api/appliance/system/version`
    ///
    /// Operation ID: `Appliance.System.Version_get`
    ///
    /// ## Returns:
    ///
    /// version information about the appliance
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::system::version::VersionStruct> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/system/version")
                .json(),
        )
    }
}

