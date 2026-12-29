// Auto-generated operation options

/// Optional inputs of [`Providers::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Provider identifiers.
    ///
    /// This property was added in __vSphere API 7.0.2.0__.
    ///
    /// If missing or `null` or empty, the result will not be filtered by provider identifier.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.crypto_manager.kms.provider`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.crypto_manager.kms.provider`.
    pub providers: Vec<String>,
    /// Provider health status.
    ///
    /// Possible values:
    ///   - `NONE`: No health status is available.
    ///   - `OK`: Operating normally.
    ///   - `WARNING`: Operating normally, but there is an issue that requires attention.
    ///   - `ERROR`: There is a critical issue that requires attention.
    ///
    ///
    /// For more information see: *Vcenter.CryptoManager.Hosts.Kms.Providers.Health*.
    ///
    /// This property was added in __vSphere API 7.0.2.0__.
    ///
    /// If missing or `null` or empty, the result will not be filtered by provider health status.
    pub health: Vec<crate::api::vcenter::crypto_manager::hosts::kms::providers::Health>,
    /// Provider types.
    ///
    /// Possible values:
    ///   - `NATIVE`: Native provider
    ///   - `TRUST_AUTHORITY`: Trust Authority provider
    ///
    ///
    /// For more information see: *Vcenter.CryptoManager.Hosts.Kms.Providers.Type*.
    ///
    /// This property was added in __vSphere API 7.0.2.0__.
    ///
    /// If missing or `null` or empty, the result will not be filtered by provider type.
    pub types: Vec<crate::api::vcenter::crypto_manager::hosts::kms::providers::Type>,
}

