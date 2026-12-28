// Auto-generated API structs

/// The Vcenter.Network.Projects.Vpcs resource provides operations to manage VPC(Virtual Private Cloud) in vCenter.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Vpcs<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Vpcs<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about a certain VPC in vCenter
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `GET /api/vcenter/network/projects/{project}/vpcs/{vpc}`
    ///
    /// Operation ID: `Vcenter.Network.Projects.Vpcs_get`
    ///
    /// ## Parameters:
    ///
    /// ### project
    /// Identifier of the project to which the VPC belongs.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.network.vpc`.
    ///
    /// ### vpc
    /// Identifier of the VPC.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.network.vpc`.
    ///
    ///
    /// ## Returns:
    ///
    /// Commonly used information about this certain VPC matching project and vpc.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no matching VPC found.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(
        &self,
        project: &str,
        vpc: &str,
    ) -> C::Output<crate::api::vcenter::network::projects::vpcs::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/network/projects/{project}/vpcs/{vpc}")
                .path(&project)
                .path(&vpc)
                .json(),
        )
    }

    /// Returns information about VPCs in vCenter matching the *Vcenter.Network.Projects.Vpcs.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `GET /api/vcenter/network/projects/{project}/vpcs`
    ///
    /// Operation ID: `Vcenter.Network.Projects.Vpcs_list`
    ///
    /// ## Parameters:
    ///
    /// ### project
    /// Identifier of the project to which the VPC belongs.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.network.vpc`.
    ///
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the VPC matching the *Vcenter.Network.Projects.Vpcs.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(
        &self,
        project: &str,
        options: &crate::api::vcenter::network::projects::vpcs::ListOptions,
    ) -> C::Output<crate::api::vcenter::network::projects::vpcs::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/network/projects/{project}/vpcs")
                .path(&project)
                .query("ids", &options.ids)
                .query("names", &options.names)
                .query("external_ids", &options.external_ids)
                .json(),
        )
    }
}

