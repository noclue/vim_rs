// Auto-generated operation options

/// Optional inputs of [`TrustAuthorityClusters::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// This property is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Identifies the cluster.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// cluster If missing or `null` return all Trust Authority Clusters.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `ClusterComputeResource`.
    pub cluster: Vec<String>,
    /// This property is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// The state of the *Vcenter.TrustedInfrastructure.TrustAuthorityClusters*.
    ///
    /// Possible values:
    ///   - `ENABLE`: The *Vcenter.TrustedInfrastructure.TrustAuthorityClusters* is enabled.
    ///   - `DISABLE`: The *Vcenter.TrustedInfrastructure.TrustAuthorityClusters* is disabled.
    ///
    ///
    /// For more information see: *Vcenter.TrustedInfrastructure.TrustAuthorityClusters.State*.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// state If missing or `null` return all Trust Authority Clusters.
    pub state: Vec<crate::api::vcenter::trusted_infrastructure::trust_authority_clusters::State>,
}

