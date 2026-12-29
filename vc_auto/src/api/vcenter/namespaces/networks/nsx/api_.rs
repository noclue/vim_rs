// Auto-generated API structs

/// The Vcenter.Namespaces.Networks.Nsx.SharedSubnets resource provides operations to get information of shared Subnets.
///
/// This resource was added in __vSphere API 9.1.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SharedSubnets<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SharedSubnets<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information of a Subnet.
    ///
    /// This operation was added in __vSphere API 9.1.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespaces/networks/nsx/shared-subnets/{subnet}`
    ///
    /// Operation ID: `Vcenter.Namespaces.Networks.Nsx.SharedSubnets_get`
    ///
    /// ## Parameters:
    ///
    /// ### subnet
    /// Identifier of the Subnet.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.networks.nsx.SharedSubnet`.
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
    ///
    /// ## Returns:
    ///
    /// Information about a Subnet.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if project, vpc or subnet cannot be located or user does not have System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        subnet: &str,
        project: &str,
        vpc: &str,
    ) -> C::Output<crate::api::vcenter::namespaces::networks::nsx::shared_subnets::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/networks/nsx/shared-subnets/{subnet}")
                .path(&subnet)
                .query("project", &project)
                .query("vpc", &vpc)
                .json(),
        )
    }

    /// Returns Subnets matching the given filter.
    ///
    /// This operation was added in __vSphere API 9.1.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespaces/networks/nsx/shared-subnets`
    ///
    /// Operation ID: `Vcenter.Namespaces.Networks.Nsx.SharedSubnets_list`
    ///
    /// ## Parameters:
    ///
    /// ### filter
    /// Specification of matching Subnets for which information should be returned.
    ///
    /// ### purposes
    /// Purpose of the shared Subnet. Filtered Subnets must be used for all specified purposes.
    ///
    /// Possible values:
    ///   - `NAMESPACE`: The Subnet would be shared with vSphere Namespace and used by VMs or VKS Clusters. Compatible Subnets for Namespace: 
    ///   - Are not auto-created by Supervisor or VCF Automation.
    ///   - Subnet span is Superset of Namespace zones.
    ///   - Subnet is shared with Namespace's Project if the Subnet is in a different NSX Project.
    ///
    ///   - `VM_DEFAULT`: The Subnet would be shared with vSphere Namespace and used for VM default networks. Compatible Subnets for VM default network: 
    ///   - In addition to the validations for *Vcenter.Namespaces.Networks.Nsx.SharedSubnets.SubnetPurpose.NAMESPACE*, the Subnet must be part of the namespace's VPC defined in *Vcenter.Namespaces.Networks.Nsx.SharedSubnets.FilterSpec.vpc*.
    ///
    ///   - `POD_DEFAULT`: The Subnet would be shared with vSphere Namespace and used for vSphere Pod default networks. Compatible Subnets for Pod default network: 
    ///   - In addition to the validations for *Vcenter.Namespaces.Networks.Nsx.SharedSubnets.SubnetPurpose.VM_DEFAULT*, the Subnet cannot be *Vcenter.Namespaces.Networks.Nsx.SharedSubnets.AccessMode.l2_ONLY*, or *Vcenter.Namespaces.Networks.Nsx.SharedSubnets.StaticIpAllocation.enabled*" set to false.
    ///
    ///
    ///
    /// For more information see: *Vcenter.Namespaces.Networks.Nsx.SharedSubnets.SubnetPurpose*.
    ///
    /// This property was added in __vSphere API 9.1.1.0__.
    ///
    ///
    /// ## Returns:
    ///
    /// List of entities.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if filter contains errors.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if resources in filter or vpc cannot be found or user does not have System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(
        &self,
        filter: &crate::api::vcenter::namespaces::networks::nsx::shared_subnets::FilterSpec,
        purposes: &[crate::api::vcenter::namespaces::networks::nsx::shared_subnets::SubnetPurpose],
        options: &crate::api::vcenter::namespaces::networks::nsx::shared_subnets::ListOptions,
    ) -> C::Output<crate::api::vcenter::namespaces::networks::nsx::shared_subnets::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/networks/nsx/shared-subnets")
                .query("filter", &filter)
                .query("purposes", &purposes)
                .query("zones", &options.zones)
                .json(),
        )
    }
}

/// The Vcenter.Namespaces.Networks.Nsx.Subnets resource provides operations to get NSX Subnets present in a particular namespace.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Subnets<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Subnets<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns NSX Subnets and SubnetSets entities related to a specific namespace.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespaces/{namespace}/networks/nsx/subnets`
    ///
    /// Operation ID: `Vcenter.Namespaces.Networks.Nsx.Subnets_list`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier for the Namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of entities, with the length of the list limited at 1000.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if namespace could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, namespace: &str) -> C::Output<crate::api::vcenter::namespaces::networks::nsx::subnets::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/{namespace}/networks/nsx/subnets")
                .path(&namespace)
                .json(),
        )
    }
}

