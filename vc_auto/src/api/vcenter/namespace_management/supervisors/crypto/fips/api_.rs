// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.Crypto.Fips.Modules resource provides operation to list the FIPS validated crypto modules used by Broadcom vendored services installed on the Supervisor.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Modules<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Modules<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns aggregated information about the Broadcom authored crypto modules on the given Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/crypto/fips/modules`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Crypto.Fips.Modules_list`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of crypto modules.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidRequest***: if the Supervisor is non-FIPS compliant or crypto module information is not available.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege on the given Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::crypto::fips::modules::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/crypto/fips/modules")
                .path(&supervisor)
                .json(),
        )
    }
}

