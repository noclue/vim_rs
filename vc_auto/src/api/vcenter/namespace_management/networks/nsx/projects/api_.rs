// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Networks.Nsx.Projects.Compatibility resource provides operations to retrieve the basic and Supervisor enablement compatibility information of Projects.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Compatibility<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Compatibility<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Check if the given NSX project is compatible for Supervisor enablement. Validation checks: NSX project is constrained to the "default" Overlay Transport Zone in NSX.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `POST /api/vcenter/namespace-management/networks/nsx/projects/{project}?action=check-compatibility`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks.Nsx.Projects.Compatibility_check`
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
    /// Project summary with details about incompatibities if any.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have `System.Read` privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if project cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn check(&self, project: &str) -> C::Output<crate::api::vcenter::namespace_management::networks::nsx::projects::compatibility::Summary> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/networks/nsx/projects/{project}?action=check-compatibility")
                .path(&project)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Networks.Nsx.Projects.VpcConnectivityProfiles provides operations to get information of VPC Connectivity Profiles.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct VpcConnectivityProfiles<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> VpcConnectivityProfiles<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information of a VPC Connectivity Profile.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/networks/nsx/projects/{project}/vpc-connectivity-profiles/{profile}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks.Nsx.Projects.VpcConnectivityProfiles_get`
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
    /// Information about a VPC Connectivity Profile.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if profile cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        project: &str,
        profile: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::networks::nsx::projects::vpc_connectivity_profiles::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/networks/nsx/projects/{project}/vpc-connectivity-profiles/{profile}")
                .path(&project)
                .path(&profile)
                .json(),
        )
    }

    /// Returns a list of VPC Connectivity Profiles matching the given filter.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/networks/nsx/projects/{project}/vpc-connectivity-profiles`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks.Nsx.Projects.VpcConnectivityProfiles_list`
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
    /// List of VPC Connectivity Profiles matching the given filter.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have `System.Read` privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if project cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(
        &self,
        project: &str,
        options: &crate::api::vcenter::namespace_management::networks::nsx::projects::vpc_connectivity_profiles::ListOptions,
    ) -> C::Output<crate::api::vcenter::namespace_management::networks::nsx::projects::vpc_connectivity_profiles::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/networks/nsx/projects/{project}/vpc-connectivity-profiles")
                .path(&project)
                .query("filter", &options.filter)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Networks.Nsx.Projects.Vpcs resource provides operations to retrieve the basic information for VPCs.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Vpcs<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Vpcs<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information of a VPC.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/networks/nsx/projects/{project}/vpcs/{vpc}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks.Nsx.Projects.Vpcs_get`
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
    ///
    /// ## Returns:
    ///
    /// Information about a VPC.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if project or vpc cannot be found in NSX.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        project: &str,
        vpc: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::networks::nsx::projects::vpcs::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/networks/nsx/projects/{project}/vpcs/{vpc}")
                .path(&project)
                .path(&vpc)
                .json(),
        )
    }

    /// Returns a list of VPCs matching the given filter.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/networks/nsx/projects/{project}/vpcs`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Networks.Nsx.Projects.Vpcs_list`
    ///
    /// ## Parameters:
    ///
    /// ### project
    /// Identifier of the Project.
    ///
    /// The parameter must be an identifier for the resource type: `NSXProject`.
    ///
    /// ### filter
    /// Specification of matching VPCs for which information should be returned.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.NamespaceManagement.Networks.Nsx.Projects.Vpcs.FilterSpec* with all properties missing or `null` which means all VPCs will be returned.
    ///
    ///
    /// ## Returns:
    ///
    /// List of VPC summaries matching the given filter.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if one or more fields of the *Vcenter.NamespaceManagement.Networks.Nsx.Projects.Vpcs.FilterSpec* is incorrect.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have `System.Read` privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if project cannot be found in NSX.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(
        &self,
        project: &str,
        filter: &crate::api::vcenter::namespace_management::networks::nsx::projects::vpcs::FilterSpec,
    ) -> C::Output<crate::api::vcenter::namespace_management::networks::nsx::projects::vpcs::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/networks/nsx/projects/{project}/vpcs")
                .path(&project)
                .query("filter", &filter)
                .json(),
        )
    }
}

