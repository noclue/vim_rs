// Auto-generated API structs

/// The Vapi.Metadata.Privilege.Component resource provides operations to retrieve privilege information of a component element. 
///
///  A component element is said to contain privilege information if any one of package elements in it contains privilege information.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Component<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Component<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the fingerprint computed from the privilege metadata of the component element corresponding to componentId. 
    ///
    ///  The fingerprint provides clients an efficient way to check if the metadata for a particular component has been modified on the server. The client can do this by comparing the result of this operation with the fingerprint returned in the result of *GET /vapi/metadata/privilege/component/{componentId}*.
    ///
    /// `GET /api/vapi/metadata/privilege/component/{componentId}/fingerprint`
    ///
    /// Operation ID: `Vapi.Metadata.Privilege.Component_fingerprint`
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
    /// The fingerprint computed from the privilege metadata of the component.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the component element associated with componentId does not have any privilege information.
    pub fn fingerprint(&self, component_id: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/privilege/component/{componentId}/fingerprint")
                .path(&component_id)
                .json(),
        )
    }

    /// Retrieves privilege information about the component element corresponding to componentId. 
    ///
    ///  The *Vapi.Metadata.Privilege.ComponentData* contains the privilege information about the component element and its fingerprint. It contains information about all the package elements that belong to this component element.
    ///
    /// `GET /api/vapi/metadata/privilege/component/{componentId}`
    ///
    /// Operation ID: `Vapi.Metadata.Privilege.Component_get`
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
    /// The *Vapi.Metadata.Privilege.ComponentData* instance that corresponds to componentId
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the component element associated with componentId does not have any privilege information.
    pub fn get(&self, component_id: &str) -> C::Output<crate::api::vapi::metadata::privilege::ComponentData> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/privilege/component/{componentId}")
                .path(&component_id)
                .json(),
        )
    }

    /// Returns the identifiers for the component elements that have privilege information.
    ///
    /// `GET /api/vapi/metadata/privilege/component`
    ///
    /// Operation ID: `Vapi.Metadata.Privilege.Component_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers for the component elements that have privilege information.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.component`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/privilege/component")
                .json(),
        )
    }
}

/// The Vapi.Metadata.Privilege.Package resource provides operations to retrieve privilege information of a package element. 
///
///  A package element is said to contain privilege information if there is a default privilege assigned to all service elements contained in the package element or if one of the operation elements contained in one of the service elements in this package element has privilege information.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Package<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Package<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves privilege information about the package element corresponding to packageId.
    ///
    /// `GET /api/vapi/metadata/privilege/package/{packageId}`
    ///
    /// Operation ID: `Vapi.Metadata.Privilege.Package_get`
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
    /// The *Vapi.Metadata.Privilege.PackageInfo* instance that corresponds to packageId
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the package element associated with packageId does not have any privilege information.
    pub fn get(&self, package_id: &str) -> C::Output<crate::api::vapi::metadata::privilege::PackageInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/privilege/package/{packageId}")
                .path(&package_id)
                .json(),
        )
    }

    /// Returns the identifiers for the package elements that have privilege information.
    ///
    /// `GET /api/vapi/metadata/privilege/package`
    ///
    /// Operation ID: `Vapi.Metadata.Privilege.Package_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers for the package elements that have privilege information.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.package`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/privilege/package")
                .json(),
        )
    }
}

/// The Vapi.Metadata.Privilege.Service resource provides operations to retrieve privilege information of a service element. 
///
///  A service element is said to contain privilege information if one of the operation elements contained in this service element has privilege information.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Service<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Service<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves privilege information about the service element corresponding to serviceId.
    ///
    /// `GET /api/vapi/metadata/privilege/service/{serviceId}`
    ///
    /// Operation ID: `Vapi.Metadata.Privilege.Service_get`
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
    /// The *Vapi.Metadata.Privilege.ServiceInfo* instance that corresponds to serviceId
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service element associated with serviceId does not have any privilege information.
    pub fn get(&self, service_id: &str) -> C::Output<crate::api::vapi::metadata::privilege::ServiceInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/privilege/service/{serviceId}")
                .path(&service_id)
                .json(),
        )
    }

    /// Returns the identifiers for the service elements that have privilege information.
    ///
    /// `GET /api/vapi/metadata/privilege/service`
    ///
    /// Operation ID: `Vapi.Metadata.Privilege.Service_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers for the service elements that have privilege information.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.service`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/privilege/service")
                .json(),
        )
    }
}

