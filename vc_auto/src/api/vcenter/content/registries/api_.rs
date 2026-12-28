// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 8.0.1.00200__. Use *Vcenter.NamespaceManagement.SupervisorServices* and *Vcenter.NamespaceManagement.SupervisorServices.ClusterSupervisorServices* instead to register and install a [Harbor](https://goharbor.io) service. See [the Harbor supervisor service document](https://www.vmware.com/go/supervisor-service) for more details. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.Content.Registries.Harbor resource provides operations to manage the lifecycle of an integrated Harbor container registry in vCenter.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Harbor<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Harbor<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.1.00200__.
    ///
    /// Creates a Harbor registry in the cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `ContentLibrary.ManageRegistry`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Vcenter.Content.Registries.Harbor.CreateSpec.cluster* requires `ContentLibrary.ManageClusterRegistryResource`. 
    ///   -  The resource `SpsStorageProfile` referenced by the property *Vcenter.Content.Registries.Harbor.StorageSpec.policy* requires `System.Read`.
    ///
    /// `POST /api/vcenter/content/registries/harbor`
    ///
    /// Operation ID: `Vcenter.Content.Registries.Harbor_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for creating the Harbor registry.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the deployed registry.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.content.Registry`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a Harbor already exists in the associated cluster.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if *Vcenter.Content.Registries.Harbor.CreateSpec.cluster* does not have vSphere namespace enabled.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have ContentLibrary.ManageRegistry and/or CertificateAuthority.Manage privilege, or user does not have ContentLibrary.ManageClusterRegistryResource privilege on *Vcenter.Content.Registries.Harbor.CreateSpec.cluster*.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if resources/objects could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn create(
        &self,
        body: &crate::api::vcenter::content::registries::harbor::CreateSpec,
        options: &crate::api::vcenter::content::registries::harbor::CreateOptions,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/content/registries/harbor")
                .body(&body)
                .header("Client-Token", &options.client_token)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.1.00200__.
    ///
    /// Delete the Harbor registry in the cluster. All Harbor projects, repositories and images will be deleted upon Harbor registry deletion.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.content.Registry` referenced by the parameter registry requires `ContentLibrary.ManageRegistry`.
    ///
    /// `DELETE /api/vcenter/content/registries/harbor/{registry}`
    ///
    /// Operation ID: `Vcenter.Content.Registries.Harbor_delete`
    ///
    /// ## Parameters:
    ///
    /// ### registry
    /// Identifier of the registry.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.content.Registry`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have ContentLibrary.ManageRegistry privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a registry specified by registry could not be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn delete(&self, registry: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/content/registries/harbor/{registry}")
                .path(&registry)
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.1.00200__.
    ///
    /// Get detailed information of the Harbor registry.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.content.Registry` referenced by the parameter registry requires `System.Read`.
    ///
    /// `GET /api/vcenter/content/registries/harbor/{registry}`
    ///
    /// Operation ID: `Vcenter.Content.Registries.Harbor_get`
    ///
    /// ## Parameters:
    ///
    /// ### registry
    /// Identifier of the registry.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.content.Registry`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the registry.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a Harbor registry specified by registry could not be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn get(&self, registry: &str) -> C::Output<crate::api::vcenter::content::registries::harbor::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/content/registries/harbor/{registry}")
                .path(&registry)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.1.00200__.
    ///
    /// Returns basic information of all Harbor registries.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/content/registries/harbor`
    ///
    /// Operation ID: `Vcenter.Content.Registries.Harbor_list`
    ///
    /// ## Returns:
    ///
    /// The list of basic information of all Harbor registries.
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
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::content::registries::harbor::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/content/registries/harbor")
                .json(),
        )
    }
}

/// The Vcenter.Content.Registries.Health resource provides operations to retrieve health status for a container registry.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Health<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Health<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the health information of a container registry in the vCenter.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.content.Registry` referenced by the parameter registry requires `System.Read`.
    ///
    /// `GET /api/vcenter/content/registries/{registry}/health`
    ///
    /// Operation ID: `Vcenter.Content.Registries.Health_get`
    ///
    /// ## Parameters:
    ///
    /// ### registry
    /// Identifier of the registry.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.content.Registry`.
    ///
    ///
    /// ## Returns:
    ///
    /// Health information of the registry.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not a member of the Administrators
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the registry does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, registry: &str) -> C::Output<crate::api::vcenter::content::registries::health::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/content/registries/{registry}/health")
                .path(&registry)
                .json(),
        )
    }
}

