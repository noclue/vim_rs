// Auto-generated API structs

/// The Esx.Settings.HardwareSupport.Managers resource provides operations to list Hardware Support Manager (HSM) for a given vCenter.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Managers<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Managers<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the list of registered Hardware Support Managers (HSMs) in the system.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/hardware-support/managers`
    ///
    /// Operation ID: `Esx.Settings.HardwareSupport.Managers_list`
    ///
    /// ## Returns:
    ///
    /// List of currently registered Hardware Support Manager (HSMs)
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(&self) -> C::Output<Vec<crate::api::esx::settings::hardware_support::managers::HardwareSupportManagerInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hardware-support/managers")
                .json(),
        )
    }
}

