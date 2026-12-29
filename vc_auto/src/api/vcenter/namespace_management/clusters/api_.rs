// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Clusters.Topology resource provides operations to query the topological layout of the infrastructure a Supervisor is running on.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Topology<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Topology<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Queries the Supervisor ID that is currently running on the given vSphere Cluster ID, if there's any. A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `GET /api/vcenter/namespace-management/clusters/{cluster}/topology`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Clusters.Topology_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for a vSphere Cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the Supervisor associated with the given vSphere Cluster.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have `Namespaces.Manage` privilege and the `System.Read` privilege on all vSphere Clusters hosting the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given vSphere Cluster does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// if the system reports an error while responding to the request.
    pub fn get(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/clusters/{cluster}/topology")
                .path(&cluster)
                .json(),
        )
    }
}

