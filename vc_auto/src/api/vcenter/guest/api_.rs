// Auto-generated API structs

/// The Vcenter.Guest.CustomizationSpecs resource provides operations to manage guest customization specifications in the vCenter Server.
///
/// This resource was added in __vSphere API 6.7.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct CustomizationSpecs<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> CustomizationSpecs<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a customization specification.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VirtualMachine.Provisioning.ModifyCustSpecs`.
    ///
    /// `POST /api/vcenter/guest/customization-specs`
    ///
    /// Operation ID: `Vcenter.Guest.CustomizationSpecs_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The information i.e. name, description and the settings i.e hostname, ip address etc for the new customization specification that needs to be created.
    ///
    ///
    /// ## Returns:
    ///
    /// The name of the customization specification that is created.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.guest.CustomizationSpec`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a customization specification is already present with the same name.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the specified specification is not a valid one.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(
        &self,
        body: &crate::api::vcenter::guest::customization_specs::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/guest/customization-specs")
                .body(&body)
                .json(),
        )
    }

    /// Deletes a customization specification with the specified identifier.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VirtualMachine.Provisioning.ModifyCustSpecs`.
    ///
    /// `DELETE /api/vcenter/guest/customization-specs/{name}`
    ///
    /// Operation ID: `Vcenter.Guest.CustomizationSpecs_delete`
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// The name of the customization specification that needs to be deleted.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.guest.CustomizationSpec`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a customization specification is not found.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn delete(&self, name: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/guest/customization-specs/{name}")
                .path(&name)
                .empty(),
        )
    }

    /// Returns the content of the customization specification in the specified format. Note that any passwords in the customization specification will be set to blank values during the export operation.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VirtualMachine.Provisioning.ReadCustSpecs`.
    ///
    /// `POST /api/vcenter/guest/customization-specs/{name}?action=export`
    ///
    /// Operation ID: `Vcenter.Guest.CustomizationSpecs_export`
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// The name of the customization specification that has to be returned.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.guest.CustomizationSpec`.
    ///
    /// ### format
    /// The format in which the customization specification has to be returned.
    ///
    /// Possible values:
    ///   - `JSON`: JSON format.
    ///   - `XML`: XML format.
    ///
    ///
    /// For more information see: *Vcenter.Guest.CustomizationSpecs.Format*.
    ///
    ///
    /// ## Returns:
    ///
    /// The string representation of the customization specification in the specified format.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If value of format is not valid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the customization specification is not found.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn export(
        &self,
        name: &str,
        format: &crate::api::vcenter::guest::customization_specs::Format,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/guest/customization-specs/{name}?action=export")
                .path(&name)
                .field("format", &format)
                .json(),
        )
    }

    /// Returns the guest customization specification from vCenter with the specified identifier.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VirtualMachine.Provisioning.ReadCustSpecs`.
    ///
    /// `GET /api/vcenter/guest/customization-specs/{name}`
    ///
    /// Operation ID: `Vcenter.Guest.CustomizationSpecs_get`
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// The name of the customization specification.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.guest.CustomizationSpec`.
    ///
    ///
    /// ## Returns:
    ///
    /// A customization spec with the specified identifier.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a customization specification is not found.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(&self, name: &str) -> C::Output<crate::api::vcenter::guest::customization_specs::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/guest/customization-specs/{name}")
                .path(&name)
                .json(),
        )
    }

    /// Converts a well formatted string to a *Vcenter.Guest.CustomizationSpecs.CreateSpec*. The resulting object can be passed to *POST /vcenter/guest/customization-specs* operation.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VirtualMachine.Provisioning.ModifyCustSpecs`.
    ///
    /// `POST /api/vcenter/guest/customization-specs?action=import`
    ///
    /// Operation ID: `Vcenter.Guest.CustomizationSpecs_importSpecification`
    ///
    /// ## Parameters:
    ///
    /// ### customization_spec
    /// content to be converted to the spec.
    ///
    ///
    /// ## Returns:
    ///
    /// A proper specification of type *Vcenter.Guest.CustomizationSpecs.CreateSpec*
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the specified content cannot be properly converted into a proper valid *Vcenter.Guest.CustomizationSpecs.CreateSpec* object.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn import_specification(&self, customization_spec: &str) -> C::Output<crate::api::vcenter::guest::customization_specs::CreateSpec> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/guest/customization-specs?action=import")
                .field("customization_spec", &customization_spec)
                .json(),
        )
    }

    /// Returns information about at most 1000 visible (subject to permission checks) guest customization specifications in vCenter matching the *Vcenter.Guest.CustomizationSpecs.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 6.7.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VirtualMachine.Provisioning.ReadCustSpecs`.
    ///
    /// `GET /api/vcenter/guest/customization-specs`
    ///
    /// Operation ID: `Vcenter.Guest.CustomizationSpecs_list`
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the guest customization specifications matching the *Vcenter.Guest.CustomizationSpecs.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the *Vcenter.Guest.CustomizationSpecs.FilterSpec.OS_type* property contains a value that is not supported by the server.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.UnableToAllocateResource***: if more than 1000 guest customization specifications match the *Vcenter.Guest.CustomizationSpecs.FilterSpec*.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(&self, options: &crate::api::vcenter::guest::customization_specs::ListOptions) -> C::Output<Vec<crate::api::vcenter::guest::customization_specs::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/guest/customization-specs")
                .query("filter", &options.filter)
                .query("names", &options.names)
                .json(),
        )
    }

    /// Sets an existing specification, possibly after retrieving (by using *GET /vcenter/guest/customization-specs/{name}*) and editing it.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VirtualMachine.Provisioning.ModifyCustSpecs`.
    ///
    /// `PUT /api/vcenter/guest/customization-specs/{name}`
    ///
    /// Operation ID: `Vcenter.Guest.CustomizationSpecs_set`
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// The name of the customization specification that needs to be set.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.guest.CustomizationSpec`.
    ///
    /// ### body
    /// The new specification that will overwrite the existing specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If, based on the item's fingerprint value, the set process detects that the specification has changed since its retrieval, then the operation throws InvalidArgument exception to warn the client that he might overwrite another client's change.
    ///
    /// If the settings in spec are not valid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a customization specification is not found.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn set(
        &self,
        name: &str,
        body: &crate::api::vcenter::guest::customization_specs::Spec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/guest/customization-specs/{name}")
                .path(&name)
                .body(&body)
                .empty(),
        )
    }
}

