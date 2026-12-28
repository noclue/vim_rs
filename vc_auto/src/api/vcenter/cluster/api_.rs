// Auto-generated API structs

/// The Vcenter.Cluster.EvcMode resource provides operations to manage Vcenter.Cluster.EvcMode settings for a cluster.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct EvcMode<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> EvcMode<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Check if a host can be added to a cluster based on the cluster's EvcMode.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `POST /api/vcenter/cluster/{cluster}/evc-mode?action=check-add-host-evc&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Cluster.EvcMode_checkAddHostEvc$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Information about how to connect to the host.
    ///
    ///
    /// ## Returns:
    ///
    /// list of Vcenter.Cluster.EvcMode.CheckResult with errors.
    ///
    /// If missing or `null`, then there are no errors.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified cluster is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the host connection is not successful.
    pub fn check_add_host_evc_task(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::host::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/cluster/{cluster}/evc-mode?action=check-add-host-evc&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// Check if an EvcMode can be configured for a cluster.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `POST /api/vcenter/cluster/{cluster}/evc-mode?action=check-set&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Cluster.EvcMode_checkSet$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Information about the EvcMode to configure on the cluster.
    ///
    ///
    /// ## Returns:
    ///
    /// list of Vcenter.Cluster.EvcMode.CheckResult with errors
    ///
    /// If missing or `null`, then there are no errors.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the setSpec is not valid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified cluster is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn check_set_task(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::cluster::evc_mode::SetSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/cluster/{cluster}/evc-mode?action=check-set&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// Gets the EvcMode associated with a cluster.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `GET /api/vcenter/cluster/{cluster}/evc-mode`
    ///
    /// Operation ID: `Vcenter.Cluster.EvcMode_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// The EvcMode set on the cluster.
    ///
    /// If missing or `null`, then no EvcMode is set on the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified cluster is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::vcenter::cluster::evc_mode::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/cluster/{cluster}/evc-mode")
                .path(&cluster)
                .json(),
        )
    }

    /// Set or clear EvcMode for a cluster.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Host.Inventory.EditCluster`.
    ///
    /// `PUT /api/vcenter/cluster/{cluster}/evc-mode?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Cluster.EvcMode_set$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Information about how to configure cluster's EvcMode.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the input parameters are not valid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the specified cluster is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn set_task(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::cluster::evc_mode::SetSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/cluster/{cluster}/evc-mode?vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }
}

