// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vcenter trusted infrastructure. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.TrustedInfrastructure.TrustedClusters.Attestation.Services resource manages the Attestation Service instances a Trusted Cluster is configured to use.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Services<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Services<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Configures the cluster to use a the given registered Attestation Service.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ManageTrustedHosts`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `POST /api/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustedClusters.Attestation.Services_create$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The ID of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Describes the registered instance of the Attestation Service
    ///
    ///
    /// ## Returns:
    ///
    /// ID of the configured Attestation Service instance.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.attestation.Service`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if the Attestation Service is already configured for this cluster
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the CreateSpec is not valid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the cluster ID is not valid.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** for any other error.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if all the hosts in the cluster do not have VMware vSphere Trust Authority enabled license.
    pub fn create_task(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::trusted_infrastructure::trusted_clusters::attestation::services::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services?vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Removes the Attestation Service instance from the configuration of the given cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ManageTrustedHosts`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `DELETE /api/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services/{service}?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustedClusters.Attestation.Services_delete$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// the unique ID of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### service
    /// the registered Attestation Service instance unique identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.attestation.Service`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Attestation Service instance or the cluster are not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn delete_task(
        &self,
        cluster: &str,
        service: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services/{service}?vmw-task=true")
                .path(&cluster)
                .path(&service)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Returns detailed information about the given registered Attestation Service instance that is configured for the given cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadTrustedHosts`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services/{service}`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustedClusters.Attestation.Services_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The ID of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### service
    /// The ID of the service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.attestation.Service`.
    ///
    ///
    /// ## Returns:
    ///
    /// Detailed information about the specified Attestation Service configured for the given cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the cluster or the service ID is invalid.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    #[deprecated]
    pub fn get(
        &self,
        cluster: &str,
        service: &str,
    ) -> C::Output<crate::api::vcenter::trusted_infrastructure::trusted_clusters::attestation::services::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services/{service}")
                .path(&cluster)
                .path(&service)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Returns the basic information about all configured Attestation Service instances used by this cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadTrustedHosts`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `POST /api/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services?action=query`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustedClusters.Attestation.Services_list`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The ID of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Only return services matching the filters.
    ///
    /// If missing or `null` return all services.
    ///
    ///
    /// ## Returns:
    ///
    /// Basic information about all configured Attestation Service instances used by this cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the cluster ID is invalid.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    #[deprecated]
    pub fn list(
        &self,
        cluster: &str,
        body: Option<&crate::api::vcenter::trusted_infrastructure::trusted_clusters::attestation::services::FilterSpec>,
    ) -> C::Output<Vec<crate::api::vcenter::trusted_infrastructure::trusted_clusters::attestation::services::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services?action=query")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }
}

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vcenter trusted infrastructure. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.TrustedInfrastructure.TrustedClusters.Attestation.ServicesAppliedConfig resource provides information about the aggregate health of the applied Attestation Service configuration on the Trusted Clusters. The desired state of the Attestation Service is stored within vCenter, while the applied configuration is stored on the hosts in the cluster. The Vcenter.TrustedInfrastructure.TrustedClusters.Attestation.ServicesAppliedConfig resource is available for all clusters, not only Trusted Clusters. In such cases empty desired state is assumed, e.g. when an applied Attestation Service configuration is found outside of a Trusted Cluster it is considered an *Vcenter.TrustedInfrastructure.TrustedClusters.Attestation.ServicesAppliedConfig.Health.ERROR*. The Vcenter.TrustedInfrastructure.TrustedClusters.Attestation.ServicesAppliedConfig resource is able to put the applied Attestation Service configuration into a consistent state when individual host configurations have diverged from the desired state.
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
    /// Delete the Attestation Service configuration that has been applied to the given cluster. This method has no affect on the desired state, it only removes applied Attestation Service configuration from any Trusted Hosts within the given cluster.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ManageTrustedHosts`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `DELETE /api/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services-applied-config?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustedClusters.Attestation.ServicesAppliedConfig_delete$Task`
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
            crate::core::op(crate::core::Method::Delete, "/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services-applied-config?vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Returns detailed information about the health of the specified Attestation Service configuration applied to the cluster with respect to the desired state.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadTrustedHosts`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services-applied-config?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustedClusters.Attestation.ServicesAppliedConfig_get$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The ID of the cluster against which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### address
    /// The network address of the Attestation Service instance.
    ///
    ///
    /// ## Returns:
    ///
    /// Detailed information about the health of the specified Attestation Service configuration applied to the cluster with respect to the desired state.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the cluster ID is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no cluster corresponding to the given ID is found within this vCenter or if no service corresponding to the given address is found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn get_task(
        &self,
        cluster: &str,
        address: &crate::api::vcenter::trusted_infrastructure::NetworkAddress,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services-applied-config?vmw-task=true")
                .path(&cluster)
                .query("address", &address)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Returns basic information about the health of all Attestation Service configurations applied to the cluster with respect to the desired state.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadTrustedHosts`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `POST /api/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services-applied-config?action=query&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustedClusters.Attestation.ServicesAppliedConfig_list$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The ID of the cluster against which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// The specification for the subset of results desired to be returned.
    ///
    /// If missing or `null` all results are returned.
    ///
    ///
    /// ## Returns:
    ///
    /// The health status for each applied configuration in the given cluster.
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
    pub fn list_task(
        &self,
        cluster: &str,
        body: Option<&crate::api::vcenter::trusted_infrastructure::trusted_clusters::attestation::services_applied_config::FilterSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services-applied-config?action=query&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Update the applied Attestation Service configuration on the given Trusted Cluster to be consistent with the desired state. This method has no affect on the desired state, apart from it being used as a reference point for the remediation.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ManageTrustedHosts`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `PATCH /api/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services-applied-config?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustedClusters.Attestation.ServicesAppliedConfig_update$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The ID of the Trusted Cluster against which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the cluster ID is empty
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
            crate::core::op(crate::core::Method::Patch, "/vcenter/trusted-infrastructure/trusted-clusters/{cluster}/attestation/services-applied-config?vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }
}

