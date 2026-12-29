// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.ControlPlane.Networks.Settings resource provides information and updates to management network settings for a Supervisor control plane.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Settings<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Settings<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieve management network settings for this Supervisor control plane.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/control-plane/networks/settings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ControlPlane.Networks.Settings_get`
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
    /// Information about management network settings for the given Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor with the ID supervisor could not be located or if the user is missing the `System.Read` permission on the Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::control_plane::networks::settings::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/control-plane/networks/settings")
                .path(&supervisor)
                .json(),
        )
    }

    /// Update management network settings for this Supervisor control plane.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/control-plane/networks/settings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ControlPlane.Networks.Settings_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Information about the management network settings to be updated.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the network ID is not found or is malformed.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated Supervisor cannot process the request in the current state, for example if being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor does not support updating network segment portgroups.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if user is missing the `Namespaces.Manage` privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor cannot be located or if the user is missing the `Namespaces.Manage` permission.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::control_plane::networks::settings::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/control-plane/networks/settings")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }
}

