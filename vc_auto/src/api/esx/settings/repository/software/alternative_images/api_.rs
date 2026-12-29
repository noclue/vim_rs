// Auto-generated API structs

/// The Esx.Settings.Repository.Software.AlternativeImages.EffectiveComponents resource provides operations to get effective list of components.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct EffectiveComponents<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> EffectiveComponents<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the components that comprise the desired software state.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/repository/software/{softwareSpec}/alternative-images/{image}/effective-components`
    ///
    /// Operation ID: `Esx.Settings.Repository.Software.AlternativeImages.EffectiveComponents_list`
    ///
    /// ## Parameters:
    ///
    /// ### software_spec
    /// The identifier of the software specification in the repository.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.repository.software_spec`.
    ///
    /// ### image
    /// Identifier of the alternative image.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.image`.
    ///
    ///
    /// ## Returns:
    ///
    /// Map of effective components keyed by their identifier.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no software specification associated with softwareSpec in the repository.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(
        &self,
        software_spec: &str,
        image: &str,
        options: &crate::api::esx::settings::repository::software::alternative_images::effective_components::ListOptions,
    ) -> C::Output<::std::collections::BTreeMap<String, crate::api::esx::settings::EffectiveComponentInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/repository/software/{softwareSpec}/alternative-images/{image}/effective-components")
                .path(&software_spec)
                .path(&image)
                .query("spec", &options.spec)
                .json(),
        )
    }
}

