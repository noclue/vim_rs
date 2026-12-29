// Auto-generated API structs

/// The Vcenter.ConsumptionDomains.Zones.Capacity.Summary resource provides operations to retrieve capacity of resources in a single vSphere Zone.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Summary<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Summary<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieve information about resource capacity in the specified vSphere Zone.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.consumption_domains.Zone` referenced by the parameter zone requires `System.Read`.
    ///
    /// `GET /api/vcenter/consumption-domains/zones/{zone}/capacity/summary`
    ///
    /// Operation ID: `Vcenter.ConsumptionDomains.Zones.Capacity.Summary_get`
    ///
    /// ## Parameters:
    ///
    /// ### zone
    /// Identifier of the zone from which to retrieve the resource capacity.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    ///
    /// ## Returns:
    ///
    /// Returns the current resource capacity information in the specified vSphere Zone.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the zone is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if an unexpected error occurs.
    pub fn get(&self, zone: &str) -> C::Output<crate::api::vcenter::consumption_domains::zones::capacity::summary::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/consumption-domains/zones/{zone}/capacity/summary")
                .path(&zone)
                .json(),
        )
    }

    /// Retrieve information about per-cluster resource capacity for each cluster in associated state in the specified vSphere Zone. Note that the clusters in the removing state will not be included in the result.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.consumption_domains.Zone` referenced by the parameter zone requires `System.Read`.
    ///
    /// `POST /api/vcenter/consumption-domains/zones/{zone}/capacity/summary?action=get-per-cluster`
    ///
    /// Operation ID: `Vcenter.ConsumptionDomains.Zones.Capacity.Summary_getPerCluster`
    ///
    /// ## Parameters:
    ///
    /// ### zone
    /// Identifier of the zone from which to retrieve the resource capacity.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    ///
    /// ## Returns:
    ///
    /// Returns the current per-cluster resource capacity information in the specified vSphere Zone.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the zone is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if an unexpected error occurs.
    pub fn get_per_cluster(&self, zone: &str) -> C::Output<crate::api::vcenter::consumption_domains::zones::capacity::summary::ClusterInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/consumption-domains/zones/{zone}/capacity/summary?action=get-per-cluster")
                .path(&zone)
                .json(),
        )
    }
}

