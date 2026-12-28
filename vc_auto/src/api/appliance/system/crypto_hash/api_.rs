// Auto-generated API structs

/// The Appliance.System.CryptoHash.Options resource provides operations to retrieve available crypto hash modes
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Options<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Options<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get list of available options for hash mode and supported algorithms for each hash mode
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `GET /api/appliance/system/crypto-hash/options`
    ///
    /// Operation ID: `Appliance.System.CryptoHash.Options_list`
    ///
    /// ## Returns:
    ///
    /// list of available hash settings
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn list(&self) -> C::Output<crate::api::appliance::system::crypto_hash::options::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/system/crypto-hash/options")
                .json(),
        )
    }
}

