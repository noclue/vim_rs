// Auto-generated API structs

/// The Vcenter.Namespaces.User.Instances resource provides operations to access namespaces for non-administrative users.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Instances<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Instances<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns namespaces matching the *Vcenter.Namespaces.User.Instances.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/vcenter/namespaces-user/namespaces`
    ///
    /// Operation ID: `Vcenter.Namespaces.User.Instances_list`
    ///
    /// ## Returns:
    ///
    /// List of Namespace identifiers together with the API endpoint for each namespace.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user does not have Namespaces.ListAccess privilege to perform this operation.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, options: &crate::api::vcenter::namespaces::user::instances::ListOptions) -> C::Output<Vec<crate::api::vcenter::namespaces::user::instances::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces-user/namespaces")
                .query("filter", &options.filter)
                .query("groups", &options.groups)
                .json(),
        )
    }
}

