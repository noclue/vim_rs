// Auto-generated operation options

/// Optional inputs of [`CurrentPeerCertificates::list_task`].
#[derive(Debug, Default)]
pub struct ListTaskOptions {
    /// Filter spec.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Kms.Providers.CurrentPeerCertificates.FilterSpec* with all properties missing or `null`
    pub spec: Option<crate::api::vcenter::trusted_infrastructure::trust_authority_clusters::kms::providers::current_peer_certificates::FilterSpec>,
    /// This property is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Names that key server must have to match the filter (see *Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Kms.Providers.CurrentPeerCertificates.Summary.server_name*).
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null` or empty, key servers with any name match the filter.
    pub server_names: Vec<String>,
}

