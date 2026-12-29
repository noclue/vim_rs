// Auto-generated API structs

/// The Vapi.Metadata.Authentication.Component resource provides operations to retrieve authentication information of a component element. 
///
///  A component element is said to contain authentication information if any one of package elements contained in it has authentication information.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Component<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Component<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the fingerprint computed from the authentication metadata of the component element corresponding to componentId. 
    ///
    ///  The fingerprint provides clients an efficient way to check if the metadata for a particular component has been modified on the server. The client can do this by comparing the result of this operation with the fingerprint returned in the result of *GET /vapi/metadata/authentication/component/{componentId}*.
    ///
    /// `GET /api/vapi/metadata/authentication/component/{componentId}/fingerprint`
    ///
    /// Operation ID: `Vapi.Metadata.Authentication.Component_fingerprint`
    ///
    /// ## Parameters:
    ///
    /// ### component_id
    /// Identifier of the component element.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vapi.component`.
    ///
    ///
    /// ## Returns:
    ///
    /// The fingerprint computed from the authentication metadata of the component.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the component element associated with componentId does not have any authentication information.
    pub fn fingerprint(&self, component_id: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/authentication/component/{componentId}/fingerprint")
                .path(&component_id)
                .json(),
        )
    }

    /// Retrieves authentication information about the component element corresponding to componentId. 
    ///
    ///  The *Vapi.Metadata.Authentication.ComponentData* contains the authentication information about the component element and it's fingerprint. It contains information about all the package elements that belong to this component element.
    ///
    /// `GET /api/vapi/metadata/authentication/component/{componentId}`
    ///
    /// Operation ID: `Vapi.Metadata.Authentication.Component_get`
    ///
    /// ## Parameters:
    ///
    /// ### component_id
    /// Identifier of the component element.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vapi.component`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Vapi.Metadata.Authentication.ComponentData* instance that corresponds to componentId
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the component element associated with componentId does not have any authentication information.
    pub fn get(&self, component_id: &str) -> C::Output<crate::api::vapi::metadata::authentication::ComponentData> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/authentication/component/{componentId}")
                .path(&component_id)
                .json(),
        )
    }

    /// Returns the identifiers for the component elements that have authentication information.
    ///
    /// `GET /api/vapi/metadata/authentication/component`
    ///
    /// Operation ID: `Vapi.Metadata.Authentication.Component_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers for the component elements that have authentication information.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.component`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/authentication/component")
                .json(),
        )
    }
}

/// The Vapi.Metadata.Authentication.Package resource provides operations to retrieve authentication information of a package element. 
///
///  A package element is said to contain authentication information if there is a default authentication assigned to all service elements contained in the package element or if one of the service element contained in this package element has authentication information.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Package<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Package<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves authentication information about the package element corresponding to packageId.
    ///
    /// `GET /api/vapi/metadata/authentication/package/{packageId}`
    ///
    /// Operation ID: `Vapi.Metadata.Authentication.Package_get`
    ///
    /// ## Parameters:
    ///
    /// ### package_id
    /// Identifier of the package element.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vapi.package`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Vapi.Metadata.Authentication.PackageInfo* instance that corresponds to packageId
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the package element associated with packageId does not have any authentication information.
    pub fn get(&self, package_id: &str) -> C::Output<crate::api::vapi::metadata::authentication::PackageInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/authentication/package/{packageId}")
                .path(&package_id)
                .json(),
        )
    }

    /// Returns the identifiers for the package elements that have authentication information.
    ///
    /// `GET /api/vapi/metadata/authentication/package`
    ///
    /// Operation ID: `Vapi.Metadata.Authentication.Package_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers for the package elements that have authentication information.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.package`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/authentication/package")
                .json(),
        )
    }
}

/// The Vapi.Metadata.Authentication.Service resource provides operations to retrieve authentication information of a service element. 
///
///  A service element is said to contain authentication information if there is a default authentication assigned to all operation elements contained in a service element or if one of the operation elements contained in this service element has authentication information.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Service<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Service<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves authentication information about the service element corresponding to serviceId.
    ///
    /// `GET /api/vapi/metadata/authentication/service/{serviceId}`
    ///
    /// Operation ID: `Vapi.Metadata.Authentication.Service_get`
    ///
    /// ## Parameters:
    ///
    /// ### service_id
    /// Identifier of the service element.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vapi.service`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Vapi.Metadata.Authentication.ServiceInfo* instance that corresponds to serviceId
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service element associated with serviceId does not have any authentication information.
    pub fn get(&self, service_id: &str) -> C::Output<crate::api::vapi::metadata::authentication::ServiceInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/authentication/service/{serviceId}")
                .path(&service_id)
                .json(),
        )
    }

    /// Returns the identifiers for the service elements that have authentication information.
    ///
    /// `GET /api/vapi/metadata/authentication/service`
    ///
    /// Operation ID: `Vapi.Metadata.Authentication.Service_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers for the service elements that have authentication information.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.service`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/authentication/service")
                .json(),
        )
    }
}

