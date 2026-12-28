// Auto-generated API structs

/// The Vcenter.CryptoManager.Hosts.Kms.Providers resource provides operations to retrieve providers on a host.
///
/// This resource was added in __vSphere API 7.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Providers<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Providers<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get a provider on a host.
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `HostSystem` referenced by the parameter host requires `Cryptographer.ReadKeyServersInfo`.
    ///
    /// `GET /api/vcenter/crypto-manager/hosts/{host}/kms/providers/{provider}`
    ///
    /// Operation ID: `Vcenter.CryptoManager.Hosts.Kms.Providers_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Host identifier.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### provider
    /// Provider identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.crypto_manager.kms.provider`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information of the provider.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the host identifier is empty or the provider identifier is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the provider or the host is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn get(
        &self,
        host: &str,
        provider: &str,
    ) -> C::Output<crate::api::vcenter::crypto_manager::hosts::kms::providers::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/crypto-manager/hosts/{host}/kms/providers/{provider}")
                .path(&host)
                .path(&provider)
                .json(),
        )
    }

    /// List the available providers on a host.
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `HostSystem` referenced by the parameter host requires `Cryptographer.ReadKeyServersInfo`.
    ///
    /// `GET /api/vcenter/crypto-manager/hosts/{host}/kms/providers`
    ///
    /// Operation ID: `Vcenter.CryptoManager.Hosts.Kms.Providers_list`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Host identifier.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// Summary of providers.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the host identifier is empty or the FilterSpec is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the host is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn list(
        &self,
        host: &str,
        options: &crate::api::vcenter::crypto_manager::hosts::kms::providers::ListOptions,
    ) -> C::Output<Vec<crate::api::vcenter::crypto_manager::hosts::kms::providers::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/crypto-manager/hosts/{host}/kms/providers")
                .path(&host)
                .query("providers", &options.providers)
                .query("health", &options.health)
                .query("types", &options.types)
                .json(),
        )
    }
}

