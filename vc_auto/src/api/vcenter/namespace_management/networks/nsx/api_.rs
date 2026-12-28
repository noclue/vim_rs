// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Networks.Nsx.DistributedSwitches resource provides operations to get the basic information of Distributed Switches.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct DistributedSwitches<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> DistributedSwitches<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns basic information of the Distributed Switches matching the *Vcenter.NamespaceManagement.Networks.Nsx.DistributedSwitches.FilterSpec*, and their compatibility information.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Vcenter.NamespaceManagement.Networks.Nsx.DistributedSwitches.FilterSpec.cluster* requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/networks/nsx/distributed-switches`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks.Nsx.DistributedSwitches_list`
    ///
    /// ## Returns:
    ///
    /// List of Distributed Switches summaries matching the *Vcenter.NamespaceManagement.Networks.Nsx.DistributedSwitches.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if one or more fields of the *Vcenter.NamespaceManagement.Networks.Nsx.DistributedSwitches.FilterSpec* is incorrect.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, options: &crate::api::vcenter::namespace_management::networks::nsx::distributed_switches::ListOptions) -> C::Output<Vec<crate::api::vcenter::namespace_management::networks::nsx::distributed_switches::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/networks/nsx/distributed-switches")
                .query("filter", &options.filter)
                .query("zones", &options.zones)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Networks.Nsx.Edges resource provides operations to retrieve the basic information for NSX Edges.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Edges<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Edges<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns a list of Edges matching the given filter and their compatibility information.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/networks/nsx/edges`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks.Nsx.Edges_list`
    ///
    /// ## Returns:
    ///
    /// List of Edge summaries matching the given filter.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if one or more fields of the *Vcenter.NamespaceManagement.Networks.Nsx.Edges.FilterSpec* is incorrect.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have `System.Read` privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, options: &crate::api::vcenter::namespace_management::networks::nsx::edges::ListOptions) -> C::Output<Vec<crate::api::vcenter::namespace_management::networks::nsx::edges::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/networks/nsx/edges")
                .query("filter", &options.filter)
                .query("distributed_switch", &options.distributed_switch)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Networks.Nsx.Projects provides operations to get information of NSX Projects.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Projects<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Projects<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information of a NSX Project.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/networks/nsx/projects/{project}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks.Nsx.Projects_get`
    ///
    /// ## Parameters:
    ///
    /// ### project
    /// Identifier of the Project.
    ///
    /// The parameter must be an identifier for the resource type: `NSXProject`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about a Project.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if project cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, project: &str) -> C::Output<crate::api::vcenter::namespace_management::networks::nsx::projects::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/networks/nsx/projects/{project}")
                .path(&project)
                .json(),
        )
    }

    /// Returns information of NSX Projects.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/networks/nsx/projects`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks.Nsx.Projects_list`
    ///
    /// ## Returns:
    ///
    /// List of summaries of Projects matching the given filter.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, options: &crate::api::vcenter::namespace_management::networks::nsx::projects::ListOptions) -> C::Output<crate::api::vcenter::namespace_management::networks::nsx::projects::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/networks/nsx/projects")
                .query("filter", &options.filter)
                .json(),
        )
    }
}

