// Auto-generated API structs

/// The Esx.Settings.Depots.Online.Content resource provides operations to manage online software depots used during ESX lifecycle management.
///
/// This resource was added in __vSphere API 7.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Content<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Content<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gets the information of content of an imported online software depot.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/depots/online/{depot}/content`
    ///
    /// Operation ID: `Esx.Settings.Depots.Online.Content_get`
    ///
    /// ## Parameters:
    ///
    /// ### depot
    /// Identifier for the depot.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.depots.online`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information of content of the imported online software depot.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no depot with given identifier depot in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, depot: &str) -> C::Output<crate::api::esx::settings::depots::online::content::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/depots/online/{depot}/content")
                .path(&depot)
                .json(),
        )
    }
}

