// Auto-generated API structs

/// The Esx.Settings.DepotContent.Components.Versions resource provides operations to get component versions from the sync'ed and imported depots.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Versions<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Versions<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about a given component version in the depot.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/depot-content/components/{name}/versions/{version}`
    ///
    /// Operation ID: `Esx.Settings.DepotContent.Components.Versions_get`
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// Name of the component
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    /// ### version
    /// Version of the component
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the given component
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if component with given version is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        name: &str,
        version: &str,
    ) -> C::Output<crate::api::esx::settings::depot_content::components::versions::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/depot-content/components/{name}/versions/{version}")
                .path(&name)
                .path(&version)
                .json(),
        )
    }
}

