// Auto-generated API structs

/// The Vcenter.Network.Projects resource provides operations to manage projects in vCenter.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Projects<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Projects<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about a certain project in vCenter matching project.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `GET /api/vcenter/network/projects/{project}`
    ///
    /// Operation ID: `Vcenter.Network.Projects_get`
    ///
    /// ## Parameters:
    ///
    /// ### project
    /// Identifier of the project.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.network.project`.
    ///
    ///
    /// ## Returns:
    ///
    /// Commonly used information about a certain project matching project.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no project associated with project.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(&self, project: &str) -> C::Output<crate::api::vcenter::network::projects::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/network/projects/{project}")
                .path(&project)
                .json(),
        )
    }

    /// Returns information about projects in vCenter matching the *Vcenter.Network.Projects.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `GET /api/vcenter/network/projects`
    ///
    /// Operation ID: `Vcenter.Network.Projects_list`
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the projects matching the *Vcenter.Network.Projects.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(&self, options: &crate::api::vcenter::network::projects::ListOptions) -> C::Output<crate::api::vcenter::network::projects::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/network/projects")
                .query("ids", &options.ids)
                .query("names", &options.names)
                .query("external_ids", &options.external_ids)
                .json(),
        )
    }
}

