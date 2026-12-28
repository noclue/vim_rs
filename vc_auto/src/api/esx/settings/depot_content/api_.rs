// Auto-generated API structs

/// The Esx.Settings.DepotContent.AddOns resource provides operations to get OEM add-ons from the sync'ed and imported depots.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct AddOns<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> AddOns<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns a list of currently available OEM add-ons in the depot.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/depot-content/add-ons`
    ///
    /// Operation ID: `Esx.Settings.DepotContent.AddOns_list`
    ///
    /// ## Returns:
    ///
    /// List of OEM add-ons in the depot.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(&self, options: &crate::api::esx::settings::depot_content::add_ons::ListOptions) -> C::Output<Vec<crate::api::esx::settings::depot_content::add_ons::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/depot-content/add-ons")
                .query("filter", &options.filter)
                .query("vendors", &options.vendors)
                .query("names", &options.names)
                .query("versions", &options.versions)
                .json(),
        )
    }
}

/// The Esx.Settings.DepotContent.BaseImages resource provides operations to get base images from the sync'ed and imported depots.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct BaseImages<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> BaseImages<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns a list of currently available base images in the depot.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/depot-content/base-images`
    ///
    /// Operation ID: `Esx.Settings.DepotContent.BaseImages_list`
    ///
    /// ## Returns:
    ///
    /// List of base images in the depot. These will be sorted by the version of the base image.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(&self, options: &crate::api::esx::settings::depot_content::base_images::ListOptions) -> C::Output<Vec<crate::api::esx::settings::depot_content::base_images::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/depot-content/base-images")
                .query("filter", &options.filter)
                .json(),
        )
    }
}

/// The Esx.Settings.DepotContent.Components resource provides operations to get Components from the sync'ed and imported depots.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Components<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Components<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns a list of currently available components in the depot.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/depot-content/components`
    ///
    /// Operation ID: `Esx.Settings.DepotContent.Components_list`
    ///
    /// ## Returns:
    ///
    /// List of components in the depot.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(&self, options: &crate::api::esx::settings::depot_content::components::ListOptions) -> C::Output<Vec<crate::api::esx::settings::depot_content::components::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/depot-content/components")
                .query("filter", &options.filter)
                .query("vendors", &options.vendors)
                .query("names", &options.names)
                .query("versions", &options.versions)
                .query("bundle_types", &options.bundle_types)
                .json(),
        )
    }
}

