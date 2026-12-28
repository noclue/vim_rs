// Auto-generated API structs

/// The Vcenter.Cluster resource provides operations to manage clusters in the vCenter Server.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Cluster<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Cluster<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves information about the cluster corresponding to cluster.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.Read`.
    ///
    /// `GET /api/vcenter/cluster/{cluster}`
    ///
    /// Operation ID: `Vcenter.Cluster_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the cluster associated with cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session id is missing from the request or the corresponding session object cannot be found.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't not have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no cluster associated with cluster in the system.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::vcenter::cluster::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/cluster/{cluster}")
                .path(&cluster)
                .json(),
        )
    }

    /// Returns information about at most 1000 visible (subject to permission checks) clusters in vCenter matching the *Vcenter.Cluster.FilterSpec*.
    ///
    /// `GET /api/vcenter/cluster`
    ///
    /// Operation ID: `Vcenter.Cluster_list`
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the clusters matching the *Vcenter.Cluster.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.UnableToAllocateResource***: if more than 1000 clusters match the *Vcenter.Cluster.FilterSpec*.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(&self, options: &crate::api::vcenter::cluster::ListOptions) -> C::Output<Vec<crate::api::vcenter::cluster::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/cluster")
                .query("clusters", &options.clusters)
                .query("names", &options.names)
                .query("folders", &options.folders)
                .query("datacenters", &options.datacenters)
                .json(),
        )
    }
}

/// The Vcenter.Datacenter resource provides operations to manage datacenters in the vCenter Server.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Datacenter<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Datacenter<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Create a new datacenter in the vCenter inventory
    ///
    /// `POST /api/vcenter/datacenter`
    ///
    /// Operation ID: `Vcenter.Datacenter_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for the new datacenter to be created.
    ///
    ///
    /// ## Returns:
    ///
    /// The identifier of the newly created datacenter
    ///
    /// The response will be an identifier for the resource type: `Datacenter`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a datacenter with the same name is already present.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***:
    /// - if the datacenter name is empty or invalid as per the underlying implementation.
    /// - if the folder is not specified and the system cannot choose a suitable one.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the datacenter folder cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(
        &self,
        body: &crate::api::vcenter::datacenter::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/datacenter")
                .body(&body)
                .json(),
        )
    }

    /// Delete an empty datacenter from the vCenter Server
    ///
    /// `DELETE /api/vcenter/datacenter/{datacenter}`
    ///
    /// Operation ID: `Vcenter.Datacenter_delete`
    ///
    /// ## Parameters:
    ///
    /// ### datacenter
    /// Identifier of the datacenter to be deleted.
    ///
    /// The parameter must be an identifier for the resource type: `Datacenter`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.ResourceInUse***: if the datacenter associated with datacenter is not empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no datacenter associated with datacenter in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn delete(
        &self,
        datacenter: &str,
        options: &crate::api::vcenter::datacenter::DeleteOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/datacenter/{datacenter}")
                .path(&datacenter)
                .query("force", &options.force)
                .empty(),
        )
    }

    /// Retrieves information about the datacenter corresponding to datacenter.
    ///
    /// `GET /api/vcenter/datacenter/{datacenter}`
    ///
    /// Operation ID: `Vcenter.Datacenter_get`
    ///
    /// ## Parameters:
    ///
    /// ### datacenter
    /// Identifier of the datacenter.
    ///
    /// The parameter must be an identifier for the resource type: `Datacenter`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the datacenter associated with datacenter.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no datacenter associated with datacenter in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(&self, datacenter: &str) -> C::Output<crate::api::vcenter::datacenter::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/datacenter/{datacenter}")
                .path(&datacenter)
                .json(),
        )
    }

    /// Returns information about at most 1000 visible (subject to permission checks) datacenters in vCenter matching the *Vcenter.Datacenter.FilterSpec*.
    ///
    /// `GET /api/vcenter/datacenter`
    ///
    /// Operation ID: `Vcenter.Datacenter_list`
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the datacenters matching the *Vcenter.Datacenter.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.UnableToAllocateResource***: if more than 1000 datacenters match the *Vcenter.Datacenter.FilterSpec*.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(&self, options: &crate::api::vcenter::datacenter::ListOptions) -> C::Output<Vec<crate::api::vcenter::datacenter::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/datacenter")
                .query("datacenters", &options.datacenters)
                .query("names", &options.names)
                .query("folders", &options.folders)
                .json(),
        )
    }
}

/// The Datastore resource provides operations for manipulating a datastore.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Datastore<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Datastore<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves information about the datastore indicated by datastore.
    ///
    /// `GET /api/vcenter/datastore/{datastore}`
    ///
    /// Operation ID: `Vcenter.Datastore_get`
    ///
    /// ## Parameters:
    ///
    /// ### datastore
    /// Identifier of the datastore for which information should be retrieved.
    ///
    /// The parameter must be an identifier for the resource type: `Datastore`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the datastore associated with datastore.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the datastore indicated by datastore does not exist.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(&self, datastore: &str) -> C::Output<crate::api::vcenter::datastore::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/datastore/{datastore}")
                .path(&datastore)
                .json(),
        )
    }

    /// Returns information about at most 2500 visible (subject to permission checks) datastores in vCenter matching the *Vcenter.Datastore.FilterSpec*.
    ///
    /// `GET /api/vcenter/datastore`
    ///
    /// Operation ID: `Vcenter.Datastore_list`
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the datastores matching the *Vcenter.Datastore.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the *Vcenter.Datastore.FilterSpec.types* property contains a value that is not supported by the server.
    ///
    /// if the *Vcenter.Datastore.FilterSpec.types* property contains a value that is not supported by the server.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.UnableToAllocateResource***: if more than 2500 datastores match the *Vcenter.Datastore.FilterSpec*.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(&self, options: &crate::api::vcenter::datastore::ListOptions) -> C::Output<Vec<crate::api::vcenter::datastore::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/datastore")
                .query("datastores", &options.datastores)
                .query("names", &options.names)
                .query("types", &options.types)
                .query("folders", &options.folders)
                .query("datacenters", &options.datacenters)
                .json(),
        )
    }
}

/// The Vcenter.Deployment resource provides operations to get the status of the vCenter appliance deployment.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Deployment<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Deployment<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get the current status of the appliance deployment.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/deployment`
    ///
    /// Operation ID: `Vcenter.Deployment_get`
    ///
    /// ## Returns:
    ///
    /// Info structure containing the status information about the appliance.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if appliance state cannot be determined.
    pub fn get(&self) -> C::Output<crate::api::vcenter::deployment::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/deployment")
                .json(),
        )
    }

    /// Rollback a failed appliance so it can be configured once again.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment?action=rollback`
    ///
    /// Operation ID: `Vcenter.Deployment_rollback`
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the appliance is not in FAILED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    pub fn rollback(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment?action=rollback")
                .empty(),
        )
    }
}

/// The Vcenter.EvcModes interface provides operations to work with custom EVC (Enhanced vMotion Compatibility) modes.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct EvcModes<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> EvcModes<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a custom Vcenter.EvcMode.EvcMode object that is returned to the client. The client can then set this EVC mode on VMs/Clusters.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.View`.
    ///
    /// `POST /api/vcenter/evc-modes?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.EvcModes_create$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Spec with information about how to create the EvcMode.
    ///
    ///
    /// ## Returns:
    ///
    /// Newly created EvcMode object.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the createSpec is not valid.
    ///
    /// ***Vapi.Std.Errors.UnverifiedPeer*** if the SSL certificate or thumbprint of the remote connection can't be validated.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if any vCenter Server is not accessible.
    pub fn create_task(
        &self,
        body: &crate::api::vcenter::evc_modes::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/evc-modes?vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// Partition the EvcMode object into its constituent CPU and graphics EvcMode objects.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.View`.
    ///
    /// `POST /api/vcenter/evc-modes?action=partition`
    ///
    /// Operation ID: `Vcenter.EvcModes_partition`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The EvcMode object to partition.
    ///
    ///
    /// ## Returns:
    ///
    /// Partitioned CPU and graphics mode information for the given EvcMode.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is any error in partitioning the EvcMode.
    pub fn partition(&self, body: &crate::api::vcenter::evc_mode::EvcMode) -> C::Output<crate::api::vcenter::evc_modes::PartitionResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/evc-modes?action=partition")
                .body(&body)
                .json(),
        )
    }
}

/// The Folder resource provides operations for manipulating a vCenter Server folder.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Folder<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Folder<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about at most 1000 visible (subject to permission checks) folders in vCenter matching the *Vcenter.Folder.FilterSpec*.
    ///
    /// `GET /api/vcenter/folder`
    ///
    /// Operation ID: `Vcenter.Folder_list`
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the folders matching the *Vcenter.Folder.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the *Vcenter.Folder.FilterSpec.type* property contains a value that is not supported by the server.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.UnableToAllocateResource***: if more than 1000 folders match the *Vcenter.Folder.FilterSpec*.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(&self, options: &crate::api::vcenter::folder::ListOptions) -> C::Output<Vec<crate::api::vcenter::folder::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/folder")
                .query("filter", &options.filter)
                .query("folders", &options.folders)
                .query("names", &options.names)
                .query("parent_folders", &options.parent_folders)
                .query("datacenters", &options.datacenters)
                .json(),
        )
    }
}

/// The Vcenter.FoundationLoadBalancers resource provides operations to manage load balancers(load balancer means foundation load balancer, the same term "load balancer" below has the same meaning) from vCenter Server.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct FoundationLoadBalancers<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> FoundationLoadBalancers<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves information about the load balancer corresponding to the specified foundationLoadBalancer.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/foundation-load-balancers/{foundationLoadBalancer}`
    ///
    /// Operation ID: `Vcenter.FoundationLoadBalancers_get`
    ///
    /// ## Parameters:
    ///
    /// ### foundation_load_balancer
    /// identifier of the load balancer.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.FoundationLoadBalancer`.
    ///
    ///
    /// ## Returns:
    ///
    /// information about the load balancer.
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
    pub fn get(&self, foundation_load_balancer: &str) -> C::Output<crate::api::vcenter::foundation_load_balancers::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/foundation-load-balancers/{foundationLoadBalancer}")
                .path(&foundation_load_balancer)
                .json(),
        )
    }

    /// Returns information about load balancers matching the *Vcenter.FoundationLoadBalancers.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/foundation-load-balancers`
    ///
    /// Operation ID: `Vcenter.FoundationLoadBalancers_list`
    ///
    /// ## Returns:
    ///
    /// the identifier of load balancers matching the *Vcenter.FoundationLoadBalancers.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the filter is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the "System.Read" privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn list(&self, options: &crate::api::vcenter::foundation_load_balancers::ListOptions) -> C::Output<crate::api::vcenter::foundation_load_balancers::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/foundation-load-balancers")
                .query("filter", &options.filter)
                .json(),
        )
    }

    /// Resets password of user "vmware-system-user" (used for debugging purposes only) in the load balancer virtual machine(s).
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `FoundationLoadBalancers.Manage`.
    ///
    /// `POST /api/vcenter/foundation-load-balancers/{foundationLoadBalancer}?action=reset-password`
    ///
    /// Operation ID: `Vcenter.FoundationLoadBalancers_resetPassword`
    ///
    /// ## Parameters:
    ///
    /// ### foundation_load_balancer
    /// identifier of the load balancer.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.FoundationLoadBalancer`.
    ///
    /// ### body
    /// *Vcenter.FoundationLoadBalancers.PasswordSpec* new password to set.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the password is invalid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the reset password is not allowed in the current state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have "FoundationLoadBalancers.Manage" privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the load balancer is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the service is not available.
    pub fn reset_password(
        &self,
        foundation_load_balancer: &str,
        body: &crate::api::vcenter::foundation_load_balancers::PasswordSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/foundation-load-balancers/{foundationLoadBalancer}?action=reset-password")
                .path(&foundation_load_balancer)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Host resource provides operations to manage hosts in the vCenter Server.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Host<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Host<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Connect to the host corresponding to host previously added to the vCenter server.
    ///
    /// `POST /api/vcenter/host/{host}?action=connect`
    ///
    /// Operation ID: `Vcenter.Host_connect`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host to be reconnected.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.AlreadyInDesiredState***: if the host associated with host is already connected.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no host associated with host in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn connect(&self, host: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/host/{host}?action=connect")
                .path(&host)
                .empty(),
        )
    }

    /// Add a new standalone host in the vCenter inventory. The newly connected host will be in connected state. The vCenter Server will verify the SSL certificate before adding the host to its inventory. In the case where the SSL certificate cannot be verified because the Certificate Authority is not recognized or the certificate is self signed, the vCenter Server will fall back to thumbprint verification mode as defined by *Vcenter.Host.CreateSpec.ThumbprintVerification*.
    ///
    /// `POST /api/vcenter/host`
    ///
    /// Operation ID: `Vcenter.Host_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for the new host to be created.
    ///
    ///
    /// ## Returns:
    ///
    /// The newly created identifier of the host in vCenter.
    ///
    /// The response will be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if the host with the same name is already present.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***:
    /// - if the host name is invalid.
    /// - if the host folder is invalid.
    /// - if the SSL thumbprint specified is invalid.
    /// - if the PEM SSL certificate in CreateSpec.sslCertificate is invalid.
    /// - if both CreateSpec.thumbprint and CreateSpec.sslCertificate are set.
    /// - if the CreateSpec.sslCertificate argument is not set, and the CreateSpec.thumbprint argument is set, but the SHA-1 hashing algorithm is currently disabled for computing certificate thumbprints.
    ///
    /// ***Vapi.Std.Errors.InvalidElementType*** if the host folder id does not support vSphere compute resource as its children type.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** if the host is already being managed by another vCenter Server
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the software version on the host is not supported.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user name or password for the administration account on the host are invalid.
    ///
    /// if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no folder associated with the folder property in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error***:
    /// - if installation of VirtualCenter agent on a host fails.
    /// - if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if there are not enough licenses to add the host.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(&self, body: &crate::api::vcenter::host::CreateSpec) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/host")
                .body(&body)
                .json(),
        )
    }

    /// Remove a standalone host from the vCenter Server.
    ///
    /// `DELETE /api/vcenter/host/{host}`
    ///
    /// Operation ID: `Vcenter.Host_delete`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host to be deleted.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.ResourceInUse***: if the host associated with host is in a vCenter cluster
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no host associated with host in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn delete(&self, host: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/host/{host}")
                .path(&host)
                .empty(),
        )
    }

    /// Disconnect the host corresponding to host from the vCenter server
    ///
    /// `POST /api/vcenter/host/{host}?action=disconnect`
    ///
    /// Operation ID: `Vcenter.Host_disconnect`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host to be disconnected.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.AlreadyInDesiredState***: if the host associated with host is already disconnected.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no host associated with host in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn disconnect(&self, host: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/host/{host}?action=disconnect")
                .path(&host)
                .empty(),
        )
    }

    /// Returns information about at most 2500 visible (subject to permission checks) hosts in vCenter matching the *Vcenter.Host.FilterSpec*.
    ///
    /// `GET /api/vcenter/host`
    ///
    /// Operation ID: `Vcenter.Host_list`
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the hosts matching the *Vcenter.Host.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the *Vcenter.Host.FilterSpec.connection_states* property contains a value that is not supported by the server.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.UnableToAllocateResource***: if more than 2500 hosts match the *Vcenter.Host.FilterSpec*.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(&self, options: &crate::api::vcenter::host::ListOptions) -> C::Output<Vec<crate::api::vcenter::host::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/host")
                .query("filter", &options.filter)
                .query("hosts", &options.hosts)
                .query("names", &options.names)
                .query("folders", &options.folders)
                .query("datacenters", &options.datacenters)
                .query("clusters", &options.clusters)
                .query("connection_states", &options.connection_states)
                .query("host_uuids", &options.host_uuids)
                .json(),
        )
    }
}

/// The Network resource provides operations for manipulating a vCenter Server network.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Network<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Network<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about at most 1000 visible (subject to permission checks) networks in vCenter matching the *Vcenter.Network.FilterSpec*.
    ///
    /// `GET /api/vcenter/network`
    ///
    /// Operation ID: `Vcenter.Network_list`
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the networks matching the *Vcenter.Network.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the *Vcenter.Network.FilterSpec.types* property contains a value that is not supported by the server.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.UnableToAllocateResource***: if more than 1000 networks match the *Vcenter.Network.FilterSpec*.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(&self, options: &crate::api::vcenter::network::ListOptions) -> C::Output<Vec<crate::api::vcenter::network::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/network")
                .query("networks", &options.networks)
                .query("names", &options.names)
                .query("types", &options.types)
                .query("folders", &options.folders)
                .query("datacenters", &options.datacenters)
                .json(),
        )
    }
}

/// The Ovfs resource provides operations for deploying Virtual Machines or Virtual Appliances.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Ovfs<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Ovfs<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Deploy an OVF on a resource pool. 
    ///
    ///  Deployment creates a new Virtual Machine(VM) or Virtual Appliance(VApp), from an OVF located on a web-server, in the specified folder and attached to a resource pool. 
    ///
    ///  The descriptor OVF is downloaded, parsed and its validity is verified against the provided deployment constraints(if any). The files referenced in the descriptor are then downloaded and processed. In case of OVA, files are extracted and processed. If file-paths in OVF are not absolute then they are assumed to be relative to the descriptor URL. 
    ///
    ///  The import process consists of two parts: 
    ///    1.  - Create the VMs and/or VApps that make up the entity. 
    ///   2.  - Upload virtual disk contents. 
    ///
    ///
    ///  In part 1: The server creates all inventory objects. If an error occurs while creating inventory objects the import process is aborted, task reflects a failure. 
    ///
    ///  In part 2: The server transfers disk contents using from the URL location. 
    ///
    ///  When the server is done transferring disks, if there are no Guest customization or PowerOn specified the task completes, else those requested operations are performed. 
    ///
    ///  If the import process fails or times out, all created inventory objects are removed, including all virtual disks. Note: if VC is abruptly stopped in the middle of this task cleanup might not be able to happen in time. 
    ///
    ///  This operation only works if the folder's childType includes required VM privilege VirtualMachine.Inventory.Create. 
    ///
    ///  By default Pull mode is leveraged unless user specifies otherwise. On vCenter server the privilege VApp.PullFromUrls is required if default behaviour is performed.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ResourcePool` referenced by the property *Vcenter.Ovfs.DeploySpec.resource_pool* requires `Resource.AssignVMToPool` and `VApp.Import`. 
    ///   -  The resource `Datastore` referenced by the property *Vcenter.Ovfs.DatastoreInfo.datastore* requires `Datastore.AllocateSpace`. 
    ///   -  The resource `Folder` referenced by the property *Vcenter.Ovfs.DeploySpec.folder* requires `VirtualMachine.Inventory.Create` and `VApp.Import`.
    ///
    /// `POST /api/vcenter/ovfs?action=deploy&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Ovfs_deploy$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for deployment.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Vcenter.Ovfs.DeployResult* of the newly created entity.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If any of the specified parameters is invalid.
    ///
    /// ***Vapi.Std.Errors.UnverifiedPeer*** If vCenter Server cannot validate the certificate of the server that supplies the OVF file.  
    ///  The value of the data property of *Vapi.Std.Errors.Error* will be a schema that contains all the properties defined in CertificateInfo.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the resource pool is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the system reports an error while responding to the request.
    pub fn deploy_task(&self, body: &crate::api::vcenter::ovfs::DeploySpec) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/ovfs?action=deploy&vmw-task=true")
                .body(&body)
                .json(),
        )
    }
}

/// The Vcenter.RegisteredTokens resource provides operations to manage registration of VIDB (VMware Identity Broker) tokens.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct RegisteredTokens<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> RegisteredTokens<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// When the Access Token has no overflow claim, applications will be able to use it directly to call APIs. 
    ///
    ///  If the Access Token has overflow claim vCenter will return an authentication error and the application will need to issue Expanded Access Token and then register the pair of Overflow Token and Expanded Token with vCenter before using the Overflow Access Token to access the vCenter API. 
    ///
    ///  This operation register Expanded Access Token with vCenter to allow applications to use the corresponding Overflow Access Token to access the vCenter API. 
    ///
    ///  The Overflow Access Token must be used to authenticate the register call for its corresponding Expanded Access Token.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `POST /api/vcenter/registered-tokens`
    ///
    /// Operation ID: `Vcenter.RegisteredTokens_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The CreateSpec for the token.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the CreateSpec contains invalid data.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: for generic errors in the service implementation
    pub fn create(
        &self,
        body: &crate::api::vcenter::registered_tokens::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/registered-tokens")
                .body(&body)
                .empty(),
        )
    }
}

/// The ResourcePool resource provides operations for manipulating a vCenter Server resource pool. 
///
///  This resource does not include virtual appliances in the inventory of resource pools even though part of the behavior of a virtual appliance is to act like a resource pool.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ResourcePool<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ResourcePool<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a resource pool.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ResourcePool` referenced by the property *Vcenter.ResourcePool.CreateSpec.parent* requires `Resource.CreatePool`.
    ///
    /// `POST /api/vcenter/resource-pool`
    ///
    /// Operation ID: `Vcenter.ResourcePool_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification of the new resource pool to be created, see *Vcenter.ResourcePool.CreateSpec*.
    ///
    ///
    /// ## Returns:
    ///
    /// The identifier of the newly created resource pool.
    ///
    /// The response will be an identifier for the resource type: `ResourcePool`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If a parameter passed in the spec is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the resource specified in parent could not be found
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** If the specified resource in parent is not accessible.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if any of the resources needed to create the resource pool could not be allocated.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the system is unable to communicate with a service to complete the request.
    pub fn create(
        &self,
        body: &crate::api::vcenter::resource_pool::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/resource-pool")
                .body(&body)
                .json(),
        )
    }

    /// Deletes a resource pool.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `DELETE /api/vcenter/resource-pool/{resourcePool}`
    ///
    /// Operation ID: `Vcenter.ResourcePool_delete`
    ///
    /// ## Parameters:
    ///
    /// ### resource_pool
    /// Identifier of the resource pool to be deleted.
    ///
    /// The parameter must be an identifier for the resource type: `ResourcePool`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the resource pool is a root resource pool.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the resource pool is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the system is unable to communicate with a service to complete the request.
    pub fn delete(&self, resource_pool: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/resource-pool/{resourcePool}")
                .path(&resource_pool)
                .empty(),
        )
    }

    /// Retrieves information about the resource pool indicated by resourcePool.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ResourcePool` referenced by the parameter resourcePool requires `System.Read`.
    ///
    /// `GET /api/vcenter/resource-pool/{resourcePool}`
    ///
    /// Operation ID: `Vcenter.ResourcePool_get`
    ///
    /// ## Parameters:
    ///
    /// ### resource_pool
    /// Identifier of the resource pool for which information should be retrieved.
    ///
    /// The parameter must be an identifier for the resource type: `ResourcePool`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the resource pool.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the resource pool indicated by resourcePool does not exist.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the system is unable to communicate with a service to complete the request.
    pub fn get(&self, resource_pool: &str) -> C::Output<crate::api::vcenter::resource_pool::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/resource-pool/{resourcePool}")
                .path(&resource_pool)
                .json(),
        )
    }

    /// Returns information about at most 1000 visible (subject to permission checks) resource pools in vCenter matching the *Vcenter.ResourcePool.FilterSpec*.
    ///
    /// `GET /api/vcenter/resource-pool`
    ///
    /// Operation ID: `Vcenter.ResourcePool_list`
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the resource pools matching the *Vcenter.ResourcePool.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.UnableToAllocateResource***: If more than 1000 resource pools match the *Vcenter.ResourcePool.FilterSpec*.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the system is unable to communicate with a service to complete the request.
    pub fn list(&self, options: &crate::api::vcenter::resource_pool::ListOptions) -> C::Output<Vec<crate::api::vcenter::resource_pool::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/resource-pool")
                .query("resource_pools", &options.resource_pools)
                .query("names", &options.names)
                .query("parent_resource_pools", &options.parent_resource_pools)
                .query("datacenters", &options.datacenters)
                .query("hosts", &options.hosts)
                .query("clusters", &options.clusters)
                .json(),
        )
    }

    /// Updates the configuration of a resource pool.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ResourcePool` referenced by the parameter resourcePool requires `Resource.EditPool`.
    ///
    /// `PATCH /api/vcenter/resource-pool/{resourcePool}`
    ///
    /// Operation ID: `Vcenter.ResourcePool_update`
    ///
    /// ## Parameters:
    ///
    /// ### resource_pool
    /// Identifier of the resource pool.
    ///
    /// The parameter must be an identifier for the resource type: `ResourcePool`.
    ///
    /// ### body
    /// Specification for updating the configuration of the resource pool.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If any of the specified parameters is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the resource pool is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** If any of the resources needed to reconfigure the resource pool could not be allocated.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the system is unable to communicate with a service to complete the request.
    pub fn update(
        &self,
        resource_pool: &str,
        body: &crate::api::vcenter::resource_pool::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/resource-pool/{resourcePool}")
                .path(&resource_pool)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.System resource contains operations for negotiating API communication parameters including release ID. 
///
///  Software developers obtain a list of supported API release IDs from vCenter documentation or as part of the client library (SDK) they work with at the time they develop and test a solution. The software solution initiates a handshake by sending a prioritized list of release IDs supported by the solution. The server selects the first release ID it supports from the list. 
///
///  Negotiating API release ID is necessary to use APIs utilizing inheritance based polymorphism. These include all VI/JSON APIs and a set of vSphere Automation APIs. vSphere Automation APIs that require API release ID state this in their documentation. Consult the Programming Guide and API reference documentation of specific operations for more information.
///
/// This resource was added in __vSphere API 8.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct System<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> System<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Negotiates common parameters for API communication. 
    ///
    ///  This operation selects mutually supported choices from the *Vcenter.System.HelloSpec.api_releases* list.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// `POST /api/vcenter/system?action=hello`
    ///
    /// Operation ID: `Vcenter.System_hello`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Client capabilities including list of supported API release IDs.
    ///
    ///
    /// ## Returns:
    ///
    /// Common parameters for API communication.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the list of client provided release IDs (*Vcenter.System.HelloSpec.api_releases*) is empty or the list is longer then 128 releases or given release ID is longer then 64 characters.
    pub fn hello(&self, body: &crate::api::vcenter::system::HelloSpec) -> C::Output<crate::api::vcenter::system::HelloResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/system?action=hello")
                .body(&body)
                .json(),
        )
    }
}

/// The Vcenter.VM resource provides operations for managing the lifecycle of a virtual machine.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Vm<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Vm<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a virtual machine from an existing virtual machine. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `Datastore` referenced by the property *Vcenter.VM.DiskCloneSpec.datastore* requires `Datastore.AllocateSpace`. 
    ///   -  The resource `Datastore` referenced by the property *Vcenter.VM.ClonePlacementSpec.datastore* requires `Datastore.AllocateSpace`. 
    ///   -  The resource `Folder` referenced by the property *Vcenter.VM.ClonePlacementSpec.folder* requires `VirtualMachine.Inventory.CreateFromExisting`. 
    ///   -  The resource `ResourcePool` referenced by the property *Vcenter.VM.ClonePlacementSpec.resource_pool* requires `Resource.AssignVMToPool`. 
    ///   -  The resource `VirtualMachine` referenced by the property *Vcenter.VM.CloneSpec.source* requires `VirtualMachine.Provisioning.Clone`.
    ///
    /// `POST /api/vcenter/vm?action=clone`
    ///
    /// Operation ID: `Vcenter.VM_clone`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Virtual machine clone specification.
    ///
    ///
    /// ## Returns:
    ///
    /// ID of newly-created virtual machine.
    ///
    /// The response will be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a virtual machine with the specified name already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if any of the specified parameters are invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if any of the resources specified in spec could not be found
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if a specified resource (eg. host) is not accessible.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if any of the resources needed to clone the virtual machine could not be allocated.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn clone(&self, body: &crate::api::vcenter::vm::CloneSpec) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm?action=clone")
                .body(&body)
                .json(),
        )
    }

    /// Creates a virtual machine from an existing virtual machine. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `Datastore` referenced by the property *Vcenter.VM.DiskCloneSpec.datastore* requires `Datastore.AllocateSpace`. 
    ///   -  The resource `Datastore` referenced by the property *Vcenter.VM.ClonePlacementSpec.datastore* requires `Datastore.AllocateSpace`. 
    ///   -  The resource `Folder` referenced by the property *Vcenter.VM.ClonePlacementSpec.folder* requires `VirtualMachine.Inventory.CreateFromExisting`. 
    ///   -  The resource `ResourcePool` referenced by the property *Vcenter.VM.ClonePlacementSpec.resource_pool* requires `Resource.AssignVMToPool`. 
    ///   -  The resource `VirtualMachine` referenced by the property *Vcenter.VM.CloneSpec.source* requires `VirtualMachine.Provisioning.Clone`.
    ///
    /// `POST /api/vcenter/vm?action=clone&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.VM_clone$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Virtual machine clone specification.
    ///
    ///
    /// ## Returns:
    ///
    /// ID of newly-created virtual machine.
    ///
    /// The response will be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a virtual machine with the specified name already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if any of the specified parameters are invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if any of the resources specified in spec could not be found
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if a specified resource (eg. host) is not accessible.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if any of the resources needed to clone the virtual machine could not be allocated.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn clone_task(&self, body: &crate::api::vcenter::vm::CloneSpec) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm?action=clone&vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// Creates a virtual machine.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `Folder` referenced by the property *Vcenter.VM.InventoryPlacementSpec.folder* requires `VirtualMachine.Inventory.Create`. 
    ///   -  The resource `ResourcePool` referenced by the property *Vcenter.VM.ComputePlacementSpec.resource_pool* requires `Resource.AssignVMToPool`. 
    ///   -  The resource `Datastore` referenced by the property *Vcenter.VM.StoragePlacementSpec.datastore* requires `Datastore.AllocateSpace`. 
    ///   -  The resource `Network` referenced by the property *Vcenter.Vm.Hardware.Ethernet.BackingSpec.network* requires `Network.Assign`.
    ///
    /// `POST /api/vcenter/vm`
    ///
    /// Operation ID: `Vcenter.VM_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Virtual machine specification.
    ///
    ///
    /// ## Returns:
    ///
    /// ID of newly-created virtual machine.
    ///
    /// The response will be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a virtual machine with the specified name already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if any of the specified parameters are invalid.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** if any of the specified storage addresses (eg. IDE, SATA, SCSI, NVMe) result in a storage address conflict.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if guest_OS is not supported for the requested virtual hardware version and spec includes missing or `null` properties that default to guest-specific values.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if any of the resources specified in spec could not be found
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if a specified resource (eg. host) is not accessible.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if any of the resources needed to create the virtual machine could not be allocated.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(&self, body: &crate::api::vcenter::vm::CreateSpec) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm")
                .body(&body)
                .json(),
        )
    }

    /// Deletes a virtual machine.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.Inventory.Delete`.
    ///
    /// `DELETE /api/vcenter/vm/{vm}`
    ///
    /// Operation ID: `Vcenter.VM_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is running (powered on).
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn delete(&self, vm: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/vm/{vm}")
                .path(&vm)
                .empty(),
        )
    }

    /// Returns information about a virtual machine.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `System.Read`.
    ///
    /// `GET /api/vcenter/vm/{vm}`
    ///
    /// Operation ID: `Vcenter.VM_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified virtual machine.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}")
                .path(&vm)
                .json(),
        )
    }

    /// Create an instant clone of an existing virtual machine.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the property *Vcenter.VM.InstantCloneSpec.source* requires `VirtualMachine.Provisioning.Clone` and `VirtualMachine.Inventory.CreateFromExisting`. 
    ///   -  The resource `Folder` referenced by the property *Vcenter.VM.InstantClonePlacementSpec.folder* requires `VirtualMachine.Interact.PowerOn`. 
    ///   -  The resource `ResourcePool` referenced by the property *Vcenter.VM.InstantClonePlacementSpec.resource_pool* requires `Resource.AssignVMToPool`. 
    ///   -  The resource `Datastore` referenced by the property *Vcenter.VM.InstantClonePlacementSpec.datastore* requires `Datastore.AllocateSpace`. 
    ///   -  The resource `Network` referenced by the property *Vcenter.Vm.Hardware.Ethernet.BackingSpec.network* requires `Network.Assign`.
    ///
    /// `POST /api/vcenter/vm?action=instant-clone`
    ///
    /// Operation ID: `Vcenter.VM_instantClone`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Virtual machine InstantCloneSpec.
    ///
    ///
    /// ## Returns:
    ///
    /// ID of newly-created virtual machine.
    ///
    /// The response will be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a virtual machine with the specified name already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if any of the specified parameters are invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if any of the resources specified in spec could not be found
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if a specified resource (eg. host) is not accessible.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if any of the resources needed to create an instant clone could not be allocated.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn instant_clone(
        &self,
        body: &crate::api::vcenter::vm::InstantCloneSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm?action=instant-clone")
                .body(&body)
                .json(),
        )
    }

    /// Returns information about at most 4000 visible (subject to permission checks) virtual machines in vCenter matching the *Vcenter.VM.FilterSpec*.
    ///
    /// `GET /api/vcenter/vm`
    ///
    /// Operation ID: `Vcenter.VM_list`
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the virtual machines matching the *Vcenter.VM.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the *Vcenter.VM.FilterSpec.power_states* property contains a value that is not supported by the server.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.UnableToAllocateResource***: if more than 4000 virtual machines match the *Vcenter.VM.FilterSpec*.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(&self, options: &crate::api::vcenter::vm::ListOptions) -> C::Output<Vec<crate::api::vcenter::vm::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm")
                .query("vms", &options.vms)
                .query("names", &options.names)
                .query("folders", &options.folders)
                .query("datacenters", &options.datacenters)
                .query("hosts", &options.hosts)
                .query("clusters", &options.clusters)
                .query("resource_pools", &options.resource_pools)
                .query("power_states", &options.power_states)
                .json(),
        )
    }

    /// Creates a virtual machine from existing virtual machine files on storage.
    ///
    /// This operation was added in __vSphere API 6.8.7__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `Datastore` referenced by the property *Vcenter.VM.RegisterSpec.datastore* requires `System.Read`. 
    ///   -  The resource `Folder` referenced by the property *Vcenter.VM.InventoryPlacementSpec.folder* requires `VirtualMachine.Inventory.Register`. 
    ///   -  The resource `ResourcePool` referenced by the property *Vcenter.VM.ComputePlacementSpec.resource_pool* requires `Resource.AssignVMToPool`.
    ///
    /// `POST /api/vcenter/vm?action=register`
    ///
    /// Operation ID: `Vcenter.VM_register`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification of the location of the virtual machine files and the placement of the new virtual machine.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the newly-created virtual machine.
    ///
    /// The response will be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a virtual machine with the specified name already exists or if a virtual machine using the specified virtual machine files already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if any of the specified parameters are invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if any of the resources specified in spec could not be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if a specified resource (eg. host) is not accessible.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if any of the resources needed to register the virtual machine could not be allocated.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn register(&self, body: &crate::api::vcenter::vm::RegisterSpec) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm?action=register")
                .body(&body)
                .json(),
        )
    }

    /// Relocates a virtual machine based on the specification. The parts of the virtual machine that can move are: FOLDER, RESOURCE_POOL, HOST, CLUSTER and DATASTORE of home of the virtual machine and disks. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `Resource.ColdMigrate`. 
    ///   -  The resource `ResourcePool` referenced by the property *Vcenter.VM.RelocatePlacementSpec.resource_pool* requires `Resource.AssignVMToPool`.
    ///
    /// `POST /api/vcenter/vm/{vm}?action=relocate`
    ///
    /// Operation ID: `Vcenter.VM_relocate`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Existing Virtual machine to relocate.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Relocate specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if any of the specified parameters are invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if any of the resources specified in spec or the given "vm" could not be found
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if a specified resource (eg. host) is not accessible.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn relocate(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::RelocateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}?action=relocate")
                .path(&vm)
                .body(&body)
                .empty(),
        )
    }

    /// Relocates a virtual machine based on the specification. The parts of the virtual machine that can move are: FOLDER, RESOURCE_POOL, HOST, CLUSTER and DATASTORE of home of the virtual machine and disks. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `Resource.ColdMigrate`. 
    ///   -  The resource `ResourcePool` referenced by the property *Vcenter.VM.RelocatePlacementSpec.resource_pool* requires `Resource.AssignVMToPool`.
    ///
    /// `POST /api/vcenter/vm/{vm}?action=relocate&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.VM_relocate$Task`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Existing Virtual machine to relocate.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Relocate specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if any of the specified parameters are invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if any of the resources specified in spec or the given "vm" could not be found
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if a specified resource (eg. host) is not accessible.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn relocate_task(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::RelocateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}?action=relocate&vmw-task=true")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }

    /// Removes the virtual machine corresponding to vm from the vCenter inventory without removing any of the virtual machine's files from storage. All high-level information stored with the management server (ESXi or vCenter) is removed, including information such as statistics, resource pool association, permissions, and alarms.
    ///
    /// This operation was added in __vSphere API 6.8.7__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.Inventory.Unregister`.
    ///
    /// `POST /api/vcenter/vm/{vm}?action=unregister`
    ///
    /// Operation ID: `Vcenter.VM_unregister`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Identifier of the virtual machine to be unregistered.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is running (powered on).
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no virtual machine associated with vm in the system.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy performing another operation.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn unregister(&self, vm: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}?action=unregister")
                .path(&vm)
                .empty(),
        )
    }
}

