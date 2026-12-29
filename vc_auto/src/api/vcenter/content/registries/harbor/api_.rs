// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 8.0.1.00200__. Since the parent resource *com.vmware.vcenter.content.registries.harbor* is deprecated. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.Content.Registries.Harbor.Projects resource provides operations for managing the lifecycle of Harbor project that stores and distributes container repositories and images.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Projects<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Projects<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.1.00200__.
    ///
    /// Creates a project in a Harbor registry using the supplied specification. In vSphere 7.0, a Harbor registry is deployed in a vSphere cluster with vSphere namespaces enabled. When a namespace is created, a project with same name as the namespace is created in the Harbor registry, so this operation should not be called.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.content.Registry` referenced by the parameter registry requires `ContentLibrary.ManageRegistryProject`.
    ///
    /// `POST /api/vcenter/content/registries/harbor/{registry}/projects`
    ///
    /// Operation ID: `Vcenter.Content.Registries.Harbor.Projects_create`
    ///
    /// ## Parameters:
    ///
    /// ### registry
    /// Identifier of the Registry.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.content.Registry`.
    ///
    /// ### body
    /// Information used to create the Harbor project.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the newly created Harbor project.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.content.Registry.Harbor.Project`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contains any error.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if Harbor registry is being deleted.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** if a project with the same name already exists in the registry. In vSphere 7.0, the existing project could have been created automatically when a namespace with the same name is created.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have ContentLibrary.ManageRegistryProject privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a registry specified by registry could not be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn create(
        &self,
        registry: &str,
        body: &crate::api::vcenter::content::registries::harbor::projects::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/content/registries/harbor/{registry}/projects")
                .path(&registry)
                .body(&body)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.1.00200__.
    ///
    /// Deletes the specified project from Harbor registry. Repositories and images in the project will be removed upon project deletion. Storage space of deleted images in the project will be reclaimed through next scheduled Harbor registry garbage collection. In vSphere 7.0, a Harbor registry is deployed in a vSphere cluster with vSphere namespaces enabled. When a namespace is deleted, a project with same name as the namespace is deleted from the Harbor registry, so this operation should not be called.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.content.Registry` referenced by the parameter registry requires `ContentLibrary.ManageRegistryProject`. 
    ///   -  The resource `com.vmware.vcenter.content.Registry.Harbor.Project` referenced by the parameter project requires `ContentLibrary.ManageRegistryProject`.
    ///
    /// `DELETE /api/vcenter/content/registries/harbor/{registry}/projects/{project}`
    ///
    /// Operation ID: `Vcenter.Content.Registries.Harbor.Projects_delete`
    ///
    /// ## Parameters:
    ///
    /// ### registry
    /// Identifier of the registry.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.content.Registry`.
    ///
    /// ### project
    /// Identifier of the Harbor project.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.content.Registry.Harbor.Project`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if Harbor registry is being deleted.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have ContentLibrary.ManageRegistryProject privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if registry or project cannot be found. In vSphere 7.0, the existing project could have been deleted automatically when a namespace with the same name is deleted.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn delete(
        &self,
        registry: &str,
        project: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/content/registries/harbor/{registry}/projects/{project}")
                .path(&registry)
                .path(&project)
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.1.00200__.
    ///
    /// Returns detailed information about the specified Harbor project.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.content.Registry` referenced by the parameter registry requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.content.Registry.Harbor.Project` referenced by the parameter project requires `System.Read`.
    ///
    /// `GET /api/vcenter/content/registries/harbor/{registry}/projects/{project}`
    ///
    /// Operation ID: `Vcenter.Content.Registries.Harbor.Projects_get`
    ///
    /// ## Parameters:
    ///
    /// ### registry
    /// Identifier of the registry.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.content.Registry`.
    ///
    /// ### project
    /// Identifier of the Harbor project.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.content.Registry.Harbor.Project`.
    ///
    ///
    /// ## Returns:
    ///
    /// Detailed information about the specified Harbor project.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if registry or project cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn get(
        &self,
        registry: &str,
        project: &str,
    ) -> C::Output<crate::api::vcenter::content::registries::harbor::projects::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/content/registries/harbor/{registry}/projects/{project}")
                .path(&registry)
                .path(&project)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.1.00200__.
    ///
    /// Returns basic information of all projects in a Harbor registry.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.content.Registry` referenced by the parameter registry requires `System.Read`.
    ///
    /// `GET /api/vcenter/content/registries/harbor/{registry}/projects`
    ///
    /// Operation ID: `Vcenter.Content.Registries.Harbor.Projects_list`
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
    /// The list of summary information of all Harbor projects.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if registry cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn list(&self, registry: &str) -> C::Output<Vec<crate::api::vcenter::content::registries::harbor::projects::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/content/registries/harbor/{registry}/projects")
                .path(&registry)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.1.00200__.
    ///
    /// Remove all repositories, images and members in the project. Storage space of deleted images in the project will be reclaimed through next scheduled Harbor registry garbage collection.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.content.Registry` referenced by the parameter registry requires `ContentLibrary.ManageRegistryProject`. 
    ///   -  The resource `com.vmware.vcenter.content.Registry.Harbor.Project` referenced by the parameter project requires `ContentLibrary.ManageRegistryProject`.
    ///
    /// `POST /api/vcenter/content/registries/harbor/{registry}/projects/{project}?action=purge`
    ///
    /// Operation ID: `Vcenter.Content.Registries.Harbor.Projects_purge`
    ///
    /// ## Parameters:
    ///
    /// ### registry
    /// Identifier of the registry.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.content.Registry`.
    ///
    /// ### project
    /// Identifier of the Harbor project.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.content.Registry.Harbor.Project`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if Harbor registry is being deleted or the project is not in *Vcenter.Content.Registries.Harbor.Projects.ConfigStatus.READY* status.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have ContentLibrary.ManageRegistryProject privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if registry or project cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn purge(
        &self,
        registry: &str,
        project: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/content/registries/harbor/{registry}/projects/{project}?action=purge")
                .path(&registry)
                .path(&project)
                .empty(),
        )
    }
}

