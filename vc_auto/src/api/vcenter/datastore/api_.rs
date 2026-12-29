// Auto-generated API structs

/// The Vcenter.Datastore.DefaultPolicy resource provides operations related to storage policies associated with datastore object. The *GET /vcenter/datastore/{datastore}/default-policy* operation provides information about the default storage policy associated with the specific datastore.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct DefaultPolicy<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> DefaultPolicy<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the identifier of the current default storage policy associated with the specified datastore.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/datastore/{datastore}/default-policy`
    ///
    /// Operation ID: `Vcenter.Datastore.DefaultPolicy_get`
    ///
    /// ## Parameters:
    ///
    /// ### datastore
    /// Identifier of the datastore for which the default policy is requested.
    ///
    /// The parameter must be an identifier for the resource type: `Datastore`.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the default storage policy associated with the specified datastore.
    ///
    /// this field is missing or `null` if there is no default storage policy associated with the datastore.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.StoragePolicy`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified datastore does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(&self, datastore: &str) -> C::Output<Option<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/datastore/{datastore}/default-policy")
                .path(&datastore)
                .json(),
        )
    }
}

