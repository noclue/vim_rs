// Auto-generated API structs

/// The Esx.Settings.HardwareSupport.Managers.Packages resource provides operations to manage a host's Hardware Support Package (HSP) configuration.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Packages<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Packages<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the list of available Hardware Support Packages (HSPs) for a particular host, as specified by its Hardware Support Manager (HSM)
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/hardware-support/managers/{manager}/packages`
    ///
    /// Operation ID: `Esx.Settings.HardwareSupport.Managers.Packages_list`
    ///
    /// ## Parameters:
    ///
    /// ### manager
    /// Identifier for the Hardware Support Manager (HSM).
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.setting.hardware_support.manager`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of available Hardware Support Packages (HSPs) for given manager
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated. named manager in the system.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no Hardware Support Manager (HSM) with the specified name
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(
        &self,
        manager: &str,
        options: &crate::api::esx::settings::hardware_support::managers::packages::ListOptions,
    ) -> C::Output<Vec<crate::api::esx::settings::hardware_support::managers::packages::HardwareSupportPackageInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hardware-support/managers/{manager}/packages")
                .path(&manager)
                .query("filter", &options.filter)
                .json(),
        )
    }
}

