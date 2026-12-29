// Auto-generated API structs

/// The Vcenter.Authorization.VtContainers.Mappings resource can be used to manage the relationship between containerized objects and vTContainer instances. A containerized object is any data object that is associated with a vTContainer instance, and can be of any resource type. 
///
///  Each vTContainer instance can hold any number of containerized objects, but there is a service defined limit to the number of vTContainer instances that can be associated with a single containerized object. 
///
///  When a containerized object is deleted, its mappings to vTContainer instances are automatically removed. However, a vTContainer instance cannot be deleted until all mappings to it have been removed.
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Mappings<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Mappings<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a new mapping that associates an object with a vTContainer instance.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Authorization.ModifyVTContainerMappings`.
    ///
    /// `POST /api/vcenter/authorization/vt-containers/mappings`
    ///
    /// Operation ID: `Vcenter.Authorization.VtContainers.Mappings_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The specification of a new mapping.
    ///
    ///
    /// ## Returns:
    ///
    /// The identifier of the new mapping.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.authorization.vt_containers.Mapping`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if the configuration already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the inputs are not valid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the limit of mappings for the specified object has been reached.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the object type does not support containerization.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller does not have the Authorization.ModifyPermissions privilege on the specified object.
    ///
    /// if the caller does not have privilege to access objects in the specified vTContainer.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the vTContainer or the object does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn create(
        &self,
        body: &crate::api::vcenter::authorization::vt_containers::mappings::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/authorization/vt-containers/mappings")
                .body(&body)
                .json(),
        )
    }

    /// Removes a mapping. The related object will no longer be associated with the vTContainer instance.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Authorization.ModifyVTContainerMappings`.
    ///
    /// `DELETE /api/vcenter/authorization/vt-containers/mappings/{mapping}`
    ///
    /// Operation ID: `Vcenter.Authorization.VtContainers.Mappings_delete`
    ///
    /// ## Parameters:
    ///
    /// ### mapping
    /// The mapping identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.authorization.vt_containers.Mapping`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller does not have the Authorization.ModifyPermissions privilege on the object that is associated with the mapping.
    ///
    /// if the caller does not have privilege to access objects in the vTContainer that is associated with the mapping.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the mapping is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn delete(&self, mapping: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/authorization/vt-containers/mappings/{mapping}")
                .path(&mapping)
                .empty(),
        )
    }

    /// Returns information about a single mapping indicating the containerized object and its associated vTContainer instance.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/authorization/vt-containers/mappings/{mapping}`
    ///
    /// Operation ID: `Vcenter.Authorization.VtContainers.Mappings_get`
    ///
    /// ## Parameters:
    ///
    /// ### mapping
    /// The mapping identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.authorization.vt_containers.Mapping`.
    ///
    ///
    /// ## Returns:
    ///
    /// The mapping information.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller does not have privilege to access objects in the vTContainer that is associated with the mapping.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the mapping is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn get(&self, mapping: &str) -> C::Output<crate::api::vcenter::authorization::vt_containers::mappings::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/authorization/vt-containers/mappings/{mapping}")
                .path(&mapping)
                .json(),
        )
    }

    /// Returns the list of mappings indicating the containerized objects and their associated vTContainer instances.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/authorization/vt-containers/mappings`
    ///
    /// Operation ID: `Vcenter.Authorization.VtContainers.Mappings_list`
    ///
    /// ## Returns:
    ///
    /// A list of mappings.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the inputs are not valid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller cannot be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn list(&self, options: &crate::api::vcenter::authorization::vt_containers::mappings::ListOptions) -> C::Output<crate::api::vcenter::authorization::vt_containers::mappings::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/authorization/vt-containers/mappings")
                .query("vtcontainers", &options.vtcontainers)
                .query("types", &options.types)
                .query("iterate", &options.iterate)
                .json(),
        )
    }
}

