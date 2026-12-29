// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 9.0.0.0__.  Use *Vcenter.NamespaceManagement.Supervisors.SupervisorServices* instead. 
///
/// The Vcenter.NamespaceManagement.SupervisorServices.ClusterSupervisorServices resource provides operations to manage a Supervisor Service on the vSphere Supervisors.
///
/// This resource was added in __vSphere API 7.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ClusterSupervisorServices<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ClusterSupervisorServices<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__. Use *POST /vcenter/namespace-management/supervisors/{supervisor}/supervisor-services* instead.
    ///
    /// Create a Supervisor Service on the specified vSphere Supervisor. This operation will apply the Supervisor Service version's service definition on the cluster. This operation is possible only when the Supervisor Service and Supervisor Service version are in the ACTIVATED state. 
    ///
    ///  A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters. If a Supervisor running on the specified vSphere Cluster is running on additional vSphere Clusters, this operation will apply to Supervisor components running on the other vSphere Clusters in addition to the specified vSphere Cluster. 
    ///
    ///  To call this API on a Supervisor with multiple vSphere Clusters, use com.vmware.vcenter.namespace_management.supervisors.Topology#get to get the vSphere Clusters associated with the given Supervisor. Any cluster from the list returned can be used as the input of this API.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `SupervisorServices.Install`.
    ///
    /// `POST /api/vcenter/namespace-management/clusters/{cluster}/supervisor-services`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices.ClusterSupervisorServices_create`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster on which to install the service.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Specification for the Supervisor Service on the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** if a Supervisor Service ID defined in spec exists on the Supervisor
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the Supervisor doesn't support Supervisor Services, or if the Supervisor Service cannot be created in the current state, e.g. the supervisor service version is in the DEACTIVATED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the SupervisorServices.Install privilege on the specified cluster.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified cluster with ID cluster or Supervisor Service with the Supervisor Service ID defined in spec or version with the ID {param.name version} could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn create(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::namespace_management::supervisor_services::cluster_supervisor_services::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/clusters/{cluster}/supervisor-services")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__. Use *DELETE /vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}* instead.
    ///
    /// Delete a Supervisor Service on the specified vSphere Supervisor. This operation will remove the Supervisor Service with the specified identifier from the cluster, by removing the corresponding namespace and deleting the operator(s) associated with the Supervisor Service. Note that this operation doesn't deal with the application instances that are created by the associated operator(s), so existing application instances could be orphaned if users don't clean or migrate them. 
    ///
    ///  A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters. If a Supervisor running on the specified vSphere Cluster is running on additional vSphere Clusters, this operation will apply to Supervisor components running on the other vSphere Clusters in addition to the specified vSphere Cluster. 
    ///
    ///  To call this API on a Supervisor with multiple vSphere Clusters, use com.vmware.vcenter.namespace_management.supervisors.Topology#get to get the vSphere Clusters associated with the given Supervisor. Any cluster from the list returned can be used as the input of this API.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `SupervisorServices.Install`.
    ///
    /// `DELETE /api/vcenter/namespace-management/clusters/{cluster}/supervisor-services/{supervisorService}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices.ClusterSupervisorServices_delete`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster backing this Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### supervisor_service
    /// Identifier for the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the Supervisor doesn't support Supervisor Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the SupervisorServices.Install privilege on the specified cluster.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID cluster or the Supervisor Service does not exist on the Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn delete(
        &self,
        cluster: &str,
        supervisor_service: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespace-management/clusters/{cluster}/supervisor-services/{supervisorService}")
                .path(&cluster)
                .path(&supervisor_service)
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__. Use *GET /vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}* instead.
    ///
    /// Return information about the specific Supervisor Service on the specified vSphere Supervisor. 
    ///
    ///  A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters. If a Supervisor running on the specified vSphere Cluster is running on additional vSphere Clusters, this operation will apply to Supervisor components running on the other vSphere Clusters in addition to the specified vSphere Cluster. 
    ///
    ///  To call this API on a Supervisor with multiple vSphere Clusters, use com.vmware.vcenter.namespace_management.supervisors.Topology#get to get the vSphere Clusters associated with the given Supervisor. Any cluster from the list returned can be used as the input of this API.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `SupervisorServices.Install`.
    ///
    /// `GET /api/vcenter/namespace-management/clusters/{cluster}/supervisor-services/{supervisorService}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices.ClusterSupervisorServices_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster from which to get the service information.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### supervisor_service
    /// Identifier for the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    ///
    /// ## Returns:
    ///
    /// The information for the specified Supervisor Service on the specified cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the Supervisor doesn't support Supervisor Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the SupervisorServices.Install privilege on the specified cluster.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID cluster or the Supervisor Service does not exist on the Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn get(
        &self,
        cluster: &str,
        supervisor_service: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisor_services::cluster_supervisor_services::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/clusters/{cluster}/supervisor-services/{supervisorService}")
                .path(&cluster)
                .path(&supervisor_service)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__. Use *GET /vcenter/namespace-management/supervisors/{supervisor}/supervisor-services* instead.
    ///
    /// Return the summaries about all Supervisor Services on the specified vSphere Supervisor. 
    ///
    ///  A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters. If a Supervisor running on the specified vSphere Cluster is running on additional vSphere Clusters, this operation will apply to Supervisor components running on the other vSphere Clusters in addition to the specified vSphere Cluster. 
    ///
    ///  To call this API on a Supervisor with multiple vSphere Clusters, use com.vmware.vcenter.namespace_management.supervisors.Topology#get to get the vSphere Clusters associated with the given Supervisor. Any cluster from the list returned can be used as the input of this API.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/clusters/{cluster}/supervisor-services`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices.ClusterSupervisorServices_list`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster from which to list the service summaries.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of summaries of all Supervisor Services on the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the Supervisor doesn't support Supervisor Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the System.Read privilege on the specified cluster.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID cluster could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn list(&self, cluster: &str) -> C::Output<Vec<crate::api::vcenter::namespace_management::supervisor_services::cluster_supervisor_services::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/clusters/{cluster}/supervisor-services")
                .path(&cluster)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__. Use *PUT /vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}* instead.
    ///
    /// Set a new configuration to the specified Supervisor Service on the specified vSphere Supervisor. This operation will apply the new Supervisor Service version's service definition to the existing Supervisor Service on the cluster. This operation requires that the specified Supervisor Service is already installed in the specified Supervisor. Note that this operation doesn't interfere with the application instances that are created by the associated operator(s). So users should make sure the new version is still compatible with the existing application instances. 
    ///
    ///  A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters. If a Supervisor running on the specified vSphere Cluster is running on additional vSphere Clusters, this operation will apply to Supervisor components running on the other vSphere Clusters in addition to the specified vSphere Cluster. 
    ///
    ///  To call this API on a Supervisor with multiple vSphere Clusters, use com.vmware.vcenter.namespace_management.supervisors.Topology#get to get the vSphere Clusters associated with the given Supervisor. Any cluster from the list returned can be used as the input of this API.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `SupervisorServices.Install`.
    ///
    /// `PUT /api/vcenter/namespace-management/clusters/{cluster}/supervisor-services/{supervisorService}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices.ClusterSupervisorServices_set`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster backing this Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### supervisor_service
    /// Identifier for the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    /// ### body
    /// Specification for the Supervisor Service on the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the Supervisor doesn't support Supervisor Services or the specified version is not in the ACTIVATED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the SupervisorServices.Install privilege on the specified cluster.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID cluster or Supervisor Service with the ID supervisorService or version with the ID {param.name version} could not be located, or the Supervisor Service does not exist on the Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn set(
        &self,
        cluster: &str,
        supervisor_service: &str,
        body: &crate::api::vcenter::namespace_management::supervisor_services::cluster_supervisor_services::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/namespace-management/clusters/{cluster}/supervisor-services/{supervisorService}")
                .path(&cluster)
                .path(&supervisor_service)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.NamespaceManagement.SupervisorServices.Versions resource provides operations to manage a version object of a Supervisor Service. A Supervisor Service version can be enabled on the vSphere Supervisor.
///
/// This resource was added in __vSphere API 7.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Versions<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Versions<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Activate a Supervisor Service version. This operation will change the Vcenter.NamespaceManagement.SupervisorServices.Versions.State of the version to ACTIVATED state.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `SupervisorServices.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisor-services/{supervisorService}/versions/{version}?action=activate`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices.Versions_activate`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor_service
    /// Identifier for the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    /// ### version
    /// Identifier of the version.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor_services.Version`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the Supervisor Service version cannot be activated in the current state, for example, the Supervisor Service is in DEACTIVATED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the SupervisorServices.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor Service with the ID supervisorService or version with the ID {param.name version} could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn activate(
        &self,
        supervisor_service: &str,
        version: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisor-services/{supervisorService}/versions/{version}?action=activate")
                .path(&supervisor_service)
                .path(&version)
                .empty(),
        )
    }

    /// Create a Supervisor Service version based on the provided service definition information for the version.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `SupervisorServices.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisor-services/{supervisorService}/versions`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices.Versions_create`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor_service
    /// Identifier of the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    /// ### body
    /// Specification for the Supervisor Service version to be created.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a Supervisor Service version with the same identifier already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if an invalid field in spec is specified or if it contains any errors. For example, when the field trusted is set to be true, but no signature is provided or it is invalid or when a EULA is specified but not accepted.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the Supervisor Service version cannot be created in the current state, for example, the Supervisor Service is in DEACTIVATED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the SupervisorServices.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor Service with the ID supervisorService could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        supervisor_service: &str,
        body: &crate::api::vcenter::namespace_management::supervisor_services::versions::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisor-services/{supervisorService}/versions")
                .path(&supervisor_service)
                .body(&body)
                .empty(),
        )
    }

    /// Deactivate a Supervisor Service version. This operation will change the Vcenter.NamespaceManagement.SupervisorServices.Versions.State of the version to DEACTIVATED state, which will make sure the version cannot be created on any Supervisor cluster. Note that this operation should be called before deleting the version.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `SupervisorServices.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisor-services/{supervisorService}/versions/{version}?action=deactivate`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices.Versions_deactivate`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor_service
    /// Identifier for the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    /// ### version
    /// Identifier of the version.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor_services.Version`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the Supervisor Service version cannot be deactivated in the current state, for example, the Supervisor Service is in ACTIVATED state and this version is the last version of the Supervisor Service in ACTIVATED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the SupervisorServices.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor Service with the ID supervisorService or version with the ID version could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn deactivate(
        &self,
        supervisor_service: &str,
        version: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisor-services/{supervisorService}/versions/{version}?action=deactivate")
                .path(&supervisor_service)
                .path(&version)
                .empty(),
        )
    }

    /// Delete a Supervisor Service version. This operation only deletes the Supervisor Service version from vCenter if the version is in DEACTIVATED state and all instances of the version are removed from all Supervisors. Note that the deactivate operation should be called to deactivate the version before the version can be deleted. 
    ///
    ///  Note that deleting the last version of the supervisorService does not delete the supervisorService instance automatically.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `SupervisorServices.Manage`.
    ///
    /// `DELETE /api/vcenter/namespace-management/supervisor-services/{supervisorService}/versions/{version}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices.Versions_delete`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor_service
    /// Identifier of the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    /// ### version
    /// Identifier of the version.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor_services.Version`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the Supervisor Service version cannot be deleted in the current state, e.g. the version is not in DEACTIVATED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the SupervisorServices.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor Service with the ID supervisorService or version with the ID {param.name version} could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request, e.g. if it is unable to reach a vSphere Supervisor that has the version enabled.
    pub fn delete(
        &self,
        supervisor_service: &str,
        version: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespace-management/supervisor-services/{supervisorService}/versions/{version}")
                .path(&supervisor_service)
                .path(&version)
                .empty(),
        )
    }

    /// Return the information for the specified Supervisor Service version.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisor-services/{supervisorService}/versions/{version}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices.Versions_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor_service
    /// Identifier of the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    /// ### version
    /// Identifier of the version.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor_services.Version`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information for the specified Supervisor Service version.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor Service with the ID supervisorService or version with the ID {param.name version} could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        supervisor_service: &str,
        version: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisor_services::versions::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisor-services/{supervisorService}/versions/{version}")
                .path(&supervisor_service)
                .path(&version)
                .json(),
        )
    }

    /// Return the information about all versions of the Supervisor Service.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisor-services/{supervisorService}/versions`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.SupervisorServices.Versions_list`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor_service
    /// Identifier of the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of summary of all service versions of the Supervisor Service.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if service with the ID supervisorService could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, supervisor_service: &str) -> C::Output<Vec<crate::api::vcenter::namespace_management::supervisor_services::versions::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisor-services/{supervisorService}/versions")
                .path(&supervisor_service)
                .json(),
        )
    }
}

