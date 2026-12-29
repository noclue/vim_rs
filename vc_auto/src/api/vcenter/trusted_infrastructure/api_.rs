// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vcenter trusted infrastructure. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.TrustedInfrastructure.Principal resource contains information about the certificates which sign the tokens used by vCenter for authentication.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Principal<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Principal<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Returns information about the STS used by this vCenter instance.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadStsInfo`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/principal`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.Principal_get`
    ///
    /// ## Returns:
    ///
    /// *Vcenter.TrustedInfrastructure.Principal.Info* a summary containing the certificates used to sign tokens and the solution user used to retrieve them.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    #[deprecated]
    pub fn get(&self) -> C::Output<crate::api::vcenter::trusted_infrastructure::principal::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/principal")
                .json(),
        )
    }
}

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vcenter trusted infrastructure. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.TrustedInfrastructure.TrustAuthorityClusters resource manages all the Trust Authority Components on each Trust Authority Host in the cluster. The Vcenter.TrustedInfrastructure.TrustAuthorityClusters resource transforms a ClusterComputeResource into Trust Authority Cluster and vice versa.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct TrustAuthorityClusters<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> TrustAuthorityClusters<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Get the result of the last Update operation which matches the cluster id.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadTrustedHosts`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Cluster id.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Info* instance which contains information about the state of the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster doesn't match to any ClusterComputeResource.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    #[deprecated]
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::vcenter::trusted_infrastructure::trust_authority_clusters::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}")
                .path(&cluster)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Returns a list of clusters for this vCenter instance which matches the *Vcenter.TrustedInfrastructure.TrustAuthorityClusters.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadTrustedHosts`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Vcenter.TrustedInfrastructure.TrustAuthorityClusters.FilterSpec.cluster* requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trust-authority-clusters`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters_list`
    ///
    /// ## Returns:
    ///
    /// List of *Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Summary* for a *Vcenter.TrustedInfrastructure.TrustAuthorityClusters*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    #[deprecated]
    pub fn list(&self, options: &crate::api::vcenter::trusted_infrastructure::trust_authority_clusters::ListOptions) -> C::Output<Vec<crate::api::vcenter::trusted_infrastructure::trust_authority_clusters::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trust-authority-clusters")
                .query("cluster", &options.cluster)
                .query("state", &options.state)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Updates the state of a cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ManageTrustedHosts`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `TrustedAdmin.ManageTrustedHosts`.
    ///
    /// `PATCH /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters_update$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Cluster id.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// The specification for update of a cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if spec doesn't match to any cluster compute resource.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn update_task(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::trusted_infrastructure::trust_authority_clusters::UpdateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}?vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }
}

