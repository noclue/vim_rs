// Auto-generated API structs

/// The Vcenter.Network.Projects.Vpcs.Subnets resource provides operations to manage subnets in vCenter.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Subnets<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Subnets<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about a certain subnet in vCenter
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `GET /api/vcenter/network/projects/{project}/vpcs/{vpc}/subnets/{subnet}`
    ///
    /// Operation ID: `Vcenter.Network.Projects.Vpcs.Subnets_get`
    ///
    /// ## Parameters:
    ///
    /// ### project
    /// Identifier of the project to which the subnet belongs.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.network.subnet`.
    ///
    /// ### vpc
    /// Identifier of the VPC to which the subnet belongs.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.network.subnet`.
    ///
    /// ### subnet
    /// Identifier of the subnet.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.network.subnet`.
    ///
    ///
    /// ## Returns:
    ///
    /// Commonly used information about this certain subnet matching project, vpc and subnet.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no matching subnet found.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(
        &self,
        project: &str,
        vpc: &str,
        subnet: &str,
    ) -> C::Output<crate::api::vcenter::network::projects::vpcs::subnets::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/network/projects/{project}/vpcs/{vpc}/subnets/{subnet}")
                .path(&project)
                .path(&vpc)
                .path(&subnet)
                .json(),
        )
    }

    /// Returns information about subnets in vCenter matching the *Vcenter.Network.Projects.Vpcs.Subnets.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `GET /api/vcenter/network/projects/{project}/vpcs/{vpc}/subnets`
    ///
    /// Operation ID: `Vcenter.Network.Projects.Vpcs.Subnets_list`
    ///
    /// ## Parameters:
    ///
    /// ### project
    /// Identifier of the project to which the subnet belongs.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.network.subnet`.
    ///
    /// ### vpc
    /// Identifier of the VPC to which the subnet belongs.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.network.subnet`.
    ///
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the subnets matching the *Vcenter.Network.Projects.Vpcs.Subnets.FilterSpec*.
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
        vpc: &str,
        options: &crate::api::vcenter::network::projects::vpcs::subnets::ListOptions,
    ) -> C::Output<crate::api::vcenter::network::projects::vpcs::subnets::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/network/projects/{project}/vpcs/{vpc}/subnets")
                .path(&project)
                .path(&vpc)
                .query("ids", &options.ids)
                .query("names", &options.names)
                .query("external_ids", &options.external_ids)
                .json(),
        )
    }
}

