// Auto-generated API structs

/// The SupportBundleComponents resource provides operations to get the supported support bundle components.
///
/// This resource was added in __vSphere API 7.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Components<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Components<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get list of components/manifests included in the support bundle. Manifests for a component specifies the files for a particular component that all needs to be collected as part of support bundle.
    ///
    /// This operation was added in __vSphere API 7.0.1.0__.
    ///
    /// `GET /api/appliance/support-bundle/components`
    ///
    /// Operation ID: `Appliance.SupportBundle.Components_get`
    ///
    /// ## Returns:
    ///
    /// A map of components with it's group. The keys in the map are group names and values in the map are a list of components in the group.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<::std::collections::BTreeMap<String, Vec<String>>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/support-bundle/components")
                .json(),
        )
    }
}

