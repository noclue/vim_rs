// Auto-generated API structs

/// The Vcenter.FoundationLoadBalancers.Nodes resource provides operations to manager load balancer node(s).
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Nodes<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Nodes<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Enters load balancer node in maintenance mode.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `FoundationLoadBalancers.Manage`.
    ///
    /// `POST /api/vcenter/foundation-load-balancers/{foundationLoadBalancer}/nodes/{nodeId}?action=enter-maintenance-mode`
    ///
    /// Operation ID: `Vcenter.FoundationLoadBalancers.Nodes_enterMaintenanceMode`
    ///
    /// ## Parameters:
    ///
    /// ### foundation_load_balancer
    /// identifier of the load balancer.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.FoundationLoadBalancer`.
    ///
    /// ### node_id
    /// identifier of load balancer node to put in maintenance mode.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.FoundationLoadBalancerNode`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have "FoundationLoadBalancers.Manage" privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the load balancer or load balancer node is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the service is not available.
    pub fn enter_maintenance_mode(
        &self,
        foundation_load_balancer: &str,
        node_id: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/foundation-load-balancers/{foundationLoadBalancer}/nodes/{nodeId}?action=enter-maintenance-mode")
                .path(&foundation_load_balancer)
                .path(&node_id)
                .empty(),
        )
    }

    /// Exits load balancer node from maintenance mode.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `FoundationLoadBalancers.Manage`.
    ///
    /// `POST /api/vcenter/foundation-load-balancers/{foundationLoadBalancer}/nodes/{nodeId}?action=exit-maintenance-mode`
    ///
    /// Operation ID: `Vcenter.FoundationLoadBalancers.Nodes_exitMaintenanceMode`
    ///
    /// ## Parameters:
    ///
    /// ### foundation_load_balancer
    /// identifier of the load balancer.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.FoundationLoadBalancer`.
    ///
    /// ### node_id
    /// identifier of load balancer node to exit from maintenance mode.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.FoundationLoadBalancerNode`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have "FoundationLoadBalancers.Manage" privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the load balancer or load balancer node is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the service is not available.
    pub fn exit_maintenance_mode(
        &self,
        foundation_load_balancer: &str,
        node_id: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/foundation-load-balancers/{foundationLoadBalancer}/nodes/{nodeId}?action=exit-maintenance-mode")
                .path(&foundation_load_balancer)
                .path(&node_id)
                .empty(),
        )
    }

    /// Retrieves information about load balancer node.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/foundation-load-balancers/{foundationLoadBalancer}/nodes/{nodeId}`
    ///
    /// Operation ID: `Vcenter.FoundationLoadBalancers.Nodes_get`
    ///
    /// ## Parameters:
    ///
    /// ### foundation_load_balancer
    /// identifier of the load balancer.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.FoundationLoadBalancer`.
    ///
    /// ### node_id
    /// identifier of load balancer node to get information.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.FoundationLoadBalancerNode`.
    ///
    ///
    /// ## Returns:
    ///
    /// *Vcenter.FoundationLoadBalancers.Nodes.Info* information about the load balancer node.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the "System.Read" privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the load balancer or load balancer node is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn get(
        &self,
        foundation_load_balancer: &str,
        node_id: &str,
    ) -> C::Output<crate::api::vcenter::foundation_load_balancers::nodes::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/foundation-load-balancers/{foundationLoadBalancer}/nodes/{nodeId}")
                .path(&foundation_load_balancer)
                .path(&node_id)
                .json(),
        )
    }

    /// Returns load balancer instance contained node(s).
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/foundation-load-balancers/{foundationLoadBalancer}/nodes`
    ///
    /// Operation ID: `Vcenter.FoundationLoadBalancers.Nodes_list`
    ///
    /// ## Parameters:
    ///
    /// ### foundation_load_balancer
    /// identifier of load balancer.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.FoundationLoadBalancer`.
    ///
    ///
    /// ## Returns:
    ///
    /// *Vcenter.FoundationLoadBalancers.Nodes.ListResult* the identifiers of load balancer member node(s).
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the "System.Read" privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the load balancer is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn list(&self, foundation_load_balancer: &str) -> C::Output<crate::api::vcenter::foundation_load_balancers::nodes::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/foundation-load-balancers/{foundationLoadBalancer}/nodes")
                .path(&foundation_load_balancer)
                .json(),
        )
    }

    /// Redeploys load balancer node.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `FoundationLoadBalancers.Manage`.
    ///
    /// `POST /api/vcenter/foundation-load-balancers/{foundationLoadBalancer}/nodes/{nodeId}?action=redeploy`
    ///
    /// Operation ID: `Vcenter.FoundationLoadBalancers.Nodes_redeploy`
    ///
    /// ## Parameters:
    ///
    /// ### foundation_load_balancer
    /// identifier of the load balancer.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.FoundationLoadBalancer`.
    ///
    /// ### node_id
    /// identifier of load balancer node to redeploy.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.FoundationLoadBalancerNode`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the operation is not allowed in the current state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have "FoundationLoadBalancers.Manage" privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the load balancer or load balancer node is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn redeploy(
        &self,
        foundation_load_balancer: &str,
        node_id: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/foundation-load-balancers/{foundationLoadBalancer}/nodes/{nodeId}?action=redeploy")
                .path(&foundation_load_balancer)
                .path(&node_id)
                .empty(),
        )
    }
}

