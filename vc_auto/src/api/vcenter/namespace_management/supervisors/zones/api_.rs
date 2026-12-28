// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.Zones.Bindings resource manages the bindings of vSphere Zones with Supervisors for placing workloads and control plane components.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Bindings<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Bindings<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Associates a list of vSphere Zones to the given Supervisor.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Namespaces.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{supervisor}/zones/bindings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Zones.Bindings_create`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// A list of vSphere Zones to bind to the Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Unsupported*** if the zones feature is not enabled.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if any of the zones was already associated with a different Supervisor since a vSphere Zone can only be associated with one Supervisor.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Zone ID provided in specs or supervisor is not found in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::zones::bindings::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{supervisor}/zones/bindings")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }

    /// Removes the binding of the vSphere Zone from a Supervisor. 
    ///
    ///  By default, zones will be marked for deletion. When zones are marked, new workloads will not be permitted to be scheduled on the zone, and existing workloads will not be permitted to restart. The users will need to remove their workloads from the zone in all namespaces. Once drained of all workloads, the zone deletion from the Supervisor will complete automatically. This gives the user the opportunity to gracefully stop their workloads and reschedule them on available zones in their namespace.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Namespaces.Manage`.
    ///
    /// `DELETE /api/vcenter/namespace-management/supervisors/{supervisor}/zones/{zone}/bindings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Zones.Bindings_delete`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### zone
    /// The ID of the vSphere Zone to remove from the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the zone is a management zone or the last zone in a supervisor.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the zones feature is not enabled.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the vSphere Zone being deleted is of type *Vcenter.NamespaceManagement.Supervisors.Zones.Bindings.Type.MANAGEMENT* or if the Supervisor is in REMOVING state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the ID zone or supervisor is not found in the system or zone is not associated with the supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(
        &self,
        supervisor: &str,
        zone: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespace-management/supervisors/{supervisor}/zones/{zone}/bindings")
                .path(&supervisor)
                .path(&zone)
                .empty(),
        )
    }

    /// Lists the vSphere Zones bound to the given Supervisor.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/zones/bindings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Zones.Bindings_list`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of vSphere Zones bound to the Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the ID supervisor is not found in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::zones::bindings::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/zones/bindings")
                .path(&supervisor)
                .json(),
        )
    }

    /// Reconfigures the Supervisor to vSphere Zone binding.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Namespaces.Manage`.
    ///
    /// `PUT /api/vcenter/namespace-management/supervisors/{supervisor}/zones/{zone}/bindings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Zones.Bindings_set`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### zone
    /// The ID of the vSphere Zone.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    /// ### body
    /// The SetSpec specifying new configuration for vSphere Zone.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Unsupported*** if the zones feature is not enabled.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the vSphere Zone is being deleted.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the ID zone or supervisor is not found in the system or zone is not associated with the supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn set(
        &self,
        supervisor: &str,
        zone: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::zones::bindings::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/namespace-management/supervisors/{supervisor}/zones/{zone}/bindings")
                .path(&supervisor)
                .path(&zone)
                .body(&body)
                .empty(),
        )
    }

    /// Patches the configuration of Supervisor to vSphere Zone binding.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/zones/{zone}/bindings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Zones.Bindings_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### zone
    /// The ID of the vSphere Zone.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    /// ### body
    /// The UpdateSpec specifying new configuration for vSphere Zone.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Unsupported*** if the zones feature is not enabled.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the vSphere Zone is being deleted.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the ID zone or supervisor is not found in the system or zone is not associated with the supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        zone: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::zones::bindings::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/zones/{zone}/bindings")
                .path(&supervisor)
                .path(&zone)
                .body(&body)
                .empty(),
        )
    }
}

