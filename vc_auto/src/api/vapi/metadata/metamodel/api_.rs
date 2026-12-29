// Auto-generated API structs

/// The Vapi.Metadata.Metamodel.Component resource providers operations to retrieve metamodel information of a component element. 
///
///  A component defines a set of functionality that is deployed together and versioned together. For example, all the resources that belong to VMware Content Library are part of a single component. A component element describes a component. A component element contains one or more package elements. 
///
///  The operations for package elements are provided by resource *Vapi.Metadata.Metamodel.Package*.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Component<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Component<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the fingerprint computed from the metamodel metadata of the component element corresponding to componentId. 
    ///
    ///  The fingerprint provides clients an efficient way to check if the metadata for a particular component element has been modified on the server. The client can do this by comparing the result of this operation with the fingerprint returned in the result of *GET /vapi/metadata/metamodel/component/{componentId}*.
    ///
    /// `GET /api/vapi/metadata/metamodel/component/{componentId}/fingerprint`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Component_fingerprint`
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
    /// The fingerprint computed from the metamodel metadata of the component element.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the component element associated with componentId is not registered with the infrastructure.
    pub fn fingerprint(&self, component_id: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/component/{componentId}/fingerprint")
                .path(&component_id)
                .json(),
        )
    }

    /// Retrieves metamodel information about the component element corresponding to componentId. 
    ///
    ///  The *Vapi.Metadata.Metamodel.ComponentData* contains the metamodel information about the component and it's fingerprint. It contains information about all the package elements that are contained in this component element.
    ///
    /// `GET /api/vapi/metadata/metamodel/component/{componentId}`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Component_get`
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
    /// The *Vapi.Metadata.Metamodel.ComponentData* instance that corresponds to componentId.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the component element associated with componentId is not registered with the infrastructure.
    pub fn get(&self, component_id: &str) -> C::Output<crate::api::vapi::metadata::metamodel::ComponentData> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/component/{componentId}")
                .path(&component_id)
                .json(),
        )
    }

    /// Returns the identifiers for the component elements that are registered with the infrastructure.
    ///
    /// `GET /api/vapi/metadata/metamodel/component`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Component_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers for the component elements that are registered with the infrastructure.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.component`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/component")
                .json(),
        )
    }
}

/// The Vapi.Metadata.Metamodel.Enumeration resource provides operations to retrieve metamodel information about an enumeration element in the interface definition language. 
///
///  The Vapi.Metadata.Metamodel.Enumeration has a list of enumeration value elements.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Enumeration<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Enumeration<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves information about the enumeration element corresponding to enumerationId. 
    ///
    ///  The *Vapi.Metadata.Metamodel.EnumerationInfo* contains the metamodel information about the enumeration value element contained in the enumeration element.
    ///
    /// `GET /api/vapi/metadata/metamodel/enumeration/{enumerationId}`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Enumeration_get`
    ///
    /// ## Parameters:
    ///
    /// ### enumeration_id
    /// Identifier of the enumeration element.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vapi.enumeration`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Vapi.Metadata.Metamodel.EnumerationInfo* instance that corresponds to enumerationId
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the enumeration element associated with enumerationId is not contained in any of the package elements, service elements and structure elements.
    pub fn get(&self, enumeration_id: &str) -> C::Output<crate::api::vapi::metadata::metamodel::EnumerationInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/enumeration/{enumerationId}")
                .path(&enumeration_id)
                .json(),
        )
    }

    /// Returns the identifiers for the enumeration elements that are contained in all the package elements, service elements and structure elements.
    ///
    /// `GET /api/vapi/metadata/metamodel/enumeration`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Enumeration_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers for the enumeration elements.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.enumeration`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/enumeration")
                .json(),
        )
    }
}

/// The Vapi.Metadata.Metamodel.Package resource provides operations to retrieve metamodel information about a package element in the interface definition language. 
///
///  A package is a logical grouping of services, structures and enumerations. A package element describes the package. It contains the service elements, structure elements and enumeration elements that are grouped together.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Package<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Package<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves information about the package element corresponding to packageId.
    ///
    /// `GET /api/vapi/metadata/metamodel/package/{packageId}`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Package_get`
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
    /// The *Vapi.Metadata.Metamodel.PackageInfo* instance that corresponds to packageId.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the package element associated with packageId does not exist.
    pub fn get(&self, package_id: &str) -> C::Output<crate::api::vapi::metadata::metamodel::PackageInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/package/{packageId}")
                .path(&package_id)
                .json(),
        )
    }

    /// Returns the identifiers for the packages elements that are contained in all the registered component elements.
    ///
    /// `GET /api/vapi/metadata/metamodel/package`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Package_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers for the package elements that are contained in all the registered component elements.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.package`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/package")
                .json(),
        )
    }
}

/// The *Vapi.Metadata.Metamodel.Resource* resource provides operations to retrieve information about resource types. 
///
///  A service is a logical grouping of operations that operate on an entity. Each entity is identifier by a namespace (or resource type) and an unique identifier.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Resource<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Resource<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the set of resource types present across all the service elements contained in all the package elements.
    ///
    /// `GET /api/vapi/metadata/metamodel/resource`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Resource_list`
    ///
    /// ## Returns:
    ///
    /// Set of resource types
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.resource`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/resource")
                .json(),
        )
    }
}

/// The Vapi.Metadata.Metamodel.Service resource provides operations to retrieve metamodel information about a service element in the interface definition language. 
///
///  A service is a logical grouping of operations that operate on some entity. A service element describes a service. It contains operation elements that describe the operations grouped in the service. It also contains structure elements and enumeration elements corresponding to the structures and enumerations defined in the service.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Service<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Service<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves information about the service element corresponding to serviceId. 
    ///
    ///  The *Vapi.Metadata.Metamodel.ServiceInfo* contains the metamodel information for the operation elements, structure elements and enumeration elements contained in the service element.
    ///
    /// `GET /api/vapi/metadata/metamodel/service/{serviceId}`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Service_get`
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
    /// The *Vapi.Metadata.Metamodel.ServiceInfo* instance that corresponds to serviceId
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service element associated with serviceId is not registered with the infrastructure.
    pub fn get(&self, service_id: &str) -> C::Output<crate::api::vapi::metadata::metamodel::ServiceInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/service/{serviceId}")
                .path(&service_id)
                .json(),
        )
    }

    /// Returns the identifiers for the service elements that are currently registered with the infrastructure. 
    ///
    ///  The list of service elements is an aggregate list of all the service elements contained in all the package elements.
    ///
    /// `GET /api/vapi/metadata/metamodel/service`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Service_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers for the service elements that are currently registered with the infrastructure.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.service`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/service")
                .json(),
        )
    }
}

/// The Vapi.Metadata.Metamodel.Structure resource providers operations to retrieve metamodel information about a structure element in the interface definition language.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Structure<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Structure<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves information about the structure element corresponding to structureId. 
    ///
    ///  The *Vapi.Metadata.Metamodel.StructureInfo* contains the metamodel information about the structure element. It contains information about all the field elements and enumeration elements contained in this structure element.
    ///
    /// `GET /api/vapi/metadata/metamodel/structure/{structureId}`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Structure_get`
    ///
    /// ## Parameters:
    ///
    /// ### structure_id
    /// Identifier of the structure element.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vapi.structure`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Vapi.Metadata.Metamodel.StructureInfo* instance that corresponds to structureId.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the structure element associated with structureId is not contained in any of the package elements or service elements.
    pub fn get(&self, structure_id: &str) -> C::Output<crate::api::vapi::metadata::metamodel::StructureInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/structure/{structureId}")
                .path(&structure_id)
                .json(),
        )
    }

    /// Returns the identifiers for the structure elements that are contained in all the package elements and service elements.
    ///
    /// `GET /api/vapi/metadata/metamodel/structure`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Structure_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers for the structure elements.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.structure`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/structure")
                .json(),
        )
    }
}

