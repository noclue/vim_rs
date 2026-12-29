// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.SupervisorServices.Signatures resource provides operations to inspect signatures of Supervisor Services.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Signatures<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Signatures<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the trust status and signature verification details for a specific Supervisor Service version on a given Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}/{version}/signatures`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.SupervisorServices.Signatures_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### supervisor_service
    /// Identifier for the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    /// ### version
    /// Identifier for the Supervisor Service version.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor_services.Version`.
    ///
    ///
    /// ## Returns:
    ///
    /// The trust status and signature details of the specified Supervisor Service version on the given Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the Supervisor doesn't support Supervisor Services or signature verification.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor or Supervisor Service with the ID supervisorService or Supervisor Service version with the ID version could not be found; Or the user lacks the `System.Read` privilege on the associated Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: for any other error.
    pub fn get(
        &self,
        supervisor: &str,
        supervisor_service: &str,
        version: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::supervisor_services::signatures::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}/{version}/signatures")
                .path(&supervisor)
                .path(&supervisor_service)
                .path(&version)
                .json(),
        )
    }

    /// Retrieves the trust status and signature verification details for Supervisor Services that match the optional filter.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/supervisor-services/signatures`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.SupervisorServices.Signatures_list`
    ///
    /// ## Returns:
    ///
    /// The trust status and signature verification details for the matching Supervisor Service versions. Results are limited to Supervisors for which the caller has `System.Read` privilege.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if any identifier explicitly specified in filter does not exist (for example: the Supervisor ID, Supervisor Service ID, or Supervisor Service version ID cannot be found), or if *Vcenter.NamespaceManagement.Supervisors.SupervisorServices.Signatures.FilterSpec.supervisor* is specified and the caller lacks the `System.Read` privilege on that Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: for any other error.
    pub fn list(&self, options: &crate::api::vcenter::namespace_management::supervisors::supervisor_services::signatures::ListOptions) -> C::Output<crate::api::vcenter::namespace_management::supervisors::supervisor_services::signatures::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/supervisor-services/signatures")
                .query("filter", &options.filter)
                .json(),
        )
    }
}

