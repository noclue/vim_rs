// Auto-generated operation options

/// Optional inputs of [`Tpm::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// a filter for the returned list.
    ///
    /// if missing or `null`, the behavior is equivalent to a *Vcenter.TrustedInfrastructure.Hosts.Hardware.Tpm.FilterSpec* with properties missing or `null`
    pub filter: Option<crate::api::vcenter::trusted_infrastructure::hosts::hardware::tpm::FilterSpec>,
    /// The TPM major version number.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// if missing or `null` or empty, the result will not be filtered by version number.
    pub major_versions: Vec<i64>,
}

