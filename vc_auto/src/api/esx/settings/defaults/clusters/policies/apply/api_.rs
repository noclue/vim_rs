// Auto-generated API structs

/// The Esx.Settings.Defaults.Clusters.Policies.Apply.Effective resource provides operations to manage the effective policies that will impact how the software and configuration specification documents are applied to ESXi clusters.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Effective<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Effective<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the effective apply policy based on system defaults and what has been configured.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/defaults/clusters/policies/apply/effective`
    ///
    /// Operation ID: `Esx.Settings.Defaults.Clusters.Policies.Apply.Effective_get`
    ///
    /// ## Returns:
    ///
    /// The effective policies that impact the apply operation
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self) -> C::Output<crate::api::esx::settings::defaults::clusters::policies::apply::effective::EffectivePolicySpec> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/defaults/clusters/policies/apply/effective")
                .json(),
        )
    }
}

