// Auto-generated API structs

/// The Esx.Settings.Defaults.Clusters.Policies.Apply resource provides operations to configure the policies that will impact how the software and configuration specification documents are applied to ESXi clusters.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Apply<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Apply<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the configured policy that has been set.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/defaults/clusters/policies/apply`
    ///
    /// Operation ID: `Esx.Settings.Defaults.Clusters.Policies.Apply_get`
    ///
    /// ## Returns:
    ///
    /// The configured policies that impact the apply operation
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self) -> C::Output<crate::api::esx::settings::defaults::clusters::policies::apply::ConfiguredPolicySpec> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/defaults/clusters/policies/apply")
                .json(),
        )
    }

    /// This API will set the configured policy specification.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `PUT /api/esx/settings/defaults/clusters/policies/apply`
    ///
    /// Operation ID: `Esx.Settings.Defaults.Clusters.Policies.Apply_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The policy that needs to be configured.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If invalid value is provided.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        body: &crate::api::esx::settings::defaults::clusters::policies::apply::ConfiguredPolicySpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/defaults/clusters/policies/apply")
                .body(&body)
                .empty(),
        )
    }
}

