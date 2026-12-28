// Auto-generated API structs

/// The Vapi.Metadata.Privilege.Service.Operation resource provides operations to retrieve privilege information of an operation element. 
///
///  An operation element is said to contain privilege information if there are any privileges assigned to the operation element or if one of the parameter elements contained in it has privileges assigned in privilege definition file.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Operation<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Operation<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the privilege information about an operation element corresponding to operationId contained in the service element corresponding to serviceId.
    ///
    /// `GET /api/vapi/metadata/privilege/service/{serviceId}/operation/{operationId}`
    ///
    /// Operation ID: `Vapi.Metadata.Privilege.Service.Operation_get`
    ///
    /// ## Parameters:
    ///
    /// ### service_id
    /// Identifier of the service element.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vapi.service`.
    ///
    /// ### operation_id
    /// Identifier of the operation element.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vapi.operation`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Vapi.Metadata.Privilege.OperationInfo* instance that corresponds to operationId.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service element associated with serviceId does not exist.
    ///
    /// if the operation element associated with operationId does not exist.
    ///
    /// if the operation element associated with operationId does not have any privilege information.
    pub fn get(
        &self,
        service_id: &str,
        operation_id: &str,
    ) -> C::Output<crate::api::vapi::metadata::privilege::OperationInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/privilege/service/{serviceId}/operation/{operationId}")
                .path(&service_id)
                .path(&operation_id)
                .json(),
        )
    }

    /// Returns the identifiers for the operation elements contained in the service element corresponding to serviceId that have privilege information.
    ///
    /// `GET /api/vapi/metadata/privilege/service/{serviceId}/operation`
    ///
    /// Operation ID: `Vapi.Metadata.Privilege.Service.Operation_list`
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
    /// List of identifiers for the operation elements contained in the service element that have privilege information.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.operation`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service element associated with serviceId does not have any operation elements that have privilege information.
    pub fn list(&self, service_id: &str) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/privilege/service/{serviceId}/operation")
                .path(&service_id)
                .json(),
        )
    }
}

