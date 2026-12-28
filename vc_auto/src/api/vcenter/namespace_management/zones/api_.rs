// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Zones.ClusterCompatibilities resource provides operations to check the compatibility of a vSphere Cluster against an existing vSphere Zone.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ClusterCompatibilities<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ClusterCompatibilities<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Check if a set of vSphere Cluster is eligible to be bound to a vSphere Zone. 
    ///
    /// Before adding vSphere Clusters to a vSphere Zone, use this operation to ensure the vSphere Clusters are compatible with the vSphere Zone.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the property *Vcenter.NamespaceManagement.Zones.ClusterCompatibilities.CreateSpec.clusters* requires `System.Read`.
    ///
    /// `POST /api/vcenter/namespace-management/zones/{zone}/cluster-compatibilities`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Zones.ClusterCompatibilities_create`
    ///
    /// ## Parameters:
    ///
    /// ### zone
    /// The identifier of the existing vSphere Zone.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    /// ### body
    /// The Vcenter.NamespaceManagement.Zones.ClusterCompatibilities.CreateSpec schema containing the identifiers of the vSphere Cluster Compute Resources to check for compatibility against zone.
    ///
    ///
    /// ## Returns:
    ///
    /// The result of the compatibility check.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege on the cluster.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if either the vSphere Cluster Compute Resource or the vSphere Zone does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: for any other error.
    pub fn create(
        &self,
        zone: &str,
        body: &crate::api::vcenter::namespace_management::zones::cluster_compatibilities::CreateSpec,
    ) -> C::Output<crate::api::vcenter::namespace_management::zones::cluster_compatibilities::CreateResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/zones/{zone}/cluster-compatibilities")
                .path(&zone)
                .body(&body)
                .json(),
        )
    }
}

