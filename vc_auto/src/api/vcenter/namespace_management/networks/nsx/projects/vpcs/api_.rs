// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Networks.Nsx.Projects.Vpcs.Compatibility resource provides operations to retrieve the basic and Namespaces compatibility information of VPCs.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Compatibility<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Compatibility<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Check the given VPC's compatibility for Namespace creation. Compatible VPCs: 1. Belong to a compatible NSX Project (see *POST /vcenter/namespace-management/networks/nsx/projects/{project}?action=check-compatibility*) and has a compatible VPC Connectivity Profile (see *POST /vcenter/namespace-management/networks/nsx/projects/{project}/vpc-connectivity-profiles/{profile}?action=check-compatibility*). 2. Contain no IP configurations (External IP Blocks, Private (Transit Gateway) IP Blocks, or Private (VPC) CIDRs) that overlap with Service CIDRs. 3. Are not auto-created by Supervisor or VCF Automation. 4. Have a Load Balancer configured: if NSX LB used, check a LB instance is created under the VPC, if AVI is used, check LoadBalancer Endpoint is enabled in the VPC.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the property *Vcenter.NamespaceManagement.Networks.Nsx.Projects.Vpcs.Compatibility.FilterSpec.supervisor* requires `System.Read`.
    ///
    /// `POST /api/vcenter/namespace-management/networks/nsx/projects/{project}/vpcs/{vpc}?action=check-compatibility`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks.Nsx.Projects.Vpcs.Compatibility_check`
    ///
    /// ## Parameters:
    ///
    /// ### project
    /// Identifier of the Project.
    ///
    /// The parameter must be an identifier for the resource type: `NSXProject`.
    ///
    /// ### vpc
    /// Identifier of the VPC.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.networks.nsx.Vpc`.
    ///
    /// ### filter
    /// Specification of matching VPC for which information should be returned.
    ///
    ///
    /// ## Returns:
    ///
    /// VPC compatibility summaries.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if filter contain any errors.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have `System.Read` privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if project or vpc cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn check(
        &self,
        project: &str,
        vpc: &str,
        filter: &crate::api::vcenter::namespace_management::networks::nsx::projects::vpcs::compatibility::FilterSpec,
    ) -> C::Output<crate::api::vcenter::namespace_management::networks::nsx::projects::vpcs::compatibility::Summary> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/networks/nsx/projects/{project}/vpcs/{vpc}?action=check-compatibility")
                .path(&project)
                .path(&vpc)
                .query("filter", &filter)
                .json(),
        )
    }
}

