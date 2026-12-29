// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.Capabilities resource provides operation to retrieve all the Supervisor capabilities along with detailed information about their activation status.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Capabilities<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Capabilities<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the list of Supervisor capability.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/capabilities`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Capabilities_list`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// includes specification for filtering Supervisor capabilities.
    ///
    /// If set returns the Supervisor capabilities results only for the specified filter values. If missing or `null` returns all the Supervisor capabilities.
    ///
    ///
    /// ## Returns:
    ///
    /// list of Supervisor capabilities.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if filter contain any errors.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(
        &self,
        supervisor: &str,
        body: Option<&crate::api::vcenter::namespace_management::supervisors::capabilities::FilterSpec>,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::capabilities::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/capabilities")
                .path(&supervisor)
                .body(&body)
                .json(),
        )
    }
}

///   The Vcenter.NamespaceManagement.Supervisors.Certificates resource provides operation to manage the PEM-encoded X.509 certificates chain configured on the Supervisor control plane. 
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Certificates<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Certificates<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Lists PEM-encoded X.509 certificate chains used by Supervisor endpoints. 
    ///
    /// Currently, only one TLS endpoint of type *Vcenter.NamespaceManagement.Supervisors.Certificates.EndpointType.VIP* is supported on the Kubernetes API server, and the returned list will contain a single certificate chain. 
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/certificates`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Certificates_list`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// identifier for the Supervisor for which the certificates are being retrieved.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// A list of *Vcenter.NamespaceManagement.Supervisors.Certificates.ListResult* with   leaf certificates and certificate chains configured for Supervisor endpoints.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the System.Read privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(
        &self,
        supervisor: &str,
        options: &crate::api::vcenter::namespace_management::supervisors::certificates::ListOptions,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::certificates::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/certificates")
                .path(&supervisor)
                .query("filter", &options.filter)
                .json(),
        )
    }

    /// Update TLS endpoint certificate/privatekey for the given Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/certificates`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Certificates_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Information about the tls endpoint certificate to be updated.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated Supervisor is being disabled.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor does not allow the update the certificate for the endpoint.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor with the ID supervisor cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::certificates::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/certificates")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.Conditions resource provides operations to retrieve conditions related to a particular Supervisor.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Conditions<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Conditions<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get all conditions of a given Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/conditions`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Conditions_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// the identifier for a Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of *Vcenter.NamespaceManagement.Supervisors.Conditions.Condition* objects related to the given Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if authorization information cannot be retrieved.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor cannot be found, or if the user does not have read privilege on it.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, supervisor: &str) -> C::Output<Vec<crate::api::vcenter::namespace_management::supervisors::conditions::Condition>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/conditions")
                .path(&supervisor)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.ContainerImageRegistries resource provides operations to manage container image registries on a Supervisor. Supervisor service and PodVM container images will be pulled from those defined container registries.
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ContainerImageRegistries<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ContainerImageRegistries<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Defines a new container image registry for the given Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{supervisor}/container-image-registries`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ContainerImageRegistries_create`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor on which the container image registry is created.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Specification for setting up the container image registry.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the container image registry created on the Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if the name of the container image registry specified in spec already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if this Supervisor cluster does not support configuring container image registries.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if supervisor doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: for any other errors.
    pub fn create(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::container_image_registries::CreateSpec,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::container_image_registries::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{supervisor}/container-image-registries")
                .path(&supervisor)
                .body(&body)
                .json(),
        )
    }

    /// Delete the given container image registry from the given Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `DELETE /api/vcenter/namespace-management/supervisors/{supervisor}/container-image-registries/{containerImageRegistry}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ContainerImageRegistries_delete`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor on which the container image registry is created.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### container_image_registry
    /// Identifier for the container image registry.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.ContainerImageRegistry`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if supervisor or containerImageRegistry doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: for any other errors.
    pub fn delete(
        &self,
        supervisor: &str,
        container_image_registry: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespace-management/supervisors/{supervisor}/container-image-registries/{containerImageRegistry}")
                .path(&supervisor)
                .path(&container_image_registry)
                .empty(),
        )
    }

    /// Get information about the given container image registry for the given Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/container-image-registries/{containerImageRegistry}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ContainerImageRegistries_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor on which the container image registry is created.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### container_image_registry
    /// Identifier for the container image registry.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.ContainerImageRegistry`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the given container image registry for the given Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if supervisor or containerImageRegistry doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: for any other errors.
    pub fn get(
        &self,
        supervisor: &str,
        container_image_registry: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::container_image_registries::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/container-image-registries/{containerImageRegistry}")
                .path(&supervisor)
                .path(&container_image_registry)
                .json(),
        )
    }

    /// Lists all container image registries on the given Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/container-image-registries`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ContainerImageRegistries_list`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor on which the container image registry is created.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of all configured container image registries for the given Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if supervisor doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: for any other errors.
    pub fn list(&self, supervisor: &str) -> C::Output<Vec<crate::api::vcenter::namespace_management::supervisors::container_image_registries::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/container-image-registries")
                .path(&supervisor)
                .json(),
        )
    }

    /// Update the given container image registry configuration for the given Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/container-image-registries/{containerImageRegistry}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ContainerImageRegistries_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor on which the container image registry is created.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### container_image_registry
    /// Identifier for the container image registry.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.ContainerImageRegistry`.
    ///
    /// ### body
    /// Specification for updating the container image registry configuration.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if the name of the container image registry specified in spec already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if this Supervisor cluster does not support configuring container image registries.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if supervisor or containerImageRegistry doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: for any other errors.
    pub fn update(
        &self,
        supervisor: &str,
        container_image_registry: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::container_image_registries::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/container-image-registries/{containerImageRegistry}")
                .path(&supervisor)
                .path(&container_image_registry)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.ManagementServices resource provides operations to register and manage Management Services with a Supervisor. A Management Service represents service endpoint(s) registered with a Supervisor that are routable via management network. Once registered, access to a Management Service can be administered to the Supervisor's workloads by creating a Management Service Access Grant that references the Management Service. Workloads that are part of the Access Grant subject will obtain network access to the Management Service's service endpoint(s) via the Supervisor's management proxy.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ManagementServices<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ManagementServices<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Register a Management Service with the specified Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `ManagementServices.Configure`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{supervisor}/management-services`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ManagementServices_create`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier of the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Specification of the Management Service.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** if a Management Service with ID defined in spec is already installed on the Supervisor.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the Supervisor is being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor does not support Management Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the ManagementServices.Configure privilege on the specified Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor with the ID supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::management_services::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{supervisor}/management-services")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }

    /// Remove a registered Management Service from the specified Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `ManagementServices.Configure`.
    ///
    /// `DELETE /api/vcenter/namespace-management/supervisors/{supervisor}/management-services/{managementService}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ManagementServices_delete`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier of the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### management_service
    /// Identifier of the Management Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.ManagementService`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the Supervisor is being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor does not support Management Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the ManagementServices.Configure privilege on the specified Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor or Management Service could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(
        &self,
        supervisor: &str,
        management_service: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespace-management/supervisors/{supervisor}/management-services/{managementService}")
                .path(&supervisor)
                .path(&management_service)
                .empty(),
        )
    }

    /// Retrieve a Management Service registered with the specified Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/management-services/{managementService}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ManagementServices_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier of the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### management_service
    /// Identifier of the Management Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.ManagementService`.
    ///
    ///
    /// ## Returns:
    ///
    /// info of the Management Service.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the Supervisor is being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor does not support Management Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the System.Read privilege on the specified Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor or Management Service could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        supervisor: &str,
        management_service: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::management_services::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/management-services/{managementService}")
                .path(&supervisor)
                .path(&management_service)
                .json(),
        )
    }

    /// Retrieve a list of Management Services registered with the specified Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/management-services`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ManagementServices_list`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier of the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of summaries of Management Services of this Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the Supervisor is being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor does not support Management Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the System.Read privilege on the specified Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(
        &self,
        supervisor: &str,
        options: &crate::api::vcenter::namespace_management::supervisors::management_services::ListOptions,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::management_services::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/management-services")
                .path(&supervisor)
                .query("management_services", &options.management_services)
                .json(),
        )
    }

    /// Update a Management Service registered with the specified Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `ManagementServices.Configure`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/management-services/{managementService}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.ManagementServices_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier of the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### management_service
    /// Identifier of the Management Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.ManagementService`.
    ///
    /// ### body
    /// Update specification to the Management Service.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the Supervisor is being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor does not support Management Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the ManagementServices.Configure privilege on the specified Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor or Management Service could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        management_service: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::management_services::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/management-services/{managementService}")
                .path(&supervisor)
                .path(&management_service)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.Networks resource provides lifecycle operations on networks associated with Supervisors.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Networks<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Networks<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Create a Supervisor network object associated with the given Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{supervisor}/networks`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Networks_create`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Information about the network object to be created.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a network with the same name already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated Supervisor is being disabled.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege on the given Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if supervisor cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::networks::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{supervisor}/networks")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }

    /// Delete the Supervisor network object in the given Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `DELETE /api/vcenter/namespace-management/supervisors/{supervisor}/networks/{network}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Networks_delete`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### network
    /// Identifier for the Supervisor network.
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
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege on the given Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor or network could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(
        &self,
        supervisor: &str,
        network: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespace-management/supervisors/{supervisor}/networks/{network}")
                .path(&supervisor)
                .path(&network)
                .empty(),
        )
    }

    /// Return information about a specific Supervisor network.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/networks/{network}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Networks_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### network
    /// Identifier for the Supervisor network.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.Network`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the given Supervisor network.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor or network could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        supervisor: &str,
        network: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::networks::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/networks/{network}")
                .path(&supervisor)
                .path(&network)
                .json(),
        )
    }

    /// Return information about all Supervisor networks.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/networks`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Networks_list`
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
    /// Information about all Supervisor networks in the Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::networks::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/networks")
                .path(&supervisor)
                .json(),
        )
    }

    /// Update the configuration of the Supervisor network object associated with the given Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/networks/{network}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Networks_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### network
    /// Identifier for the Supervisor network.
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
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated Supervisor is being disabled.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** if the network is in use and the spec contains field values that are un-updatable in such a case.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege on the given Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor or the network cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        network: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::networks::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/networks/{network}")
                .path(&supervisor)
                .path(&network)
                .body(&body)
                .empty(),
        )
    }
}

///
///
/// The Vcenter.NamespaceManagement.Supervisors.Summary resource provides operations to retrieve the current states of Supervisors. 
///
/// Only the basic information of the given Supervisor is being queried.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Summary<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Summary<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Queries the current state of the specified Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/summary`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Summary_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// the identifier for a supervisor
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// *Vcenter.NamespaceManagement.Supervisors.Summary.Info* of the Supervisor matching the provided identifier.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have `Namespaces.Manage` privilege and the `System.Read` privilege on all vSphere Clusters hosting the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor matching the ID does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// if the system reports an error while responding to the request.
    pub fn get(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::summary::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/summary")
                .path(&supervisor)
                .json(),
        )
    }

    /// Queries the current state of all Supervisors. Optionally, apply the filter to Supervisors that match the criteria in the *Vcenter.NamespaceManagement.Supervisors.Summary.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/summaries`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Summary_list`
    ///
    /// ## Returns:
    ///
    /// ListResult of *Vcenter.NamespaceManagement.Supervisors.Summary.Info* of all Supervisors matching the criteria in the *Vcenter.NamespaceManagement.Supervisors.Summary.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have `Namespaces.Manage` privilege and the `System.Read` privilege on all vSphere Clusters hosting the Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, options: &crate::api::vcenter::namespace_management::supervisors::summary::ListOptions) -> C::Output<crate::api::vcenter::namespace_management::supervisors::summary::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/summaries")
                .query("filter", &options.filter)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.SupervisorServiceSettings resource provides information and updates to Supervisor Service settings for a Supervisor.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SupervisorServiceSettings<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SupervisorServiceSettings<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Display settings for Supervisor Services configured on this Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/supervisor-service-settings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.SupervisorServiceSettings_get`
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
    /// The Supervisor Service settings for the given Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::supervisor_service_settings::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/supervisor-service-settings")
                .path(&supervisor)
                .json(),
        )
    }

    /// Update Supervisor Service settings for this Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/supervisor-service-settings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.SupervisorServiceSettings_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Information about the Supervisor Service settings to be updated.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated Supervisor cannot process the request in the current state, for example if being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor does not support updating the Supervisor Service settings.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::supervisor_service_settings::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/supervisor-service-settings")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.SupervisorServices resource provides operations to install and manage running instances of Supervisor Services on a vSphere Supervisor.
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SupervisorServices<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SupervisorServices<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Install a Supervisor Service on the specified vSphere Supervisor. This operation will apply the Supervisor Service version's Service definition on the Supervisor. This operation is possible only when the Supervisor Service and Supervisor Service version are in the Versions.State#ACTIVATED state.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `SupervisorServices.Install`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.SupervisorServices_create`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Specification for the Supervisor Service.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** if a Supervisor Service ID defined in spec is already installed on the Supervisor
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the Supervisor doesn't support Supervisor Services, or if the Supervisor Service cannot be created in the current state, e.g. the Supervisor Service version is in the Versions.State#DEACTIVATED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the SupervisorServices.Install privilege on the specified Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::supervisor_services::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }

    /// Uninstall a Supervisor Service from the specified vSphere Supervisor. This operation will remove the Supervisor Service with the specified identifier by removing the corresponding namespace and deleting the operator(s) associated with the Supervisor Service. Note that this operation doesn't deal with the application instances that are created by the associated operator(s), so existing application instances could be orphaned if they have not been cleaned up or migrated.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `SupervisorServices.Install`.
    ///
    /// `DELETE /api/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.SupervisorServices_delete`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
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
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the SupervisorServices.Install privilege on the specified Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor could not be located or the Supervisor Service is not installed on the Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(
        &self,
        supervisor: &str,
        supervisor_service: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}")
                .path(&supervisor)
                .path(&supervisor_service)
                .empty(),
        )
    }

    /// Return information about the specific Supervisor Service on the specified vSphere Supervisor.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `SupervisorServices.Install`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.SupervisorServices_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### supervisor_service
    /// Identifier for the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    ///
    /// ## Returns:
    ///
    /// The information for the specified Supervisor Service on the specified Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the Supervisor doesn't support Supervisor Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the SupervisorServices.Install privilege on the specified Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor could not be located or the Supervisor Service is not installed on the Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        supervisor: &str,
        supervisor_service: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::supervisor_services::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}")
                .path(&supervisor)
                .path(&supervisor_service)
                .json(),
        )
    }

    /// Get the result of the last valid *POST /vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}?action=precheck* operation for a specific Supervisor Service version on a Supervisor. 
    ///
    ///  If the Supervisor Service on the Supervisor has been installed, upgraded or deleted since the last *POST /vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}?action=precheck* operation, the stale result will be purged and the user should re-initiate a *POST /vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}?action=precheck* operation.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `SupervisorServices.Install`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}/versions/{targetVersion}/precheck`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.SupervisorServices_getPrecheckResult`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### supervisor_service
    /// Identifier for the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    /// ### target_version
    /// Identifier for the target version to run the pre-check with.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor_services.Version`.
    ///
    ///
    /// ## Returns:
    ///
    /// The result of the last valid *POST /vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}?action=precheck* operation for the Supervisor Service version on the Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the Supervisor doesn't support Supervisor Service or Supervisor Service precheck.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the SupervisorServices.Install privilege on the specified Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor or Supervisor Service with the ID supervisorService or version with the ID targetVersion could not be located or there is no valid pre-check result available.
    ///
    /// ***500 Vapi.Std.Errors.Error***: for any other error.
    pub fn get_precheck_result(
        &self,
        supervisor: &str,
        supervisor_service: &str,
        target_version: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::supervisor_services::PrecheckResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}/versions/{targetVersion}/precheck")
                .path(&supervisor)
                .path(&supervisor_service)
                .path(&target_version)
                .json(),
        )
    }

    /// Return the summaries about all Supervisor Services installed on the specified vSphere Supervisor.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.SupervisorServices_list`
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
    /// The list of summaries for all Supervisor Services installed on the Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the Supervisor doesn't support Supervisor Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the System.Read privilege on the specified Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::supervisor_services::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services")
                .path(&supervisor)
                .json(),
        )
    }

    /// Initiates a pre-check for installing or upgrading to a Supervisor Service version on the given Supervisor. For example, if a Supervisor is running version 1.0 of a Service, use this API with a target version of 2.0 to know if the Service version 2.0 is also compatible with this Supervisor. The pre-check result can be fetched asynchronously by *GET /vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}/versions/{targetVersion}/precheck* operation.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `SupervisorServices.Install`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}?action=precheck`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.SupervisorServices_precheck`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor on which to initiate the pre-check.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### supervisor_service
    /// Identifier of the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    /// ### body
    /// Specification for the Supervisor Service pre-check.
    ///
    ///
    /// ## Returns:
    ///
    /// The task identifier for the precheck operation.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.cis.task`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the Supervisor is configuring or being removed.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor doesn't support Supervisor Service or Supervisor Service precheck.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the SupervisorServices.Install privilege on the specified Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor or Supervisor Service with the ID supervisorService or the version defined in spec could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: for any other error.
    pub fn precheck(
        &self,
        supervisor: &str,
        supervisor_service: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::supervisor_services::PrecheckSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}?action=precheck")
                .path(&supervisor)
                .path(&supervisor_service)
                .body(&body)
                .empty(),
        )
    }

    /// Set a new configuration to the specified Supervisor Service on the specified vSphere Supervisor. This operation will apply the new Supervisor Service version's Service definition to the existing Supervisor Service on the Supervisor. This operation requires that the specified Supervisor Service is already installed in the specified Supervisor. Note that this operation doesn't interfere with the application instances that are created by the associated operator(s). So users should make sure the new version is still compatible with the existing application instances prior to upgrading.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `SupervisorServices.Install`.
    ///
    /// `PUT /api/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.SupervisorServices_set`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### supervisor_service
    /// Identifier for the Supervisor Service.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.SupervisorService`.
    ///
    /// ### body
    /// Specification for the Supervisor Service.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the Supervisor doesn't support Supervisor Services or the specified version is not in the Versions.State#ACTIVATED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the SupervisorServices.Install privilege on the specified Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor could not be located or the Supervisor Service is not installed on the Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn set(
        &self,
        supervisor: &str,
        supervisor_service: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::supervisor_services::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/namespace-management/supervisors/{supervisor}/supervisor-services/{supervisorService}")
                .path(&supervisor)
                .path(&supervisor_service)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.SupportBundles resource provides operations to retrieve the Supervisor's support bundle download location.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SupportBundles<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SupportBundles<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the location *Vcenter.NamespaceManagement.Supervisors.SupportBundles.CreateResult* information for downloading the support bundle for the specified Supervisor. 
    ///
    ///  Retrieving a support bundle involves two steps: 
    ///    - Step 1: Invoke operation to provision a token and a URI.
    ///    - Step 2: Make an HTTP POST request using URI and one time used token returned in step 1 to generate the support bundle and return it.
    ///   There can only be one valid token per Supervisor at any given time. If this operation is invoked again for the same Supervisor identifier while a token still valid, the API will return the same *Vcenter.NamespaceManagement.Supervisors.SupportBundles.CreateResult* response. 
    ///
    ///  The HTTP POST request will: 
    ///    -  return 401 (Not Authorized) if the download URL is recognized, but the token is invalid. 
    ///    -  otherwise return 201 (OK), mark the token as used (invalidating it for any future use), open a application/tar download stream for the client, and start the bundle process. As part of its work, the API will orchestrate support bundling on the worker nodes of the Supervisor cluster. If a failure occurs during the collection of support bundle from a worker node, the API will not abort the request, but will log a warning and move on to processing other worker nodes' bundles. The API will only abort its operation if the content of the stream has been corrupted. When the API has to abort its operation (and the response stream), it will not provide any indication of failures to the client. The client will need to verify validity of the resultant file based on the format specified in the response's Content-Disposition header. 
    ///
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Global.Diagnostics`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{supervisor}/support-bundles`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.SupportBundles_create`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier of the Supervisor
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// the download location of the support bundle for the Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Global.Diagnostics privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified Supervisor is not registered on this vCenter Server.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::support_bundles::CreateResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{supervisor}/support-bundles")
                .path(&supervisor)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.Topology resource provides operations to query the topological layout of the infrastructure a Supervisor is running on.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Topology<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Topology<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Queries the current association between vSphere Zones and vSphere Clusters from the given Supervisor ID. A Supervisor can be running on one or multiple vSphere Zones, and each vSphere Zone is associated with one or more vSphere Clusters. Use the vSphere Cluster IDs obtained from *GET /vcenter/namespace-management/supervisors/{supervisor}/topology* to call the APIs that requires a vSphere Cluster ID instead of a Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/topology`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Topology_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for a Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of *Vcenter.NamespaceManagement.Supervisors.Topology.Info* of vSphere Zone and vSphere Cluster associations.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have `Namespaces.Manage` privilege and the `System.Read` privilege on all vSphere Clusters hosting the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if given Supervisor does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// if the system reports an error while responding to the request.
    pub fn get(&self, supervisor: &str) -> C::Output<Vec<crate::api::vcenter::namespace_management::supervisors::topology::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/topology")
                .path(&supervisor)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.VspherePodSettings resource provides information and updates to vSphere Pod settings for a Supervisor.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct VspherePodSettings<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> VspherePodSettings<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Display settings for vSphere Pods configured on this Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/vsphere-pod-settings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.VspherePodSettings_get`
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
    /// The vSphere Pod settings for the given Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::vsphere_pod_settings::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/vsphere-pod-settings")
                .path(&supervisor)
                .json(),
        )
    }

    /// Update vSphere Pod settings for this Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/vsphere-pod-settings`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.VspherePodSettings_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Information about the vSphere Pod settings to be updated.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated Supervisor cannot process the request in the current state, for example if being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor does not support updating the vSphere Pod settings.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor with the ID supervisor cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::vsphere_pod_settings::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/vsphere-pod-settings")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }
}

