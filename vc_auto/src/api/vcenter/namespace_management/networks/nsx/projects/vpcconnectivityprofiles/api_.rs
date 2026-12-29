// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Networks.Nsx.Projects.Vpcconnectivityprofiles.Compatibility resource provides operations to retrieve the basic and Supervisor enablement compatibility information of VPC Connectivity Profiles.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Compatibility<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Compatibility<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Check the given VPC Connectivity Profile compatibility with a Supervisor enablement. A valid VPC Connectivity Profile requires that a Gateway Connection exists in the Transit Gateway External Attachment, External IP Blocks exist, Private (Transit Gateway) IP Blocks exist, and Auto SNAT is enabled.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `POST /api/vcenter/namespace-management/networks/nsx/projects/{project}/vpc-connectivity-profiles/{profile}?action=check-compatibility`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks.Nsx.Projects.Vpcconnectivityprofiles.Compatibility_check`
    ///
    /// ## Parameters:
    ///
    /// ### project
    /// Identifier of the Project.
    ///
    /// The parameter must be an identifier for the resource type: `NSXProject`.
    ///
    /// ### profile
    /// Identifier of the VPC Connectivity Profile.
    ///
    /// The parameter must be an identifier for the resource type: `VpcConnectivityProfile`.
    ///
    ///
    /// ## Returns:
    ///
    /// VPC Connectivity Profile compatibility summaries.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the filter contains any errors.
    ///
    /// This error was added in __vSphere API 9.1.0.0__.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have `System.Read` privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if project or profile cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn check(
        &self,
        project: &str,
        profile: &str,
        options: &crate::api::vcenter::namespace_management::networks::nsx::projects::vpcconnectivityprofiles::compatibility::CheckOptions,
    ) -> C::Output<crate::api::vcenter::namespace_management::networks::nsx::projects::vpcconnectivityprofiles::compatibility::Summary> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/networks/nsx/projects/{project}/vpc-connectivity-profiles/{profile}?action=check-compatibility")
                .path(&project)
                .path(&profile)
                .query("filter", &options.filter)
                .query("zones", &options.zones)
                .json(),
        )
    }
}

