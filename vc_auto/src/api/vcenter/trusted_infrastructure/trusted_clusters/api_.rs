// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vcenter trusted infrastructure. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.TrustedInfrastructure.TrustedClusters.ServicesAppliedConfig resource provides information about the aggregate health of the applied Trust Authority Component configurations on the Trusted Clusters. The desired state of the Trust Authority Component configurations is stored within vCenter, while the applied configuration is stored on the hosts in the cluster and is a copy of the desired state. The Vcenter.TrustedInfrastructure.TrustedClusters.ServicesAppliedConfig resource is available for all clusters, not only Trusted Clusters. When an applied Trust Authority Component configuration is found outside of a Trusted Cluster it is considered an *Vcenter.TrustedInfrastructure.TrustedClusters.ServicesAppliedConfig.Health.ERROR*. The Vcenter.TrustedInfrastructure.TrustedClusters.ServicesAppliedConfig resource is able to make the applied Trust Authority Component configuration consistent with the desired state when individual host configurations have diverged from the desired state.
///
/// This resource was added in __vSphere API 7.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ServicesAppliedConfig<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ServicesAppliedConfig<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Delete all Trust Authority Components configuration that has been applied to the given cluster. This method has no affect on the desired state, it only removes applied Trust Authority Component configurations from any Trusted Hosts within the given cluster.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ManageTrustedHosts`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `DELETE /api/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/services-applied-config?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustedClusters.ServicesAppliedConfig_delete$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The ID of the cluster against which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the cluster ID is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no cluster corresponding to the given ID is found within this vCenter.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if there is a generic error.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if there are ongoing mutating operations.
    pub fn delete_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/services-applied-config?vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Returns detailed information about the health of the applied Trust Authority Component configurations in the given cluster.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadTrustedHosts`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/services-applied-config?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustedClusters.ServicesAppliedConfig_get$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The ID of the cluster against which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Detailed information about the health of the applied Trust Authority Component configurations in the given cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the cluster ID is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no cluster corresponding to the given ID is found within this vCenter.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if there is a generic error.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if there are ongoing mutating operations.
    pub fn get_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/services-applied-config?vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Update all applied Trust Authority Component configuration on the given cluster to be consistent with the desired state. This method has no affect on the desired state, apart from it being used as a reference point for the remediation. If the cluster is not a Trusted Cluster, the method will remove all Trust Authority Component configuration from the Trusted Hosts in the cluster, if such hosts are found.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ManageTrustedHosts`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `PATCH /api/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/services-applied-config?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustedClusters.ServicesAppliedConfig_update$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The ID of the cluster against which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the cluster ID is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no cluster corresponding to the given ID is found within this vCenter.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if there is a generic error.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if there are ongoing mutating operations.
    pub fn update_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/services-applied-config?vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }
}

