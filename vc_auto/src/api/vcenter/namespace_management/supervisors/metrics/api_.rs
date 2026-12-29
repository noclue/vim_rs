// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.Metrics.RemoteEndpoints resource provides operations for configuring remote endpoints that enable Supervisor to send both Supervisor and Workload metrics.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct RemoteEndpoints<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> RemoteEndpoints<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Configure a new remote endpoint for the Supervisor to send both Supervisor and Workload cluster metrics.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{supervisor}/metrics/remote-endpoints`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Metrics.RemoteEndpoints_create`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// identifier of the Supervisor for which the remote endpoint is being created.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// the {#link CreateSpec} describing the remote endpoint to be created.
    ///
    ///
    /// ## Returns:
    ///
    /// a unique identifier for the remote endpoint that was created.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.metrics.RemoteEndpoint`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the specified supervisor does not exist.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the Namespaces.Manage privilege on the Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::metrics::remote_endpoints::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{supervisor}/metrics/remote-endpoints")
                .path(&supervisor)
                .body(&body)
                .json(),
        )
    }

    /// Delete a remote endpoint configured for a Supervisor.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `DELETE /api/vcenter/namespace-management/supervisors/{supervisor}/metrics/remote-endpoints/{remoteEndpoint}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Metrics.RemoteEndpoints_delete`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// identifier for the Supervisor for which the remote endpoint is being deleted.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### remote_endpoint
    /// identifier for the remote endpoint that is being deleted.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.metrics.RemoteEndpoint`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the Namespaces.Manage privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given remoteEndpoint or supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(
        &self,
        supervisor: &str,
        remote_endpoint: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespace-management/supervisors/{supervisor}/metrics/remote-endpoints/{remoteEndpoint}")
                .path(&supervisor)
                .path(&remote_endpoint)
                .empty(),
        )
    }

    /// Returns information about a remote endpoint configured for a Supervisor.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/metrics/remote-endpoints/{remoteEndpoint}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Metrics.RemoteEndpoints_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// identifier for the Supervisor for which the remote endpoint is being retrieved.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### remote_endpoint
    /// identifier of the remote endpoint that is being retrieved.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.metrics.RemoteEndpoint`.
    ///
    ///
    /// ## Returns:
    ///
    /// An {#link Info} representing the requested remote endpoint.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the System.Read privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given remoteEndpoint or supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        supervisor: &str,
        remote_endpoint: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::metrics::remote_endpoints::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/metrics/remote-endpoints/{remoteEndpoint}")
                .path(&supervisor)
                .path(&remote_endpoint)
                .json(),
        )
    }

    /// Retrieve a list of remote endpoints configured for a Supervisor.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/metrics/remote-endpoints`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Metrics.RemoteEndpoints_list`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// identifier for the Supervisor for which the remote endpoints are being retrieved.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// A list of {#link ListResult} with details about the remote endpoints configured for a Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the System.Read privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::metrics::remote_endpoints::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/metrics/remote-endpoints")
                .path(&supervisor)
                .json(),
        )
    }

    /// Modify the complete remote endpoint configuration used by a Supervisor.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `PUT /api/vcenter/namespace-management/supervisors/{supervisor}/metrics/remote-endpoints/{remoteEndpoint}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Metrics.RemoteEndpoints_set`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// identifier for the Supervisor for which the remote endpoint is being modified.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### remote_endpoint
    /// identifier for the remote endpoint that is being modified.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.metrics.RemoteEndpoint`.
    ///
    /// ### body
    /// the {#SetSpec} to be applied to the remote endpoint configuration.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the spec contains any errors.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the Namespaces.Manage privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given remoteEndpoint or supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn set(
        &self,
        supervisor: &str,
        remote_endpoint: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::metrics::remote_endpoints::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/namespace-management/supervisors/{supervisor}/metrics/remote-endpoints/{remoteEndpoint}")
                .path(&supervisor)
                .path(&remote_endpoint)
                .body(&body)
                .empty(),
        )
    }

    /// Modify an existing remote endpoint configuration used by a Supervisor.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/metrics/remote-endpoints/{remoteEndpoint}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Metrics.RemoteEndpoints_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// identifier for the Supervisor for which the remote endpoint is being modified.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### remote_endpoint
    /// identifier for the remote endpoint that is being modified.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.metrics.RemoteEndpoint`.
    ///
    /// ### body
    /// the {#UpdateSpec} to be applied to the remote endpoint configuration.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the spec contains any errors.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the Namespaces.Manage privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given remoteEndpoint or supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        remote_endpoint: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::metrics::remote_endpoints::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/metrics/remote-endpoints/{remoteEndpoint}")
                .path(&supervisor)
                .path(&remote_endpoint)
                .body(&body)
                .empty(),
        )
    }
}

