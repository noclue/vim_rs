// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.Networks.Edges resource enables users to create, update, or delete edge appliances including load balancers.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Edges<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Edges<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Create an edge with the specified configuration.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{supervisor}/networks/edges`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Networks.Edges_create`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// The unique identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Information about the edge to be created.
    ///
    ///
    /// ## Returns:
    ///
    /// the edge ID used for querying the status of the request.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.namespace_management.network.edge.Edge`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated Supervisor is being disabled or if the edge is already marked for delete.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the provider does not allow or implement create.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** if an edge with the same name already exists.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege on the associated Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor ID cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::networks::edges::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{supervisor}/networks/edges")
                .path(&supervisor)
                .body(&body)
                .json(),
        )
    }

    /// List detailed configuration about all edges in the system, filtered upon request.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/networks/edges`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Networks.Edges_list`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// The unique identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// A list of detailed information about each requested edge.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Unsupported*** if the provider does not allow or implement deletion.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if one or more provided parameters do not match any edge providers, edges, or Supervisors in the system.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege on the Supervisor for each edge.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor ID cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(
        &self,
        supervisor: &str,
        options: &crate::api::vcenter::namespace_management::supervisors::networks::edges::ListOptions,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::networks::edges::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/networks/edges")
                .path(&supervisor)
                .query("providers", &options.providers)
                .query("edges", &options.edges)
                .query("names", &options.names)
                .json(),
        )
    }

    /// Update the edge configuration. Only the provided parameters will be updated. missing or `null` parameters will remain in their current state.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/networks/edges/{edge}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Networks.Edges_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// The unique identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### edge
    /// The unique identifier for the edge.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.network.edge.Edge`.
    ///
    /// ### body
    /// Information about the edge to be updated.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Unsupported*** if the provider does not allow or implement update.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated Supervisor is being disabled or if the edge is already marked for delete.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege on the associated Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor or edge ID cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        edge: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::networks::edges::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/networks/edges/{edge}")
                .path(&supervisor)
                .path(&edge)
                .body(&body)
                .empty(),
        )
    }
}

