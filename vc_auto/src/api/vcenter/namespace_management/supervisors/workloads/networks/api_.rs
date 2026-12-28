// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.Workloads.Networks.Settings resource provides information and updates to workload network settings for a Supervisor.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Settings<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Settings<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieve information about workload network settings for this Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/workloads/networks/settings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Workloads.Networks.Settings_get`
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
    /// Information about workload network settings for the given Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the Supervisor does not allow retrieving the workload network settings.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor cannot be located or if the caller doesn't have System.Read privilege on the given Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::workloads::networks::settings::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/workloads/networks/settings")
                .path(&supervisor)
                .json(),
        )
    }

    /// Update workload network settings for this Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/workloads/networks/settings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Workloads.Networks.Settings_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Information about the workload network settings to be updated.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated Supervisor cannot process the request in the current state, for example if being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor does not allow updating the workload network settings.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor cannot be located or if the caller doesn't have System.Read privilege on the given Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::workloads::networks::settings::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/workloads/networks/settings")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }
}

