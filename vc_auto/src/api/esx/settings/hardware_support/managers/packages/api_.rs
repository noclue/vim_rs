// Auto-generated API structs

/// The Esx.Settings.HardwareSupport.Managers.Packages.Versions resource provides operations to inspect a Hardware Support Package (HSP)'s detailed information.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Versions<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Versions<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the detailed information for a specific version of an available Hardware Support Packages (HSPs) as specified by the Hardware Support Manager (HSM)
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/hardware-support/managers/{manager}/packages/{pkg}/versions/{version}`
    ///
    /// Operation ID: `Esx.Settings.HardwareSupport.Managers.Packages.Versions_get`
    ///
    /// ## Parameters:
    ///
    /// ### manager
    /// Identifier for the Hardware Support Manager (HSM).
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.setting.hardware_support.manager`.
    ///
    /// ### pkg
    /// The name of the Hardware Support Package (HSP)
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.setting.hardware_support.package`.
    ///
    /// ### version
    /// The version of the Hardware Support Package (HSP)
    ///
    ///
    /// ## Returns:
    ///
    /// detailed information on Hardware Support Packages (HSPs)
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If any of the specified parameters are Invalid (e.g. if the release version specified in the query parameter is not, in fact, among those supported by the Hardware Support Package (HSP).
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated. named manager in the system.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the required privilege to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no Hardware Support Manager (HSM) with the specified name, or no Hardware Support Package (HSP) with the specified name and version.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        manager: &str,
        pkg: &str,
        version: &str,
        options: &crate::api::esx::settings::hardware_support::managers::packages::versions::GetOptions,
    ) -> C::Output<crate::api::esx::settings::hardware_support::managers::packages::versions::PackageInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hardware-support/managers/{manager}/packages/{pkg}/versions/{version}")
                .path(&manager)
                .path(&pkg)
                .path(&version)
                .query("filter", &options.filter)
                .json(),
        )
    }
}

