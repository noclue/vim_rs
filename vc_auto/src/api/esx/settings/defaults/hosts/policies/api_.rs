// Auto-generated API structs

/// The Esx.Settings.Defaults.Hosts.Policies.Apply resource provides operations to configure the policies that will impact how the software and configuration specification documents are applied to ESXi hosts.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Apply<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Apply<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the configured policy that has been set.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/defaults/hosts/policies/apply`
    ///
    /// Operation ID: `Esx.Settings.Defaults.Hosts.Policies.Apply_get`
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
    pub fn get(&self) -> C::Output<crate::api::esx::settings::defaults::hosts::policies::apply::ConfiguredPolicySpec> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/defaults/hosts/policies/apply")
                .json(),
        )
    }

    /// This API will set the configured policy.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `PUT /api/esx/settings/defaults/hosts/policies/apply`
    ///
    /// Operation ID: `Esx.Settings.Defaults.Hosts.Policies.Apply_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The policy specification.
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
        body: &crate::api::esx::settings::defaults::hosts::policies::apply::ConfiguredPolicySpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/defaults/hosts/policies/apply")
                .body(&body)
                .empty(),
        )
    }
}

