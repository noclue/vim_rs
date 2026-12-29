// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.ControlPlane.Storage.Policies resource provides operations to get or update Supervisor management storage policies.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Policies<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Policies<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieve storage policies for the given Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/control-plane/storage/policies`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ControlPlane.Storage.Policies_get`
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
    /// storage policies for the given Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege on the given Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::control_plane::storage::policies::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/control-plane/storage/policies")
                .path(&supervisor)
                .json(),
        )
    }

    /// Update the storage policies for the given Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/control-plane/storage/policies`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ControlPlane.Storage.Policies_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Information about the storage policies to be updated.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the associated Supervisor is being disabled.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor with the ID supervisor cannot be located or any of the storage policies in spec does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::control_plane::storage::policies::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/control-plane/storage/policies")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }
}

