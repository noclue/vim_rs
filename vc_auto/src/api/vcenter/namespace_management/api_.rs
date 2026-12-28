// Auto-generated API structs

/// The Vcenter.NamespaceManagement.ClusterAvailableVersions resource provides operations to retrieve available upgrade versions of WCP and detailed information about each upgrade.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ClusterAvailableVersions<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ClusterAvailableVersions<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get information about each available upgrade.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/software/cluster-available-versions`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.ClusterAvailableVersions_list`
    ///
    /// ## Returns:
    ///
    /// Information for each upgrade.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::namespace_management::cluster_available_versions::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/software/cluster-available-versions")
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.ClusterCompatibility resource provides operations to get Namespace-related compatibility information for clusters in this vCenter.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ClusterCompatibility<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ClusterCompatibility<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns Namespaces compatibility information for all vSphere clusters in the vCenter Server matching the *Vcenter.NamespaceManagement.ClusterCompatibility.FilterSpec*. The result contains only visible (subject to permission checks) clusters.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/vcenter/namespace-management/cluster-compatibility`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.ClusterCompatibility_list`
    ///
    /// ## Returns:
    ///
    /// Namespaces compatibility information for the clusters matching the the *Vcenter.NamespaceManagement.ClusterCompatibility.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if filter contains any error.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege on the vSphere clusters.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, options: &crate::api::vcenter::namespace_management::cluster_compatibility::ListOptions) -> C::Output<Vec<crate::api::vcenter::namespace_management::cluster_compatibility::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/cluster-compatibility")
                .query("filter", &options.filter)
                .json(),
        )
    }

    /// Returns Namespaces compatibility information for all vSphere clusters that match the *Vcenter.NamespaceManagement.ClusterCompatibility.FilterSpecV2* and are associated with the vSphere Zones in the vCenter Server that match the *Vcenter.NamespaceManagement.ClusterCompatibility.ZoneFilterSpec*. The result contains only visible (subject to permission checks) clusters.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `GET /api/vcenter/namespace-management/cluster-compatibility/v2`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.ClusterCompatibility_listV2`
    ///
    /// ## Returns:
    ///
    /// Namespaces compatibility information for vSphere Zones that match the *Vcenter.NamespaceManagement.ClusterCompatibility.ZoneFilterSpec* and the vSphere clusters associated with them that match the *Vcenter.NamespaceManagement.ClusterCompatibility.FilterSpecV2*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if zoneFilter or clusterFilter contain any errors.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege on the vSphere clusters associated with the vSphere Zones.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list_v2(&self, options: &crate::api::vcenter::namespace_management::cluster_compatibility::ListV2Options) -> C::Output<crate::api::vcenter::namespace_management::cluster_compatibility::ZoneCompatibilityInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/cluster-compatibility/v2")
                .query("zones", &options.zones)
                .query("clusterFilter", &options.cluster_filter)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.ClusterSizeInfo resource provides operations to retrieve various sizes available for enabling Namespaces and information about each size.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ClusterSizeInfo<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ClusterSizeInfo<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get information about the default values associated with various sizes.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/cluster-size-info`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.ClusterSizeInfo_get`
    ///
    /// ## Returns:
    ///
    /// Information for each size.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self) -> C::Output<::std::collections::BTreeMap<String, crate::api::vcenter::namespace_management::cluster_size_info::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/cluster-size-info")
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Clusters resource provides operations to enable and disable vSphere Namespaces on a vSphere cluster.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Clusters<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Clusters<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.  Use *DELETE /vcenter/namespace-management/supervisors/{supervisor}* operation instead. 
    ///
    /// Disable vSphere Namespaces on the cluster. This operation tears down the Kubernetes instance and the worker nodes associated with vSphere Namespaces enabled cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Namespaces.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/clusters/{cluster}?action=disable`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Clusters_disable`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster for which vSphere Namespaces will be disabled.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the Supervisor cluster is being restored from a backup. When a Supervisor cluster is restored, there's a window of time during which the restored Supervisor cluster's state is being synchronized back to vCenter. During that time, Supervisor cluster's disablement is not allowed.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor cluster could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn disable(&self, cluster: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/clusters/{cluster}?action=disable")
                .path(&cluster)
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__. Use *POST /vcenter/namespace-management/supervisors/{cluster}?action=enable_on_compute_cluster* operation or *POST /vcenter/namespace-management/supervisors?action=enable_on_zones* operation instead.
    ///
    /// Enable vSphere Namespaces on the cluster. This operation sets up Kubernetes instance for the cluster along with worker nodes.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Namespaces.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/clusters/{cluster}?action=enable`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Clusters_enable`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster on which vSphere Namespaces will be enabled.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Specification for setting up the Kubernetes API server and the worker nodes.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if the cluster already has vSphere Namespaces enabled.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contain any errors.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the specified cluster is not supported for vSphere Namespaces, the cluster's hosts do not have the required ESX version, or for any other incompatibilities.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if resources/objects could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the specified cluster is not licensed or resource pool reservation for control plane VMs fails.
    #[deprecated]
    pub fn enable(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::namespace_management::clusters::EnableSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/clusters/{cluster}?action=enable")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }

    /// Returns information about a specific cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/clusters/{cluster}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Clusters_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster on which vSphere Namespaces are enabled.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the desired state of the specified cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the specified cluster does not have vSphere Namespaces enabled.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::vcenter::namespace_management::clusters::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/clusters/{cluster}")
                .path(&cluster)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.  Use *GET /vcenter/namespace-management/supervisors/summaries* operation and *GET /vcenter/namespace-management/supervisors/{supervisor}/topology* operation instead. 
    ///
    /// Returns information about all clusters on which vSphere Namespaces are enabled on this vCenter.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/vcenter/namespace-management/clusters`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Clusters_list`
    ///
    /// ## Returns:
    ///
    /// List of summary of all clusters with vSphere Namespaces enabled.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::namespace_management::clusters::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/clusters")
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.  Use *POST /vcenter/namespace-management/supervisors/{supervisor}/control-plane/passwords?action=reset* operation instead. 
    ///
    /// Request a new root password for all control plane nodes in the cluster. This operation generates a new root password and configures every control plane node in the cluster to accept it for authentication.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Namespaces.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/clusters/{cluster}?action=rotate_password`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Clusters_rotatePassword`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster for which the password is being generated.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the cluster is in the process of password rotation.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn rotate_password(&self, cluster: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/clusters/{cluster}?action=rotate_password")
                .path(&cluster)
                .empty(),
        )
    }

    /// Set a new configuration on the cluster object. The specified configuration is applied in entirety and will replace the current configuration fully.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Namespaces.Manage`.
    ///
    /// `PUT /api/vcenter/namespace-management/clusters/{cluster}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Clusters_set`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster on which vSphere Namespaces is enabled.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// New specification for the Supervisor cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contain any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if vSphere Namespaces is being disabled on this Supervisor cluster or if the Supervisor cluster is being restored from a backup. When a Supervisor cluster is restored, there's a window of time during which the restored Supervisor cluster's state is being synchronized back to vCenter. During that time, Supervisor cluster's configuration modifications are not allowed.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor cluster's hosts are not configured with sufficient resources for the new Kubernetes API Server size.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor cluster could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn set(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::namespace_management::clusters::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/namespace-management/clusters/{cluster}")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }

    /// Update configuration on the cluster object. The specified configuration is applied partially and missing or `null` fields in spec will leave those parts of configuration as-is.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/clusters/{cluster}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Clusters_update`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster on which vSphere Namespaces is enabled.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// New specification for the Supervisor cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contain any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if vSphere Namespaces is being disabled on this Supervisor cluster or if the Supervisor cluster is being restored from a backup. When a Supervisor cluster is restored, there's a window of time during which the restored Supervisor cluster's state is being synchronized back to vCenter. During that time, Supervisor cluster's configuration modifications are not allowed.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor cluster's hosts are not configured with sufficient resources for the new Kubernetes API Server size.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor cluster could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::namespace_management::clusters::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/clusters/{cluster}")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }
}

/// This resource is deprecated as of __vSphere API 9.1.0.0__.  Use *Vcenter.NamespaceManagement.Networks.Nsx.DistributedSwitches* instead. 
///
/// The Vcenter.NamespaceManagement.DistributedSwitchCompatibility resource provides operations to get Namespaces compatibility information of Distributed Switches in this vCenter.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct DistributedSwitchCompatibility<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> DistributedSwitchCompatibility<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.  Use *GET /vcenter/namespace-management/networks/nsx/distributed-switches* instead for network providers *Vcenter.NamespaceManagement.Clusters.NetworkProvider.NSXT_CONTAINER_PLUGIN* and *Vcenter.NamespaceManagement.Clusters.NetworkProvider.NSX_VPC*. There is no new version for *Vcenter.NamespaceManagement.Clusters.NetworkProvider.VSPHERE_NETWORK*. 
    ///
    /// Returns Namespaces compatibility information of Distributed Switches in vCenter associated with the vCenter cluster, matching the *Vcenter.NamespaceManagement.DistributedSwitchCompatibility.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/distributed-switch-compatibility`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.DistributedSwitchCompatibility_list`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of a vCenter Cluster. Only Distributed Switches associated with the vCenter Cluster will be considered by the filter.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Namespaces compatibility information for Distributed Switches matching the the *Vcenter.NamespaceManagement.DistributedSwitchCompatibility.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no cluster with the given cluster ID can be found
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.InternalServerError*** if the server reports an unknown internal error.
    #[deprecated]
    pub fn list(
        &self,
        cluster: &str,
        options: &crate::api::vcenter::namespace_management::distributed_switch_compatibility::ListOptions,
    ) -> C::Output<Vec<crate::api::vcenter::namespace_management::distributed_switch_compatibility::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/distributed-switch-compatibility")
                .query("cluster", &cluster)
                .query("filter", &options.filter)
                .json(),
        )
    }
}

/// This resource is deprecated as of __vSphere API 9.1.0.0__.  Use *Vcenter.NamespaceManagement.Networks.Nsx.Edges* instead. 
///
/// The Vcenter.NamespaceManagement.EdgeClusterCompatibility resource provides operations to get Namespaces compatibility information of NSX Edge Clusters.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct EdgeClusterCompatibility<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> EdgeClusterCompatibility<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.  Use *GET /vcenter/namespace-management/networks/nsx/edges* instead. 
    ///
    /// Returns Namespaces compatibility information of NSX Edge Clusters matching the *Vcenter.NamespaceManagement.EdgeClusterCompatibility.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/edge-cluster-compatibility`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.EdgeClusterCompatibility_list`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of a vCenter Cluster. Only Edge Clusters that are associated with the particular vCenter Cluster will be considered by the filter.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### distributed_switch
    /// Identifier of a Distributed Switch. Only Edge Clusters that are associated with the particular Distributed Switch will be considered by the filter.
    ///
    /// The parameter must be an identifier for the resource type: `vSphereDistributedSwitch`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of summaries of Edge Clusters associated with the given vCenter Cluster and Distributed Switch matching the *Vcenter.NamespaceManagement.EdgeClusterCompatibility.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no cluster with the given cluster ID can be found
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.InternalServerError*** if the server reports an unknown internal error.
    #[deprecated]
    pub fn list(
        &self,
        cluster: &str,
        distributed_switch: &str,
        options: &crate::api::vcenter::namespace_management::edge_cluster_compatibility::ListOptions,
    ) -> C::Output<Vec<crate::api::vcenter::namespace_management::edge_cluster_compatibility::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/edge-cluster-compatibility")
                .query("cluster", &cluster)
                .query("distributed_switch", &distributed_switch)
                .query("filter", &options.filter)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.HostsConfig resource provides operations to retrieve information about vSphere Namespaces support and licensing.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct HostsConfig<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> HostsConfig<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns support and licensing information about hosts under a VC.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/capability`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.HostsConfig_get`
    ///
    /// ## Returns:
    ///
    /// Information about vSphere Namespaces support and licensing.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self) -> C::Output<crate::api::vcenter::namespace_management::hosts_config::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/capability")
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.InfrastructurePolicies resource provides operations to manage policies for workload placement in vSphere Namespaces.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct InfrastructurePolicies<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> InfrastructurePolicies<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Create a new policy.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Namespaces.Policies.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/infrastructure-policies`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.InfrastructurePolicies_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for the new policy.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a policy with the same identifier already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the specification contains invalid values.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Policies.Manage privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        body: &crate::api::vcenter::namespace_management::infrastructure_policies::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/infrastructure-policies")
                .body(&body)
                .empty(),
        )
    }

    /// Delete a policy. If the policy is associated with any namespaces, call to delete will result in the policy's state transitioning to *Vcenter.NamespaceManagement.InfrastructurePolicies.ConfigStatus.DELETING*. A policy in that state cannot be modified and it cannot be associated with any new namespaces. Namespaces currently associated with this policy will not be affected.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Namespaces.Policies.Manage`.
    ///
    /// `DELETE /api/vcenter/namespace-management/infrastructure-policies/{policy}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.InfrastructurePolicies_delete`
    ///
    /// ## Parameters:
    ///
    /// ### policy
    /// Identifier for the policy to delete.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.INFRASTRUCTURE_POLICY`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Policies.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the policy does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(&self, policy: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespace-management/infrastructure-policies/{policy}")
                .path(&policy)
                .empty(),
        )
    }

    /// Get detailed information about a specific policy.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/infrastructure-policies/{policy}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.InfrastructurePolicies_get`
    ///
    /// ## Parameters:
    ///
    /// ### policy
    /// Identifier for the policy.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.INFRASTRUCTURE_POLICY`.
    ///
    ///
    /// ## Returns:
    ///
    /// Detailed information about the policy.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the policy does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, policy: &str) -> C::Output<crate::api::vcenter::namespace_management::infrastructure_policies::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/infrastructure-policies/{policy}")
                .path(&policy)
                .json(),
        )
    }

    /// List all policies.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/infrastructure-policies`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.InfrastructurePolicies_list`
    ///
    /// ## Returns:
    ///
    /// List of policies.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self) -> C::Output<crate::api::vcenter::namespace_management::infrastructure_policies::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/infrastructure-policies")
                .json(),
        )
    }

    /// Modify an existing policy.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Namespaces.Policies.Manage`.
    ///
    /// `PUT /api/vcenter/namespace-management/infrastructure-policies/{policy}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.InfrastructurePolicies_set`
    ///
    /// ## Parameters:
    ///
    /// ### policy
    /// Identifier for the policy to update.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.INFRASTRUCTURE_POLICY`.
    ///
    /// ### body
    /// Updated specification for the policy.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the policy is being deleted.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the specification contains invalid values.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Policies.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the policy does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn set(
        &self,
        policy: &str,
        body: &crate::api::vcenter::namespace_management::infrastructure_policies::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/namespace-management/infrastructure-policies/{policy}")
                .path(&policy)
                .body(&body)
                .empty(),
        )
    }
}

/// Vcenter.NamespaceManagement.LoadBalancers represent the user provisioned load balancers. The load balancers provided may be used to front the API servers in both, vSphere Namespaces Cluster and Kubernetes Clusters. Note: The lifecycle of these load balancers is not managed by vSphere.
///
/// This resource was added in __vSphere API 7.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LoadBalancers<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LoadBalancers<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information *Vcenter.NamespaceManagement.LoadBalancers.Info* about the load balancer associated with the given cluster.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/clusters/{cluster}/load-balancers/{id}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.LoadBalancers_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster the load balancer is associated with.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### id
    /// Identifier of the load balancer *Vcenter.NamespaceManagement.LoadBalancers.ConfigSpec.id*.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.LoadBalancerConfig`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about load balancer associated with a cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the specified cluster does not have vSphere Namespaces enabled.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster or id cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        cluster: &str,
        id: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::load_balancers::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/clusters/{cluster}/load-balancers/{id}")
                .path(&cluster)
                .path(&id)
                .json(),
        )
    }

    /// Returns information about all load balancers associated with the given cluster.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/clusters/{cluster}/load-balancers`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.LoadBalancers_list`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster the load balancers are associated with.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of summary of all load balancers associated with a clusters.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the specified cluster does not have vSphere Namespaces enabled.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, cluster: &str) -> C::Output<Vec<crate::api::vcenter::namespace_management::load_balancers::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/clusters/{cluster}/load-balancers")
                .path(&cluster)
                .json(),
        )
    }

    /// Applies the entire load balancer spec to an existing load balancer configuration.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Namespaces.Manage`.
    ///
    /// `PUT /api/vcenter/namespace-management/clusters/{cluster}/load-balancers/{id}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.LoadBalancers_set`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster the load balancer is associated with.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### id
    /// Identifier of the load balancer.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.LoadBalancerConfig`.
    ///
    /// ### body
    /// Information about the load balancer object to be set.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if if spec contain any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated cluster is being disabled or if the load balancer config is already marked for delete.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the specified cluster does not have vSphere Namespaces enabled.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster or id cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn set(
        &self,
        cluster: &str,
        id: &str,
        body: &crate::api::vcenter::namespace_management::load_balancers::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/namespace-management/clusters/{cluster}/load-balancers/{id}")
                .path(&cluster)
                .path(&id)
                .body(&body)
                .empty(),
        )
    }

    /// Updates the load balancer configuration. The specified configuration is applied partially and missing or `null` fields in spec will leave those parts of configuration as-is.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/clusters/{cluster}/load-balancers/{id}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.LoadBalancers_update`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster the load balancer is associated with.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### id
    /// Identifier of the load balancer.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.LoadBalancerConfig`.
    ///
    /// ### body
    /// Information about the load balancer object to be updated.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// - if spec contains any errors.
    /// - if if spec contain any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated cluster is being disabled or if the load balancer config is already marked for delete.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the specified cluster does not have vSphere Namespaces enabled.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster or id cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        cluster: &str,
        id: &str,
        body: &crate::api::vcenter::namespace_management::load_balancers::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/clusters/{cluster}/load-balancers/{id}")
                .path(&cluster)
                .path(&id)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.NamespaceManagement.NSXTier0Gateway provides operations to get information of NSX Tier0 Gateways.
///
/// This resource was added in __vSphere API 7.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct NsxTier0Gateway<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> NsxTier0Gateway<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information of NSX Tier0 Gateways associated with a Distributed Switch.
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/nsx-tier0-gateways`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.NSXTier0Gateway_list`
    ///
    /// ## Parameters:
    ///
    /// ### distributed_switch
    /// Identifier of a Distributed Switch. Only CVDS type of distributed switches is supported. Only Tier0 Gateways that are associated with the particular Distributed Switch will be listed.
    ///
    /// The parameter must be an identifier for the resource type: `vSphereDistributedSwitch`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of summaries of Tier0 Gateways associated with the given Distributed Switch.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no existing Tier0 Gateways associated with the given Distributed Switch can be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.InternalServerError*** if the server reports an unknown internal error.
    pub fn list(
        &self,
        distributed_switch: &str,
        options: &crate::api::vcenter::namespace_management::nsx_tier_0_gateway::ListOptions,
    ) -> C::Output<Vec<crate::api::vcenter::namespace_management::nsx_tier_0_gateway::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/nsx-tier0-gateways")
                .query("distributed_switch", &distributed_switch)
                .query("filter", &options.filter)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.NamespaceResourceOptions resource provides operations to get the objects used to create and modify resource quotas on a namespace.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct NamespaceResourceOptions<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> NamespaceResourceOptions<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get the information about the objects used to set and update resource quota keys for version of Kubernetes running on {#link cluster}.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/clusters/{cluster}/workload-resource-options`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.NamespaceResourceOptions_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster hosting the namespace on which the resource quota needs to be set.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the structures representing the resource spec.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the specified cluster is not enabled for Namespaces.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::vcenter::namespace_management::namespace_resource_options::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/clusters/{cluster}/workload-resource-options")
                .path(&cluster)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Networks resource provides lifecycle operations on vSphere Namespaces networks associated with a vSphere cluster.
///
/// This resource was added in __vSphere API 7.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Networks<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Networks<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Create a vSphere Namespaces network object associated with the given cluster.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Namespaces.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/clusters/{cluster}/networks`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks_create`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Information about the network object to be created.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a network by the name as specified in the Vcenter.NamespaceManagement.Networks.CreateSpec already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated cluster is being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if spec contains NsxNetworkCreateSpec which is unsupported via create API.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::namespace_management::networks::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/clusters/{cluster}/networks")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }

    /// Delete the vSphere Namespaces object in the cluster.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Namespaces.Manage`.
    ///
    /// `DELETE /api/vcenter/namespace-management/clusters/{cluster}/networks/{network}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks_delete`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### network
    /// Identifier for the vSphere Namespaces network.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.Network`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.ResourceInUse***: if the network is associated with a Namespace.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster or network could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(
        &self,
        cluster: &str,
        network: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespace-management/clusters/{cluster}/networks/{network}")
                .path(&cluster)
                .path(&network)
                .empty(),
        )
    }

    /// Return information about a specific vSphere Namespaces network.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/clusters/{cluster}/networks/{network}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### network
    /// Identifier for the vSphere Namespaces network.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.Network`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of information about all vSphere Namespaces networks in the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster or network could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        cluster: &str,
        network: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::networks::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/clusters/{cluster}/networks/{network}")
                .path(&cluster)
                .path(&network)
                .json(),
        )
    }

    /// Return information about all vSphere Namespaces networks in the cluster.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/clusters/{cluster}/networks`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks_list`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified vSphere Namespaces network..
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster or network could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, cluster: &str) -> C::Output<Vec<crate::api::vcenter::namespace_management::networks::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/clusters/{cluster}/networks")
                .path(&cluster)
                .json(),
        )
    }

    /// Set a new configuration for the vSphere Namespaces network object associated with the given cluster.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Namespaces.Manage`.
    ///
    /// `PUT /api/vcenter/namespace-management/clusters/{cluster}/networks/{network}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks_set`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### network
    /// Identifier for the vSphere Namespaces network.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.Network`.
    ///
    /// ### body
    /// Information about the network object to be set.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated cluster is being disabled.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** if the network is in use and the spec contains field values that are un-settable in such a case.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster or the network cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn set(
        &self,
        cluster: &str,
        network: &str,
        body: &crate::api::vcenter::namespace_management::networks::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/namespace-management/clusters/{cluster}/networks/{network}")
                .path(&cluster)
                .path(&network)
                .body(&body)
                .empty(),
        )
    }

    /// Update the configuration of the vSphere Namespaces network object associated with the given cluster.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/clusters/{cluster}/networks/{network}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks_update`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### network
    /// Identifier for the vSphere Namespaces network.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.Network`.
    ///
    /// ### body
    /// Information about the network object to be updated.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated cluster is being disabled.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** if the network is in use and the spec contains field values that are un-updatable in such a case.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster or the network cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        cluster: &str,
        network: &str,
        body: &crate::api::vcenter::namespace_management::networks::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/clusters/{cluster}/networks/{network}")
                .path(&cluster)
                .path(&network)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.NamespaceManagement.SupervisorServices resource provides operations to manage a Supervisor Service object. Supervisor services can be extensions to the vSphere Supervisor and provide services to applications running in vSphere Supervisor. They are often provided by 3rd party vendors.
///
/// This resource was added in __vSphere API 7.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SupervisorServices<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SupervisorServices<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Activate a Supervisor Service. This operation will change the Vcenter.NamespaceManagement.SupervisorServices.State of the supervisor service to in ACTIVATED state, and activate all versions of the supervisor service.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `SupervisorServices.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisor-services/{supervisorService}?action=activate`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices_activate`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor_service
    /// Identifier for the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the Supervisor Service is already in ACTIVATED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the SupervisorServices.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor Service with the ID supervisorService could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn activate(&self, supervisor_service: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisor-services/{supervisorService}?action=activate")
                .path(&supervisor_service)
                .empty(),
        )
    }

    /// Perform validation checks on the content of a Supervisor Service version defined in the spec. The operation returns the validation status and relevant Supervisor Service version information that are available in the content. A custom format will always return a VALID status. Only vSphere and Carvel packages can return multiple validation statuses.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisor-services?action=checkContent`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices_checkContent`
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// The Vcenter.NamespaceManagement.SupervisorServices.ContentCheckSpec schema provides a specification required for validation checks on the content of a Supervisor Service version.
    ///
    /// This schema was added in __vSphere API 7.0.3.0__.
    ///
    ///
    /// ## Returns:
    ///
    /// A check result containing validation status and relevant Supervisor Service version information from the provided content, if the content is valid. In case of invalid content, it will return a list of error messages.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the provided spec is invalid. For example, the provided *Vcenter.NamespaceManagement.SupervisorServices.ContentCheckSpec.content* is empty or not base64 encoded.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn check_content(
        &self,
        spec: &crate::api::vcenter::namespace_management::supervisor_services::ContentCheckSpec,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisor_services::CheckResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisor-services?action=checkContent")
                .field("spec", &spec)
                .json(),
        )
    }

    /// Create a Supervisor Service. If version specs are provided in the spec, new Supervisor Service versions will be created as part of the operation.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `SupervisorServices.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisor-services`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for the Supervisor Service with version definition.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a Supervisor Service with the same identifier already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contain any errors or if an invalid name is specified. For example, when the service is from a trusted provider, but no signature is provided or it is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the SupervisorServices.Manage privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        body: &crate::api::vcenter::namespace_management::supervisor_services::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisor-services")
                .body(&body)
                .empty(),
        )
    }

    /// Deactivate a Supervisor Service. This operation will change the Vcenter.NamespaceManagement.SupervisorServices.State of the supervisor service to DEACTIVATED state, and deactivate all versions of the supervisor service. Note that this operation should be called before deleting the Supervisor Service.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `SupervisorServices.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisor-services/{supervisorService}?action=deactivate`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices_deactivate`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor_service
    /// Identifier for the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the Supervisor Service is already in DEACTIVATED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the SupervisorServices.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor Service with the ID supervisorService could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn deactivate(&self, supervisor_service: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisor-services/{supervisorService}?action=deactivate")
                .path(&supervisor_service)
                .empty(),
        )
    }

    /// Delete a Supervisor Service. This operation only deletes the Supervisor Service from vCenter if the Supervisor Service is in DEACTIVATED state, and all versions of the Supervisor Service are removed from vCenter. Note that the deactivate operation should be called to deactivate the Supervisor Service before the Supervisor Service can be deleted.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `SupervisorServices.Manage`.
    ///
    /// `DELETE /api/vcenter/namespace-management/supervisor-services/{supervisorService}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices_delete`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor_service
    /// Identifier for the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the Supervisor Service cannot be deleted in the current state, e.g. a version of the Supervisor Service is not in DEACTIVATED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the SupervisorServices.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor Service with the ID supervisorService could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(&self, supervisor_service: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespace-management/supervisor-services/{supervisorService}")
                .path(&supervisor_service)
                .empty(),
        )
    }

    /// Return the information for the specified Supervisor Service.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisor-services/{supervisorService}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor_service
    /// Identifier for the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information for the specified Supervisor Service.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor Service with the ID supervisorService could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, supervisor_service: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisor_services::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisor-services/{supervisorService}")
                .path(&supervisor_service)
                .json(),
        )
    }

    /// Return the information about all Supervisor Services on this vCenter.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisor-services`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices_list`
    ///
    /// ## Returns:
    ///
    /// The list of summary of all Supervisor Services.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::namespace_management::supervisor_services::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisor-services")
                .json(),
        )
    }

    /// Update a Supervisor Service.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `SupervisorServices.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisor-services/{supervisorService}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor_service
    /// Identifier for the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    /// ### body
    /// Specification for the Supervisor Service metadata to be updated.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if spec contain any errors or if an invalid name is specified.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the SupervisorServices.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor Service with the ID supervisorService could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor_service: &str,
        body: &crate::api::vcenter::namespace_management::supervisor_services::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisor-services/{supervisorService}")
                .path(&supervisor_service)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Supervisors service manages the lifecycle of the Supervisor. This interface replaces the *Vcenter.NamespaceManagement.Clusters* service.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Supervisors<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Supervisors<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Delete a Supervisor. This operation deletes the Kubernetes cluster along with its control plane, namespaces, workloads, and configuration persisted on vCenter Server. Some resources, like external load balancers, may not be deleted.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `DELETE /api/vcenter/namespace-management/supervisors/{supervisor}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors_delete`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier of the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the Supervisor is being restored from a backup. When a Supervisor is restored, there's a window of time during which the restored Supervisor's state is being synchronized back to vCenter. During that time, Supervisor deletion is not allowed.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(&self, supervisor: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespace-management/supervisors/{supervisor}")
                .path(&supervisor)
                .empty(),
        )
    }

    /// Enable the Supervisor on a single vSphere cluster. This operation sets up the Kubernetes instance for the cluster along with worker nodes. A consumption fault domain zone will automatically be created if the specified cluster is not already associated with a vSphere Zone. 
    ///
    /// To verify if the Supervisor is compatible with this vSphere cluster use: *GET /vcenter/namespace-management/cluster-compatibility*. 
    ///
    /// The Supervisor cannot be enabled on a cluster that is already in a vSphere Zone which has more than one cluster. Use *POST /vcenter/namespace-management/supervisors?action=enable_on_zones* instead. 
    ///
    /// To call this API on a Supervisor with multiple vSphere Clusters, use *GET /vcenter/namespace-management/supervisors/{supervisor}/topology* to get the vSphere Clusters associated with the given Supervisor. Any cluster from the list returned can be used as the input of this API.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{cluster}?action=enable_on_compute_cluster`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors_enableOnComputeCluster`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster used to enable the Supervisor Cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Specification for configuring the Supervisor and Workloads.
    ///
    ///
    /// ## Returns:
    ///
    /// ID of the Supervisor object being enabled.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if the cluster already has the Supervisor enabled.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the specified cluster is not supported for the Supervisor, the cluster's hosts do not have the required ESX version, or for any other incompatibilities.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if resources/objects could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the specified cluster is not licensed.
    pub fn enable_on_compute_cluster(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::EnableOnComputeClusterSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{cluster}?action=enable_on_compute_cluster")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// Enable a Supervisor on a set of vSphere Zones. The cluster control plane and its workloads will be eligible for placement across the zones. Enabling on multiple zones enables fault tolerance for applications deployed on more than one zone in case of a zone failure. 
    ///
    /// To verify if the Supervisor is compatible with the provided Zones use: *GET /vcenter/namespace-management/cluster-compatibility*.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors?action=enable_on_zones`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors_enableOnZones`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for configuring the Supervisor and Workloads.
    ///
    ///
    /// ## Returns:
    ///
    /// ID of the Supervisor object being enabled.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if one or more zones already host a another Supervisor.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the zones are not supported for the Supervisor, the zones' hosts do not have the required ESX version, or for any other incompatibilities.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the provided zones could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the one or more zones are not licensed.
    pub fn enable_on_zones(
        &self,
        body: &crate::api::vcenter::namespace_management::supervisors::EnableOnZonesSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors?action=enable_on_zones")
                .body(&body)
                .json(),
        )
    }
}

/// This resource is deprecated as of __vSphere API 9.1.0.0__.  Use the *Vcenter.NamespaceManagement.Supervisors.SupportBundles* service instead. 
///
/// The Vcenter.NamespaceManagement.SupportBundle resource provides operations to retrieve the cluster's Namespaces-related support bundle download location.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SupportBundle<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SupportBundle<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Returns the *Vcenter.NamespaceManagement.SupportBundle.Location* information, the URL, and the token required for downloading the Namespaces-related support bundle for the specified cluster. 
    ///
    ///  Retrieving a support bundle involves two steps: 
    ///    - Step 1: Invoke operation to provision a token and a URI.
    ///    - Step 2: Make an HTTP POST request using the URI and one-time token returned in step 1 to generate the support bundle and return it.
    ///   There can only be one valid token per cluster at any given time. If this operation is invoked again for the same cluster identifier while a token still valid, the API will return the same *Vcenter.NamespaceManagement.SupportBundle.Location* response. 
    ///
    ///  The HTTP POST request will: 
    ///    -  return 401 (Not Authorized) if the download URL is recognized, but the token is invalid.
    ///    -  otherwise return 200 (OK), mark the token as used (invalidating it for any future use), open a application/tar download stream for the client, and start the bundle process. As part of its work, the API will orchestrate support bundling on the Supervisor control plane nodes of a cluster. If a failure occurs during the collection of support bundle from a Supervisor control plane node, the API will not abort the request, but will log a warning and move on to processing other Supervisor control plane nodes' bundles. The API will only abort its operation if the content of the stream has been corrupted. When the API has to abort its operation (and the response stream), it will not provide any indication of failures to the client. The client will need to verify validity of the resultant file based on the format specified in the response's Content-Disposition header.
    ///
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Global.Diagnostics`.
    ///
    /// `POST /api/vcenter/namespace-management/clusters/{cluster}/support-bundle`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupportBundle_create`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of a vSphere cluster backing a Supervisor for which the support bundle should be generated. Support bundles will be collected from other clusters if the Supervisor is running on more than one vSphere cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// the download location of the support bundle for the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Global.Diagnostics privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified cluster is not registered on this vCenter server.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn create(&self, cluster: &str) -> C::Output<crate::api::vcenter::namespace_management::support_bundle::Location> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/clusters/{cluster}/support-bundle")
                .path(&cluster)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.VirtualMachineClasses resource provides management operations for customizable virtual machine classes. A virtual machine class represents a policy and configuration resource which defines a set of attributes to be used in the configuration of a virtual machine instance.
///
/// This resource was added in __vSphere API 7.0.2.00100__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct VirtualMachineClasses<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> VirtualMachineClasses<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Create a VM class object.
    ///
    /// This operation was added in __vSphere API 7.0.2.00100__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VirtualMachineClasses.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/virtual-machine-classes`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.VirtualMachineClasses_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Information about the VM class object to be created.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a VM class by the name as specified in the spec already exists in the vCenter inventory.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the input spec.instanceStorage.policy refers to an invalid storage policy or if the input spec includes settings that are out of acceptable bounds or a combination of settings that are not internally consistent with the input spec.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have VirtualMachineClasses.Manage privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        body: &crate::api::vcenter::namespace_management::virtual_machine_classes::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/virtual-machine-classes")
                .body(&body)
                .empty(),
        )
    }

    /// Delete the VM class object.
    ///
    /// This operation was added in __vSphere API 7.0.2.00100__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VirtualMachineClasses.Manage`.
    ///
    /// `DELETE /api/vcenter/namespace-management/virtual-machine-classes/{vm_class}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.VirtualMachineClasses_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm_class
    /// Identifier for the VM class.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.VirtualMachineClass`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceInUse*** - TBD
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if vm_class is used for defining cluster capacity.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have VirtualMachineClasses.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: VM class could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(&self, vm_class: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespace-management/virtual-machine-classes/{vm_class}")
                .path(&vm_class)
                .empty(),
        )
    }

    /// Return information about a VM class.
    ///
    /// This operation was added in __vSphere API 7.0.2.00100__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.VirtualMachineClass` referenced by the parameter vm_class requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/virtual-machine-classes/{vm_class}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.VirtualMachineClasses_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm_class
    /// Identifier for the VM class.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.VirtualMachineClass`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified VM class.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if VM class can not be found in the vCenter inventory.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, vm_class: &str) -> C::Output<crate::api::vcenter::namespace_management::virtual_machine_classes::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/virtual-machine-classes/{vm_class}")
                .path(&vm_class)
                .json(),
        )
    }

    /// Return information about all VirtualMachine classes.
    ///
    /// This operation was added in __vSphere API 7.0.2.00100__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/virtual-machine-classes`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.VirtualMachineClasses_list`
    ///
    /// ## Returns:
    ///
    /// List of information about all VirtualMachine classes
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::namespace_management::virtual_machine_classes::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/virtual-machine-classes")
                .json(),
        )
    }

    /// Update the configuration of the VM class object
    ///
    /// This operation was added in __vSphere API 7.0.2.00100__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VirtualMachineClasses.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/virtual-machine-classes/{vm_class}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.VirtualMachineClasses_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm_class
    /// Identifier for the VM class.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.VirtualMachineClass`.
    ///
    /// ### body
    /// Information about the VM class object to be updated.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a VM class by the name as specified in the spec already exists in the vCenter inventory.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the input spec.instanceStorage.policy refers to an invalid storage policy or if the input spec includes settings that are out of acceptable bounds or a combination of settings that are not internally consistent with the input spec.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if vm_class is marked for deletion or is used for defining cluster capacity.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have VirtualMachineClasses.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if or the vm_class cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        vm_class: &str,
        body: &crate::api::vcenter::namespace_management::virtual_machine_classes::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/virtual-machine-classes/{vm_class}")
                .path(&vm_class)
                .body(&body)
                .empty(),
        )
    }
}

