// Auto-generated operation options

/// Optional inputs of [`BaseImages::list_task`].
#[derive(Debug, Default)]
pub struct ListTaskOptions {
    /// This property is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Search criteria by ESX base image version numbers.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// version if missing or `null` return all ESX version numbers.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.trusted_infrastructure.trust_authority_clusters.attestation.os.esx.BaseImage`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.trusted_infrastructure.trust_authority_clusters.attestation.os.esx.BaseImage`.
    pub version: Vec<String>,
    /// This property is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Search criteria by ESX base image version version numbers.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// displayName if missing or `null` return all ESX display version numbers.
    pub display_name: Vec<String>,
    /// This property is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Search criteria by health indicator.
    ///
    /// Possible values:
    ///   - `NONE`: No status available.
    ///   - `OK`: Each host in the cluster is in consistent state with the rest hosts in the cluster.
    ///   - `WARNING`: Attestation is functioning, however there is an issue that requires attention.
    ///   - `ERROR`: Not all hosts in the cluster are in consistent state.
    ///
    ///
    /// For more information see: *Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Os.Esx.BaseImages.Health*.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// health if missing or `null` return all health indicators.
    pub health: Vec<crate::api::vcenter::trusted_infrastructure::trust_authority_clusters::attestation::os::esx::base_images::Health>,
}

