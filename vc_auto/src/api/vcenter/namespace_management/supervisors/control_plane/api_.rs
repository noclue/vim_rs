// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.ControlPlane.Passwords resource enables updates to Supervisor passwords.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Passwords<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Passwords<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Request a new root password for all control plane nodes in a Supervisor. This operation generates a new root password and configures every control plane node in the cluster to accept it for authentication.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{supervisor}/control-plane/passwords?action=reset`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ControlPlane.Passwords_reset`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor for which the password is being generated.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the Supervisor is in the process of password rotation.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn reset(&self, supervisor: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{supervisor}/control-plane/passwords?action=reset")
                .path(&supervisor)
                .empty(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.ControlPlane.Settings resource provides information and updates to control plane for the given Supervisor.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Settings<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Settings<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieve control plane settings for the given Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/control-plane/settings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ControlPlane.Settings_get`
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
    /// Information about the control plane settings on the given Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the Supervisor does not allow retrieving the control plane settings.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor cannot be located or if the caller doesn't have System.Read privilege on the given Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::control_plane::settings::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/control-plane/settings")
                .path(&supervisor)
                .json(),
        )
    }

    /// Update control plane settings for the given Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/control-plane/settings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ControlPlane.Settings_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Information about the control plane settings to be updated.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated Supervisor is being disabled.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor does not allow updating the control plane settings.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor with the ID supervisor cannot be located or if the caller doesn't have System.Read privilege on the given Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::control_plane::settings::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/control-plane/settings")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }
}

