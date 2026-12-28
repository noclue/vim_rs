// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 9.0.0.0__. This API is no longer needed as FIPS is enabled by default
///
/// The Appliance.System.Security.GlobalFips resource provides operations to enable/disable appliance FIPS mode.
///
/// This resource was added in __vSphere API 7.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct GlobalFips<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> GlobalFips<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// Get current appliance FIPS settings.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// `GET /api/appliance/system/global-fips`
    ///
    /// Operation ID: `Appliance.System.Security.GlobalFips_get`
    ///
    /// ## Returns:
    ///
    /// Current FIPS settings state.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    #[deprecated]
    pub fn get(&self) -> C::Output<crate::api::appliance::system::security::global_fips::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/system/global-fips")
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// Enable/Disable Global FIPS mode for the appliance. 
    ///
    /// __Caution:__ Changing the value of this setting will reboot the Appliance.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// `PUT /api/appliance/system/global-fips`
    ///
    /// Operation ID: `Appliance.System.Security.GlobalFips_update`
    ///
    /// ## Parameters:
    ///
    /// ### body
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    #[deprecated]
    pub fn update(
        &self,
        body: &crate::api::appliance::system::security::global_fips::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/system/global-fips")
                .body(&body)
                .empty(),
        )
    }
}

