// Auto-generated API structs

/// The Vapi.Metadata.Metamodel.Resource.Model resource provides operations to retrieve information about models. 
///
///  A structure is used as a model if it is used for persisting data about an entity. Some of the fields in the model structure are also used for creating indexes for querying. 
///
///  One or more services can operate on the same resource type. One or more services can provide the model structure for an entity of this resource type. Using Vapi.Metadata.Metamodel.Resource.Model resource you can retrieve the list of all the structure elements that are model structures for a given resource type.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Model<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Model<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the set of identifiers for the structure elements that are models for the resource type corresponding to resourceId. 
    ///
    ///  The *Vapi.Metadata.Metamodel.Structure* resource provides operations to retrieve more details about the structure elements corresponding to the identifiers returned by this operation.
    ///
    /// `GET /api/vapi/metadata/metamodel/resource/{resourceId}/model`
    ///
    /// Operation ID: `Vapi.Metadata.Metamodel.Resource.Model_list`
    ///
    /// ## Parameters:
    ///
    /// ### resource_id
    /// Identifier of the resource type.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vapi.resource`.
    ///
    ///
    /// ## Returns:
    ///
    /// The set of identifiers for the models that are associated with the resource type in resourceId.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vapi.structure`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the resource type associated with resourceId does not exist.
    pub fn list(&self, resource_id: &str) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vapi/metadata/metamodel/resource/{resourceId}/model")
                .path(&resource_id)
                .json(),
        )
    }
}

