// Auto-generated API structs

/// The Vcenter.Topology.Nodes interface provides operations to retrieve vCenter and Platform Services Controller nodes information in the topology.
///
/// This resource was added in __vSphere API 6.7.2__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Nodes<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Nodes<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieve details for a given identifier of the vCenter or Platform Services Controller node.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/topology/nodes/{node}`
    ///
    /// Operation ID: `Vcenter.Topology.Nodes_get`
    ///
    /// ## Parameters:
    ///
    /// ### node
    /// Identifier of the vCenter or Platform Services Controller node. Identifier can be either IP address or DNS resolvable name of the node.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.VCenter.name`.
    ///
    ///
    /// ## Returns:
    ///
    /// vCenter or Platform Services Controller node details with replication partners and client affinity information as applicable. See *Vcenter.Topology.Nodes.Info*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a node doesn't exist for given node identifier.
    pub fn get(&self, node: &str) -> C::Output<crate::api::vcenter::topology::nodes::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/topology/nodes/{node}")
                .path(&node)
                .json(),
        )
    }

    /// Returns information about all vCenter and Platform Services Controller nodes matching the *Vcenter.Topology.Nodes.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/topology/nodes`
    ///
    /// Operation ID: `Vcenter.Topology.Nodes_list`
    ///
    /// ## Returns:
    ///
    /// commonly used information for all vCenter and Platform Services Controller nodes matching the *Vcenter.Topology.Nodes.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the *Vcenter.Topology.Nodes.FilterSpec.types* property contains a value that is not supported.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    pub fn list(&self, options: &crate::api::vcenter::topology::nodes::ListOptions) -> C::Output<Vec<crate::api::vcenter::topology::nodes::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/topology/nodes")
                .query("types", &options.types)
                .json(),
        )
    }
}

/// The Vcenter.Topology.ReplicationStatus interface provides operations to retrieve replication status information of vCenter and Platform Services Controller nodes of type VCSA_EMBEDDED/PSC_EXTERNAL (see *Vcenter.Topology.Nodes.Info.type*).
///
/// This resource was added in __vSphere API 6.7.2__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ReplicationStatus<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ReplicationStatus<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the replication information of vCenter and Platform Services Controller nodes of type VCSA_EMBEDDED/PSC_EXTERNAL (see *Vcenter.Topology.Nodes.Info.type*) matching the *Vcenter.Topology.ReplicationStatus.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/topology/replication-status`
    ///
    /// Operation ID: `Vcenter.Topology.ReplicationStatus_list`
    ///
    /// ## Returns:
    ///
    /// Commonly used replication information about vCenter and Platform Services Controller nodes matching the *Vcenter.Topology.ReplicationStatus.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the *Vcenter.Topology.ReplicationStatus.FilterSpec.nodes* property contains a invalid value.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    pub fn list(&self, options: &crate::api::vcenter::topology::replication_status::ListOptions) -> C::Output<Vec<crate::api::vcenter::topology::replication_status::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/topology/replication-status")
                .query("nodes", &options.nodes)
                .json(),
        )
    }
}

