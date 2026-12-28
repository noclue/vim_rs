// Auto-generated API structs

/// The Vcenter.ConsumptionDomains.ZoneAssociations.AssociationChanges resource provides functionality to list changes to zone-cluster associations using long-polling.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct AssociationChanges<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> AssociationChanges<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns zone-cluster association changes.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `POST /api/vcenter/consumption-domains/zone-associations/association-changes?action=query`
    ///
    /// Operation ID: `Vcenter.ConsumptionDomains.ZoneAssociations.AssociationChanges_list`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The specification for the query, see *Vcenter.ConsumptionDomains.ZoneAssociations.AssociationChanges.QuerySpec*
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.ConsumptionDomains.ZoneAssociations.AssociationChanges.QuerySpec* with all properties missing or `null`.
    ///
    ///
    /// ## Returns:
    ///
    /// The zone-cluster association changes matching the FilterSpec in the QuerySpec.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: *POST /vcenter/consumption-domains/zone-associations/association-changes?action=query* throws InvalidArgument if a negative value is specified for *Vcenter.ConsumptionDomains.ZoneAssociations.AssociationChanges.QuerySpec.timeout*, or any zone identifier specified in *Vcenter.ConsumptionDomains.ZoneAssociations.AssociationChanges.FilterSpec.zones* cannot be found.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the token specified in the filter spec is no longer available.
    ///
    /// ***500 Vapi.Std.Errors.Error***: when unexpected error is encountered.
    pub fn list(
        &self,
        body: Option<&crate::api::vcenter::consumption_domains::zone_associations::association_changes::QuerySpec>,
    ) -> C::Output<crate::api::vcenter::consumption_domains::zone_associations::association_changes::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/consumption-domains/zone-associations/association-changes?action=query")
                .body(&body)
                .json(),
        )
    }
}

/// The Vcenter.ConsumptionDomains.ZoneAssociations.Cluster resource provides operations to query zone-cluster associations.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Cluster<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Cluster<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns zone-cluster associations that match the specified filter.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/consumption-domains/zone-associations/cluster`
    ///
    /// Operation ID: `Vcenter.ConsumptionDomains.ZoneAssociations.Cluster_list`
    ///
    /// ## Returns:
    ///
    /// Zone-cluster associations matching the *Vcenter.ConsumptionDomains.ZoneAssociations.Cluster.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have all of the privileges described as follows: - The resource com.vmware.vcenter.consumption_domains.Zone referenced by the parameter zones in Vcenter.ConsumptionDomains.ZoneAssociations.Cluster.FilterSpec requires System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: when unexpected error is encountered.
    pub fn list(&self, options: &crate::api::vcenter::consumption_domains::zone_associations::cluster::ListOptions) -> C::Output<crate::api::vcenter::consumption_domains::zone_associations::cluster::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/consumption-domains/zone-associations/cluster")
                .query("clusters", &options.clusters)
                .query("zones", &options.zones)
                .json(),
        )
    }
}

