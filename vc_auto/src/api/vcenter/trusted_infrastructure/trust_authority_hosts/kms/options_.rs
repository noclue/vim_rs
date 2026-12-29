// Auto-generated operation options

/// Optional inputs of [`Kms::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// The type of the returned summary - brief, normal, or full.
    ///
    /// Possible values:
    ///   - `FULL`: The full connection information, including certificates.
    ///   - `NORMAL`: A summary containing only the hostname, port, and the group which determines the Attestation Services this Key Provider Service can communicate with.
    ///   - `BRIEF`: A brief summary, containing only the hostname for the Key Provider Service.
    ///
    ///
    /// For more information see: *Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Kms.SummaryType*.
    ///
    /// If missing or `null` a normal projection will be used.
    pub projection: Option<crate::api::vcenter::trusted_infrastructure::trust_authority_hosts::kms::SummaryType>,
}

