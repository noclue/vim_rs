// Auto-generated API structs

/// The Vcenter.Namespaces.Access resource provides operations to manage access control of subjects on namespaces.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Access<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Access<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Set up access control for the subject on given domain on the namespace.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `Namespaces.Configure`.
    ///
    /// `POST /api/vcenter/namespaces/instances/{namespace}/access/{domain}/{subject}`
    ///
    /// Operation ID: `Vcenter.Namespaces.Access_create`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier for the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    /// ### domain
    /// The domain of the subject.
    ///
    /// ### subject
    /// The principal for this operation.
    ///
    /// ### r#type
    /// The type of subject (USER or GROUP).
    ///
    /// Possible values:
    ///   - `USER`: Single user.
    ///   - `GROUP`: Group of users.
    ///
    ///
    /// For more information see: *Vcenter.Namespaces.Access.SubjectType*.
    ///
    /// ### body
    /// Information about the access control to be created.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if the specified principal on given domain is already associated with a role on the namespace.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the namespace is marked for deletion or the associated cluster is being disabled.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors or if an invalid type is specified.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the specified principal on given domain is not associated with the namespace, or when the user or group does not come from vSphere SSO and the OWNER role is being granted.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Configure privilege or the namespace identifier begins with "vmware-system" prefix.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if namespace cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        namespace: &str,
        domain: &str,
        subject: &str,
        r#type: &crate::api::vcenter::namespaces::access::SubjectType,
        body: &crate::api::vcenter::namespaces::access::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespaces/instances/{namespace}/access/{domain}/{subject}")
                .path(&namespace)
                .path(&domain)
                .path(&subject)
                .query("type", &r#type)
                .body(&body)
                .empty(),
        )
    }

    /// Remove access control of the subject on given domain from the namespace.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `Namespaces.Configure`.
    ///
    /// `DELETE /api/vcenter/namespaces/instances/{namespace}/access/{domain}/{subject}`
    ///
    /// Operation ID: `Vcenter.Namespaces.Access_delete`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier for the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    /// ### domain
    /// The domain of the subject.
    ///
    /// ### subject
    /// The principal for this operation.
    ///
    /// ### r#type
    /// The type of subject (USER or GROUP).
    ///
    /// Possible values:
    ///   - `USER`: Single user.
    ///   - `GROUP`: Group of users.
    ///
    ///
    /// For more information see: *Vcenter.Namespaces.Access.SubjectType*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the namespace is marked for deletion or the associated cluster is being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the specified principal on given domain is not associated with the namespace.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Configure privilege or the namespace identifier begins with "vmware-system" prefix.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if namespace cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(
        &self,
        namespace: &str,
        domain: &str,
        subject: &str,
        r#type: &crate::api::vcenter::namespaces::access::SubjectType,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespaces/instances/{namespace}/access/{domain}/{subject}")
                .path(&namespace)
                .path(&domain)
                .path(&subject)
                .query("type", &r#type)
                .empty(),
        )
    }

    /// Get the information about the access control of the subject on given domain on the namespace.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespaces/instances/{namespace}/access/{domain}/{subject}`
    ///
    /// Operation ID: `Vcenter.Namespaces.Access_get`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier for the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    /// ### domain
    /// The domain of the subject.
    ///
    /// ### subject
    /// The principal for this operation.
    ///
    /// ### r#type
    /// The type of subject (USER or GROUP).
    ///
    /// Possible values:
    ///   - `USER`: Single user.
    ///   - `GROUP`: Group of users.
    ///
    ///
    /// For more information see: *Vcenter.Namespaces.Access.SubjectType*.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the subject including the type and the role on the namespace.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the specified principal on given domain is not associated with the namespace.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if namespace cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        namespace: &str,
        domain: &str,
        subject: &str,
        r#type: &crate::api::vcenter::namespaces::access::SubjectType,
    ) -> C::Output<crate::api::vcenter::namespaces::access::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/instances/{namespace}/access/{domain}/{subject}")
                .path(&namespace)
                .path(&domain)
                .path(&subject)
                .query("type", &r#type)
                .json(),
        )
    }

    /// Set new access control on the namespace for the subject on given domain.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `Namespaces.Configure`.
    ///
    /// `PUT /api/vcenter/namespaces/instances/{namespace}/access/{domain}/{subject}`
    ///
    /// Operation ID: `Vcenter.Namespaces.Access_set`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier for the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    /// ### domain
    /// The domain of the subject.
    ///
    /// ### subject
    /// The principal for this operation.
    ///
    /// ### r#type
    /// The type of subject (USER or GROUP).
    ///
    /// Possible values:
    ///   - `USER`: Single user.
    ///   - `GROUP`: Group of users.
    ///
    ///
    /// For more information see: *Vcenter.Namespaces.Access.SubjectType*.
    ///
    /// ### body
    /// Information about the new access control to be assigned.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the namespace is marked for deletion or the associated cluster is being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the specified principal on given domain is not associated with the namespace, or when changing to OWNER permission for a user or group coming from an external identity provider.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors or if an invalid type is specified.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Configure privilege or the namespace identifier begins with "vmware-system" prefix.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if namespace cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn set(
        &self,
        namespace: &str,
        domain: &str,
        subject: &str,
        r#type: &crate::api::vcenter::namespaces::access::SubjectType,
        body: &crate::api::vcenter::namespaces::access::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/namespaces/instances/{namespace}/access/{domain}/{subject}")
                .path(&namespace)
                .path(&domain)
                .path(&subject)
                .query("type", &r#type)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Namespaces.Instances resource provides operations to create and delete a namespace object. In this version, an Instance is an abstraction around a Kubernetes namespace.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Instances<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Instances<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Create a namespace object on a single vSphere cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the property *Vcenter.Namespaces.Instances.CreateSpec.cluster* requires `Namespaces.Configure`.
    ///
    /// `POST /api/vcenter/namespaces/instances`
    ///
    /// Operation ID: `Vcenter.Namespaces.Instances_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The specification for setting up the namespace.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a namespace with the same name exists in vCenter server.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors or if an invalid name is specified.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated Supervisor cluster is being disabled or if the associated Supervisor cluster is being restored from a backup. When a Supervisor cluster is restored, there's a window of time during which the restored Supervisor cluster's state is being synchronized back to vCenter. During that time, namespace creation is not allowed.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if*Vcenter.Namespaces.Instances.CreateSpec.cluster* is not enabled for Namespaces, or if the networks field is set when the *Vcenter.Namespaces.Instances.CreateSpec.cluster* hosting the namespace uses NSXT_CONTAINER_PLUGIN or NSX_VPC as its network provider, or if the Supervisor cluster does not support customizable VM classes.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Configure privilege or the namespace identifier begins with "vmware-system" prefix.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if *Vcenter.Namespaces.Instances.CreateSpec.cluster* is not registered on this vCenter server.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        body: &crate::api::vcenter::namespaces::instances::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespaces/instances")
                .body(&body)
                .empty(),
        )
    }

    /// Create a namespace object on a Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the property *Vcenter.Namespaces.Instances.CreateSpecV2.supervisor* requires `Namespaces.Configure`.
    ///
    /// `POST /api/vcenter/namespaces/instances/v2`
    ///
    /// Operation ID: `Vcenter.Namespaces.Instances_createV2`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The specification for setting up the namespace.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a namespace with the same name exists in vCenter server.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors or if an invalid name is specified.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated Supervisor is being disabled or if the associated Supervisor is being restored from a backup. When a Supervisor is restored, there's a window of time during which the restored Supervisor's state is being synchronized back to vCenter. During that time, namespace creation is not allowed.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor is not enabled for Namespaces, or if the networks field is set when the Supervisor hosting the namespace uses NSXT_CONTAINER_PLUGIN or NSX_VPC as its network provider, or if the Supervisor does not support customizable VM classes.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Configure privilege or the namespace identifier begins with "vmware-system" prefix.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor is not registered on this vCenter server.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create_v2(
        &self,
        body: &crate::api::vcenter::namespaces::instances::CreateSpecV2,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespaces/instances/v2")
                .body(&body)
                .empty(),
        )
    }

    /// Delete the namespace object in the cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `Namespaces.Configure`.
    ///
    /// `DELETE /api/vcenter/namespaces/instances/{namespace}`
    ///
    /// Operation ID: `Vcenter.Namespaces.Instances_delete`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier for the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the associated Supervisor cluster is being restored from a backup. When a Supervisor cluster is restored, there's a window of time during which the restored Supervisor cluster's state is being synchronized back to vCenter. During that time, namespace deletion is not allowed.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Configure privilege or the namespace identifier begins with "vmware-system" prefix.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified namespace could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(&self, namespace: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespaces/instances/{namespace}")
                .path(&namespace)
                .empty(),
        )
    }

    /// Returns information about a specific namespace on a single vSphere cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespaces/instances/{namespace}`
    ///
    /// Operation ID: `Vcenter.Namespaces.Instances_get`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier for the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the desired state of the specified namespace.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if namespace could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, namespace: &str) -> C::Output<crate::api::vcenter::namespaces::instances::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/instances/{namespace}")
                .path(&namespace)
                .json(),
        )
    }

    /// Returns information about a specific namespace on a Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespaces/instances/v2/{namespace}`
    ///
    /// Operation ID: `Vcenter.Namespaces.Instances_getV2`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier for the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the desired state of the specified namespace on a Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if namespace could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get_v2(&self, namespace: &str) -> C::Output<crate::api::vcenter::namespaces::instances::InfoV2> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/instances/v2/{namespace}")
                .path(&namespace)
                .json(),
        )
    }

    /// Returns the information about all namespaces in this vCenter Server. The information is tied to a single vSphere cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/vcenter/namespaces/instances`
    ///
    /// Operation ID: `Vcenter.Namespaces.Instances_list`
    ///
    /// ## Returns:
    ///
    /// Information about all namespaces in this vCenter server.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::namespaces::instances::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/instances")
                .json(),
        )
    }

    /// Returns the information about all namespaces in this vCenter Server. The information is tied to a Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/vcenter/namespaces/instances/v2`
    ///
    /// Operation ID: `Vcenter.Namespaces.Instances_listV2`
    ///
    /// ## Returns:
    ///
    /// Information about all namespaces in this vCenter server.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list_v2(&self) -> C::Output<Vec<crate::api::vcenter::namespaces::instances::SummaryV2>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/instances/v2")
                .json(),
        )
    }

    /// Register an existing virtual machine as VM Service managed VM. 
    ///
    /// This API reads data stored in a VM's ExtraConfig to create a Kubernetes resource that may be used to lifecycle manage the VM. This process may also result in the creation of a Secret or ConfigMap resource for the VM's bootstrap data. Finally, a PersistentVolumeClaim resource may be created for each of the first-class disks attached to the VM. 
    ///
    /// This API will not create network resources if they do not already exist in the Supervisor. 
    ///
    /// Additionally, after a restore operation by a VADP based data protection vendor, or a failover/failback by a disaster recovery solution, this API can be invoked to re-sync the state of the Kubernetes resources on Supervisor with the configuration of the restored VM. Typically, this involves a new volume (backed by a PersistentVolumeClaim) being created for each of the restored disks of a VM. Finally, the VirtualMachine custom resource on Supervisor is updated with the configuration from the restored virtual machine and the new volume references. 
    ///
    /// This API can also be invoked after a subset of a VM Service virtual machine's virtual disks are directly restored from a backup vendor. In which case, the API detects which disks have been restored and creates new volumes (backed by a PersistentVolumeClaim) for each restored disk. Finally, the VirtualMachine custom resource on Supervisor is updated with the new volume references. 
    ///
    /// This API triggers a non-cancellable task and returns its identifier which can be queried by calling the cis Tasks get operation. The task is retained as per the default retention rules configured in vCenter. 
    ///
    /// This is a non-idempotent API that creates custom resources on the Supervisor as a side effect. If the API returns an error VI admin might need to manually address them before attempting registration again.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `Namespaces.Configure`.
    ///
    /// `POST /api/vcenter/namespaces/instances/{namespace}/registervm`
    ///
    /// Operation ID: `Vcenter.Namespaces.Instances_registerVM`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier for the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    /// ### body
    /// Specification for registering the virtual machine.
    ///
    ///
    /// ## Returns:
    ///
    /// The task identifier for the register operation.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.cis.task`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the virtual machine or the network configuration override in the spec is invalid.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor does not support registering a virtual machine as VM Service managed VM.
    ///
    /// ***Vapi.Std.Errors.AlreadyInDesiredState*** if the Supervisor only supports registering new virtual machines and the requested virtual machine already exists on Supervisor.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Configure privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if namespace with the name namespace or virtual machine with the spec could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn register_vm(
        &self,
        namespace: &str,
        body: &crate::api::vcenter::namespaces::instances::RegisterVmSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespaces/instances/{namespace}/registervm")
                .path(&namespace)
                .body(&body)
                .json(),
        )
    }

    /// Set a new configuration on the namespace object. The specified configuration is applied in entirety and will replace the current configuration fully.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `Namespaces.Configure`.
    ///
    /// `PUT /api/vcenter/namespaces/instances/{namespace}`
    ///
    /// Operation ID: `Vcenter.Namespaces.Instances_set`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier for the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    /// ### body
    /// New specification for the namespace.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contain any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the namespace is marked for deletion or if the associated Supervisor cluster is being disabled or if the associated Supervisor cluster is being restored from a backup. When a Supervisor cluster is restored, there's a window of time during which the restored Supervisor cluster's state is being synchronized back to vCenter. During that time, namespace configuration modifications are not allowed.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if customizable VM classes are not supported for this Supervisor cluster.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Configure privilege or the namespace identifier begins with "vmware-system" prefix.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if namespace with the name namespace could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn set(
        &self,
        namespace: &str,
        body: &crate::api::vcenter::namespaces::instances::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/namespaces/instances/{namespace}")
                .path(&namespace)
                .body(&body)
                .empty(),
        )
    }

    /// Update the namespace object. The specified configuration is applied partially and missing or `null` fields in spec will leave those parts of configuration as-is.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `Namespaces.Configure`.
    ///
    /// `PATCH /api/vcenter/namespaces/instances/{namespace}`
    ///
    /// Operation ID: `Vcenter.Namespaces.Instances_update`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier for the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    /// ### body
    /// Specification for updating the namespace.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contain any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the namespace is marked for deletion or if the associated Supervisor cluster is being disabled or if the associated Supervisor cluster is being restored from a backup. When a Supervisor cluster is restored, there's a window of time during which the restored Supervisor cluster's state is being synchronized back to vCenter. During that time, namespace configuration modifications are not allowed.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if customizable VM classes are not supported for this Supervisor cluster.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Configure privilege or the namespace identifier begins with "vmware-system" prefix.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if namespace with the name namespace could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        namespace: &str,
        body: &crate::api::vcenter::namespaces::instances::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespaces/instances/{namespace}")
                .path(&namespace)
                .body(&body)
                .empty(),
        )
    }
}

/// This resource is deprecated as of __vSphere API 9.1.0.0__.  Use VCF Automation for all namespace self-service use cases. 
///
/// The Vcenter.Namespaces.NamespaceSelfService resource provides operations to activate and deactivate a namespace template that empowers users as self-service namespace users. If the service is activated on a cluster, users can create Supervisor Namespaces through kubectl create namespace command without the need of extra assistance.
///
/// This resource was added in __vSphere API 7.0.2.00100__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct NamespaceSelfService<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> NamespaceSelfService<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Activate Namespace Self Service on the cluster on which vSphere Namespaces enabled. This operation empowers Dev Users/Groups as self-service namespace users to create Supervisor Namespaces through kubectl create namespace command. activate requires the availability of one or more templates in the system. A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters. If a Supervisor running on the specified vSphere Cluster is running on additional vSphere Clusters, this operation will apply to Supervisor components running on the other vSphere Clusters in addition to the specified vSphere Cluster. To call this API on a Supervisor with multiple vSphere Clusters, use com.vmware.vcenter.namespace_management.supervisors.Topology#get to get the vSphere Clusters associated with the given Supervisor. Any cluster from the list returned can be used as the input of this API.
    ///
    /// This operation was added in __vSphere API 7.0.2.00100__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Namespaces.SelfServiceManage`.
    ///
    /// `POST /api/vcenter/namespaces/namespace-self-service/{cluster}?action=activate`
    ///
    /// Operation ID: `Vcenter.Namespaces.NamespaceSelfService_activate`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster on which vSphere Namespaces will be enabled.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if the cluster already has Namespace Self Service activated.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the service is marked for deactivation or the associated cluster is being disabled or no namespace template exists in the system.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.SelfServiceManage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster with vSphere Namespaces enabled could not be located or no namespace templates exists.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the specified cluster is not licensed.
    #[deprecated]
    pub fn activate(&self, cluster: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespaces/namespace-self-service/{cluster}?action=activate")
                .path(&cluster)
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Activate Namespace Self Service on the cluster after configuring namespace template. This is another variant of activate except configures template before activation. The template configuration includes either creating a new template or updating the existing template, depending on the template's existence. Here is supported the flow of actions using the activateWithTemplate call: 1. Activate with the new template using activateWithTemplate call. 2. Deactivate using deactivate call. 3. Active with updating the existing template using activateWithTemplate. A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters. If a Supervisor running on the specified vSphere Cluster is running on additional vSphere Clusters, this operation will apply to Supervisor components running on the other vSphere Clusters in addition to the specified vSphere Cluster. To call this API on a Supervisor with multiple vSphere Clusters, use com.vmware.vcenter.namespace_management.supervisors.Topology#get to get the vSphere Clusters associated with the given Supervisor. Any cluster from the list returned can be used as the input of this API.
    ///
    /// This operation was added in __vSphere API 7.0.2.00100__.
    ///
    /// `POST /api/vcenter/namespaces/namespace-self-service/{cluster}?action=activateWithTemplate`
    ///
    /// Operation ID: `Vcenter.Namespaces.NamespaceSelfService_activateWithTemplate`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster on which vSphere Namespaces will be enabled.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Specification for activating namespace self service on the cluster by granting users/groups to create Supervisor Namespaces.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if the cluster already has Namespace Self Service activated.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contain any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the service is marked for deactivation or the associated cluster is being disabled.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.SelfServiceManage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster with vSphere Namespaces enabled could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the specified cluster is not licensed.
    #[deprecated]
    pub fn activate_with_template(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::namespaces::namespace_self_service::ActivateTemplateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespaces/namespace-self-service/{cluster}?action=activateWithTemplate")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Deactivate Namespace Self Service on the cluster on which vSphere Namespaces enabled. This operation reverses Dev Users/Group's self-service namespace capability on the cluster. A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters. If a Supervisor running on the specified vSphere Cluster is running on additional vSphere Clusters, this operation will apply to Supervisor components running on the other vSphere Clusters in addition to the specified vSphere Cluster. To call this API on a Supervisor with multiple vSphere Clusters, use com.vmware.vcenter.namespace_management.supervisors.Topology#get to get the vSphere Clusters associated with the given Supervisor. Any cluster from the list returned can be used as the input of this API.
    ///
    /// This operation was added in __vSphere API 7.0.2.00100__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Namespaces.SelfServiceManage`.
    ///
    /// `POST /api/vcenter/namespaces/namespace-self-service/{cluster}?action=deactivate`
    ///
    /// Operation ID: `Vcenter.Namespaces.NamespaceSelfService_deactivate`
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
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the service is not activated.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.SelfServiceManage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster with vSphere Namespaced enabled is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn deactivate(&self, cluster: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespaces/namespace-self-service/{cluster}?action=deactivate")
                .path(&cluster)
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Returns information about Namespace Self Service of a specific cluster. A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters. If a Supervisor running on the specified vSphere Cluster is running on additional vSphere Clusters, this operation will apply to Supervisor components running on the other vSphere Clusters in addition to the specified vSphere Cluster. To call this API on a Supervisor with multiple vSphere Clusters, use com.vmware.vcenter.namespace_management.supervisors.Topology#get to get the vSphere Clusters associated with the given Supervisor. Any cluster from the list returned can be used as the input of this API.
    ///
    /// This operation was added in __vSphere API 7.0.2.00100__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespaces/namespace-self-service/{cluster}`
    ///
    /// Operation ID: `Vcenter.Namespaces.NamespaceSelfService_get`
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
    /// Information about the namespace self service associated with the specified cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster with vSphere Namespaced enabled could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::vcenter::namespaces::namespace_self_service::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/namespace-self-service/{cluster}")
                .path(&cluster)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Returns basic information about Namespace Self Service on all clusters on which vSphere Namespaces are enabled on this vCenter.
    ///
    /// This operation was added in __vSphere API 7.0.2.00100__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/vcenter/namespaces/namespace-self-service`
    ///
    /// Operation ID: `Vcenter.Namespaces.NamespaceSelfService_list`
    ///
    /// ## Returns:
    ///
    /// List of summary of Namespace Self Service associated with all clusters with vSphere Namespaces enabled.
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
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::namespaces::namespace_self_service::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/namespace-self-service")
                .json(),
        )
    }
}

/// This resource is deprecated as of __vSphere API 9.1.0.0__.  Use VCF Automation for all namespace self-service use cases. 
///
/// The Vcenter.Namespaces.NamespaceTemplates resource provides operations to create and update namespace templates on a cluster. The namespace templates are used if the Vcenter.Namespaces.NamespaceSelfService is enabled on a Supervisor.
///
/// This resource was added in __vSphere API 7.0.2.00100__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct NamespaceTemplates<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> NamespaceTemplates<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Creates a namespace template on a cluster on which vSphere Namespaces are enabled in this vCenter Server. This release supports creating a single namespace template, and the call fails if there is a request to make another one. A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters. If a Supervisor running on the specified vSphere Cluster is running on additional vSphere Clusters, this operation will apply to Supervisor components running on the other vSphere Clusters in addition to the specified vSphere Cluster. To call this API on a Supervisor with multiple vSphere Clusters, use com.vmware.vcenter.namespace_management.supervisors.Topology#get to get the vSphere Clusters associated with the given Supervisor. Any cluster from the list returned can be used as the input of this API.
    ///
    /// This operation was added in __vSphere API 7.0.2.00100__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Namespaces.SelfServiceManage`.
    ///
    /// `POST /api/vcenter/namespaces/namespace-templates/clusters/{cluster}`
    ///
    /// Operation ID: `Vcenter.Namespaces.NamespaceTemplates_create`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster on which vSphere Namespaces are enabled.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Specification for setting up the namespace template.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contain any errors, or if {link CreateSpec#storageSpecs} is empty, or if {link CreateSpec#resourceSpec} is not set with {term memory_limit}, {term cpu_limit}, {term storage_request_limit}, or if {link CreateSpec#networks} is not set with networks if the {term cluster} hosting the namespaces uses VSPHERE_NETWORK as its network provider, or if {link CreateSpec#networks} is not empty if the {term cluster} hosting the namespaces uses NSXT_CONTAINER_PLUGIN or NSX_VPC as its network provider.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if a request arrives to create a second template or to grant access to a user or group from an external identity provider.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** if the namespace template with given name already exists.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.SelfServiceManage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn create(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::namespaces::namespace_templates::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespaces/namespace-templates/clusters/{cluster}")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Creates a namespace template on a Supervisor. This release supports creating a single namespace template, and the call fails if there is a request to make another one.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `POST /api/vcenter/namespaces/namespace-templates/supervisors/{supervisor}`
    ///
    /// Operation ID: `Vcenter.Namespaces.NamespaceTemplates_createV2`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Specification for setting up the namespace template.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contain any errors, or if {link CreateSpec#storageSpecs} is empty, or if {link CreateSpec#resourceSpec} is not set with {term memory_limit}, {term cpu_limit}, {term storage_request_limit}, or if {link CreateSpec#networks} is not set with networks if the Supervisor hosting the namespaces uses VSPHERE_NETWORK as its network provider, or if {link CreateSpec#networks} is not empty if the Supervisor hosting the namespaces uses NSXT_CONTAINER_PLUGIN or NSX_VPC as its network provider.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if a request arrives to create a second template or to grant access to a user or group from an external identity provider.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** if the namespace template with given name already exists.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.SelfServiceManage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn create_v2(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespaces::namespace_templates::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespaces/namespace-templates/supervisors/{supervisor}")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Get the information about a namespace template on given cluster. A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters. If a Supervisor running on the specified vSphere Cluster is running on additional vSphere Clusters, this operation will apply to Supervisor components running on the other vSphere Clusters in addition to the specified vSphere Cluster. To call this API on a Supervisor with multiple vSphere Clusters, use com.vmware.vcenter.namespace_management.supervisors.Topology#get to get the vSphere Clusters associated with the given Supervisor. Any cluster from the list returned can be used as the input of this API.
    ///
    /// This operation was added in __vSphere API 7.0.2.00100__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.NamespaceTemplate` referenced by the parameter template requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespaces/namespace-templates/clusters/{cluster}/{template}`
    ///
    /// Operation ID: `Vcenter.Namespaces.NamespaceTemplates_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster on which vSphere Namespaces are enabled.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### template
    /// Name of the namespace template.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.NamespaceTemplate`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the namespace template.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster doesn't exist or if template doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn get(
        &self,
        cluster: &str,
        template: &str,
    ) -> C::Output<crate::api::vcenter::namespaces::namespace_templates::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/namespace-templates/clusters/{cluster}/{template}")
                .path(&cluster)
                .path(&template)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Get the information about a namespace template on a Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.NamespaceTemplate` referenced by the parameter template requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespaces/namespace-templates/supervisors/{supervisor}/{template}`
    ///
    /// Operation ID: `Vcenter.Namespaces.NamespaceTemplates_getV2`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### template
    /// Name of the namespace template.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.NamespaceTemplate`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the namespace template.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor doesn't exist or if template doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn get_v2(
        &self,
        supervisor: &str,
        template: &str,
    ) -> C::Output<crate::api::vcenter::namespaces::namespace_templates::InfoV2> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/namespace-templates/supervisors/{supervisor}/{template}")
                .path(&supervisor)
                .path(&template)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Returns information about all the namespace templates associated with a cluster on which vSphere Namespaces are enabled in this vCenter Server. A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters. If a Supervisor running on the specified vSphere Cluster is running on additional vSphere Clusters, this operation will apply to Supervisor components running on the other vSphere Clusters in addition to the specified vSphere Cluster. To call this API on a Supervisor with multiple vSphere Clusters, use com.vmware.vcenter.namespace_management.supervisors.Topology#get to get the vSphere Clusters associated with the given Supervisor. Any cluster from the list returned can be used as the input of this API.
    ///
    /// This operation was added in __vSphere API 7.0.2.00100__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/vcenter/namespaces/namespace-templates/clusters/{cluster}`
    ///
    /// Operation ID: `Vcenter.Namespaces.NamespaceTemplates_list`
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
    /// List of summary of all namespace templates associated with cluster with vSphere Namespaces enabled.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn list(&self, cluster: &str) -> C::Output<Vec<crate::api::vcenter::namespaces::namespace_templates::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/namespace-templates/clusters/{cluster}")
                .path(&cluster)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Returns information about all the namespace templates associated with a Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/vcenter/namespaces/namespace-templates/supervisors/{supervisor}`
    ///
    /// Operation ID: `Vcenter.Namespaces.NamespaceTemplates_listV2`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of summary of all namespace templates associated with the Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn list_v2(&self, supervisor: &str) -> C::Output<Vec<crate::api::vcenter::namespaces::namespace_templates::SummaryV2>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/namespace-templates/supervisors/{supervisor}")
                .path(&supervisor)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Updates a namespace template associated with cluster on which vSphere Namespaces are enabled in this vCenter Server. The specified configuration is applied partially and missing or `null` fields in spec will leave those parts of configuration as-is. A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters. If a Supervisor running on the specified vSphere Cluster is running on additional vSphere Clusters, this operation will apply to Supervisor components running on the other vSphere Clusters in addition to the specified vSphere Cluster. To call this API on a Supervisor with multiple vSphere Clusters, use com.vmware.vcenter.namespace_management.supervisors.Topology#get to get the vSphere Clusters associated with the given Supervisor. Any cluster from the list returned can be used as the input of this API.
    ///
    /// This operation was added in __vSphere API 7.0.2.00100__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.NamespaceTemplate` referenced by the parameter template requires `Namespaces.SelfServiceManage`.
    ///
    /// `PATCH /api/vcenter/namespaces/namespace-templates/clusters/{cluster}/{template}`
    ///
    /// Operation ID: `Vcenter.Namespaces.NamespaceTemplates_update`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for cluster on which vSphere Namespaces are enabled.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### template
    /// Name of the namespace template.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.NamespaceTemplate`.
    ///
    /// ### body
    /// Specification for updating the namespace template.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contain any errors.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if trying to grant access to a user or group from an external identity provider.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.SelfServiceManage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster doesn't exist or if template doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn update(
        &self,
        cluster: &str,
        template: &str,
        body: &crate::api::vcenter::namespaces::namespace_templates::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespaces/namespace-templates/clusters/{cluster}/{template}")
                .path(&cluster)
                .path(&template)
                .body(&body)
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Updates a namespace template associated with a Supervisor. The specified configuration is applied partially and missing or `null` fields in spec will leave those parts of configuration as-is.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.NamespaceTemplate` referenced by the parameter template requires `Namespaces.SelfServiceManage`.
    ///
    /// `PATCH /api/vcenter/namespaces/namespace-templates/supervisors/{supervisor}/{template}`
    ///
    /// Operation ID: `Vcenter.Namespaces.NamespaceTemplates_updateV2`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### template
    /// Name of the namespace template.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.NamespaceTemplate`.
    ///
    /// ### body
    /// Specification for updating the namespace template.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contain any errors.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if trying to grant access to a user or group from an external identity provider.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.SelfServiceManage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor doesn't exist or if template doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn update_v2(
        &self,
        supervisor: &str,
        template: &str,
        body: &crate::api::vcenter::namespaces::namespace_templates::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespaces/namespace-templates/supervisors/{supervisor}/{template}")
                .path(&supervisor)
                .path(&template)
                .body(&body)
                .empty(),
        )
    }
}

