// Auto-generated operation options

/// Optional inputs of [`EndorsementKeys::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Type of the endorsement key.
    ///
    /// Possible values:
    ///   - `RSA_2048`: The RSA 2048 bit key.
    ///   - `ECC_NIST_P_256`: The ECC NISTP-256 bit key.
    ///
    ///
    /// For more information see: *Vcenter.TrustedInfrastructure.Hosts.Hardware.Tpm.EndorsementKeys.Type*.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// if missing or `null` or empty, the result will not be filtered by types.
    pub types: Vec<crate::api::vcenter::trusted_infrastructure::hosts::hardware::tpm::endorsement_keys::Type>,
}

