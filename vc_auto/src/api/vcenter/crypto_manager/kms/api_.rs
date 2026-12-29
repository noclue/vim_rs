// Auto-generated API structs

/// The Vcenter.CryptoManager.Kms.Providers resource provides operations to create, retrieve, update, delete, export and import native key providers, not including other types of key providers now.
///
/// This resource was added in __vSphere API 7.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Providers<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Providers<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Add a new provider.
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Cryptographer.ManageKeyServers`.
    ///
    /// `POST /api/vcenter/crypto-manager/kms/providers`
    ///
    /// Operation ID: `Vcenter.CryptoManager.Kms.Providers_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Provider information.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a provider with the same identifier already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the spec is invalid.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if creating a provider of the type is not supported.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn create(
        &self,
        body: &crate::api::vcenter::crypto_manager::kms::providers::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/crypto-manager/kms/providers")
                .body(&body)
                .empty(),
        )
    }

    /// Remove a provider.
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Cryptographer.ManageKeyServers`.
    ///
    /// `DELETE /api/vcenter/crypto-manager/kms/providers/{provider}`
    ///
    /// Operation ID: `Vcenter.CryptoManager.Kms.Providers_delete`
    ///
    /// ## Parameters:
    ///
    /// ### provider
    /// Identifier of the provider.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.crypto_manager.kms.provider`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the provider identifier is empty.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the provider's type does not allow deletion.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the provider is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn delete(&self, provider: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/crypto-manager/kms/providers/{provider}")
                .path(&provider)
                .empty(),
        )
    }

    /// Export provider configuration.
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Cryptographer.ManageKeyServers`.
    ///
    /// `POST /api/vcenter/crypto-manager/kms/providers?action=export`
    ///
    /// Operation ID: `Vcenter.CryptoManager.Kms.Providers_export`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// ExportSpec needed to export a provider.
    ///
    ///
    /// ## Returns:
    ///
    /// ExportResult.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the provider identifier is empty.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the provider's type does not allow export.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the provider with the identifier is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn export(
        &self,
        body: &crate::api::vcenter::crypto_manager::kms::providers::ExportSpec,
    ) -> C::Output<crate::api::vcenter::crypto_manager::kms::providers::ExportResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/crypto-manager/kms/providers?action=export")
                .body(&body)
                .json(),
        )
    }

    /// Return information about a provider.
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Cryptographer.ReadKeyServersInfo`.
    ///
    /// `GET /api/vcenter/crypto-manager/kms/providers/{provider}`
    ///
    /// Operation ID: `Vcenter.CryptoManager.Kms.Providers_get`
    ///
    /// ## Parameters:
    ///
    /// ### provider
    /// Identifier of the provider.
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
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the provider identifier is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the provider is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn get(&self, provider: &str) -> C::Output<crate::api::vcenter::crypto_manager::kms::providers::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/crypto-manager/kms/providers/{provider}")
                .path(&provider)
                .json(),
        )
    }

    /// Import provider configuration.
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Cryptographer.ManageKeyServers`.
    ///
    /// `POST /api/vcenter/crypto-manager/kms/providers?action=import`
    ///
    /// Operation ID: `Vcenter.CryptoManager.Kms.Providers_importProvider`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// ImportSpec needed to import a provider.
    ///
    ///
    /// ## Returns:
    ///
    /// importResult ImportResult.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a provider with the same identifier already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the config or the password is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn import_provider(
        &self,
        body: &crate::api::vcenter::crypto_manager::kms::providers::ImportSpec,
    ) -> C::Output<crate::api::vcenter::crypto_manager::kms::providers::ImportResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/crypto-manager/kms/providers?action=import")
                .body(&body)
                .json(),
        )
    }

    /// Return a list of providers. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Cryptographer.ReadKeyServersInfo`.
    ///
    /// `GET /api/vcenter/crypto-manager/kms/providers`
    ///
    /// Operation ID: `Vcenter.CryptoManager.Kms.Providers_list`
    ///
    /// ## Returns:
    ///
    /// Summary of providers.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the spec is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn list(&self, options: &crate::api::vcenter::crypto_manager::kms::providers::ListOptions) -> C::Output<Vec<crate::api::vcenter::crypto_manager::kms::providers::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/crypto-manager/kms/providers")
                .query("providers", &options.providers)
                .query("health", &options.health)
                .json(),
        )
    }

    /// Update an existing provider.
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Cryptographer.ManageKeyServers`.
    ///
    /// `PATCH /api/vcenter/crypto-manager/kms/providers/{provider}`
    ///
    /// Operation ID: `Vcenter.CryptoManager.Kms.Providers_update`
    ///
    /// ## Parameters:
    ///
    /// ### provider
    /// Identifier of the provider.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.crypto_manager.kms.provider`.
    ///
    /// ### body
    /// Provider information.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the spec is invalid.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the provider's type does not allow updates.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the provider is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn update(
        &self,
        provider: &str,
        body: &crate::api::vcenter::crypto_manager::kms::providers::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/crypto-manager/kms/providers/{provider}")
                .path(&provider)
                .body(&body)
                .empty(),
        )
    }
}

