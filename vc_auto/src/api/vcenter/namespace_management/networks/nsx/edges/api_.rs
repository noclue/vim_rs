// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 9.1.0.0__.  Use *Vcenter.NamespaceManagement.Networks.Nsx.Edges* instead. 
///
/// The Vcenter.NamespaceManagement.Networks.Nsx.Edges.Compatibility resource provides operations to retrieve the basic and Namespaces compatibility information of Edges.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Compatibility<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Compatibility<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.  Use *GET /vcenter/namespace-management/networks/nsx/edges* instead. 
    ///
    /// Returns a list of Edges matching the given filter and their compatibility information.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `POST /api/vcenter/namespace-management/networks/nsx/edges?action=check_compatibility`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks.Nsx.Edges.Compatibility_check`
    ///
    /// ## Returns:
    ///
    /// List of Edge compatibility summaries matching the given filter.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if one or more fields of the given filter is incorrect.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have `System.Read` privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn check(&self, options: &crate::api::vcenter::namespace_management::networks::nsx::edges::compatibility::CheckOptions) -> C::Output<Vec<crate::api::vcenter::namespace_management::networks::nsx::edges::compatibility::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/networks/nsx/edges?action=check_compatibility")
                .query("filter", &options.filter)
                .query("distributed_switch", &options.distributed_switch)
                .json(),
        )
    }
}

