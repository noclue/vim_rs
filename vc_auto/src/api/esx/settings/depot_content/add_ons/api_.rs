// Auto-generated API structs

/// The Esx.Settings.DepotContent.AddOns.Versions resource provides operations to get OEM add-on versions from the sync'ed and imported depots.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Versions<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Versions<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about a given OEM add-on version in the depot.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/depot-content/add-ons/{name}/versions/{version}`
    ///
    /// Operation ID: `Esx.Settings.DepotContent.AddOns.Versions_get`
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// Name of the OEM add-on
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.add_on`.
    ///
    /// ### version
    /// Version of the OEM add-on
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the given OEM add-on
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if OEM add-on with given version is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        name: &str,
        version: &str,
    ) -> C::Output<crate::api::esx::settings::depot_content::add_ons::versions::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/depot-content/add-ons/{name}/versions/{version}")
                .path(&name)
                .path(&version)
                .json(),
        )
    }
}

