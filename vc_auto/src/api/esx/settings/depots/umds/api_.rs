// Auto-generated API structs

/// The Esx.Settings.Depots.Umds.Content resource provides operations to manage the UMDS depot used during ESX lifecycle management.
///
/// This resource was added in __vSphere API 7.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Content<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Content<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gets the information of content about the UMDS depot.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/depots/umds/content`
    ///
    /// Operation ID: `Esx.Settings.Depots.Umds.Content_get`
    ///
    /// ## Returns:
    ///
    /// Information of content of the imported UMDS depot.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no UMDS depot configured in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self) -> C::Output<crate::api::esx::settings::depots::umds::content::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/depots/umds/content")
                .json(),
        )
    }
}

