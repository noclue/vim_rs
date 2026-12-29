// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.Workloads.Images.Settings resource provides operations for configuring how Virtual Machines, Kubernetes nodes, and vSphere Pods container images are synced to the Supervisor workload components.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Settings<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Settings<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the current images configuration for Virtual Machines, Kubernetes nodes, and vSphere Pods on a given Supervisor's workload components.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/workloads/images/settings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Workloads.Images.Settings_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier of the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// The current images configuration settings for the given Supervisor's workload components.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege on the given Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::workloads::images::settings::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/workloads/images/settings")
                .path(&supervisor)
                .json(),
        )
    }

    /// Updates the images configuration for Virtual Machines, Kubernetes nodes, and vSphere Pods on a given Supervisor's workload components.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/workloads/images/settings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Workloads.Images.Settings_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier of the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// The new images configuration to be applied.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the provided specification is invalid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated Supervisor is being disabled.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor with the ID supervisor cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::workloads::images::settings::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/workloads/images/settings")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }
}

