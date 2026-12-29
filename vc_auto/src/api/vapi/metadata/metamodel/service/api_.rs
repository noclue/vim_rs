// Auto-generated API structs

/// The Vapi.Metadata.Metamodel.Service.Operation resource provides operations to retrieve metamodel information of an operation element in the interface definition language.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Operation<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Operation<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the metamodel information about an operation element corresponding to operationId contained in the service element corresponding to serviceId.
    ///
    /// `GET /api/vapi/metadata/metamodel/service/{serviceId}/operation/{operationId}`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Service.Operation_get`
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
    /// The *Vapi.Metadata.Metamodel.OperationInfo* instance that corresponds to operationId defined in scope serviceId.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service element associated with serviceId does not exist in any of the package elements.
    ///
    /// if the operation element associated with operationId does not exist in the service element.
    pub fn get(
        &self,
        service_id: &str,
        operation_id: &str,
    ) -> C::Output<crate::api::vapi::metadata::metamodel::OperationInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/service/{serviceId}/operation/{operationId}")
                .path(&service_id)
                .path(&operation_id)
                .json(),
        )
    }

    /// Returns the identifiers for the operation elements that are defined in the scope of serviceId.
    ///
    /// `GET /api/vapi/metadata/metamodel/service/{serviceId}/operation`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Service.Operation_list`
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
    /// The list of identifiers for the operation elements that are defined in the scope of serviceId.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.operation`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service element associated with serviceId does not exist in any of the package elements.
    pub fn list(&self, service_id: &str) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/service/{serviceId}/operation")
                .path(&service_id)
                .json(),
        )
    }
}

