// Auto-generated API structs

/// The Esx.Settings.Hosts.Policies.Apply.Effective resource provides operations to manage the effective policies that will impact how the software and configuration specification documents are applied to an ESXi host.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Effective<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Effective<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the effective policy based on system defaults and what has been configured for the ESXi host.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/policies/apply/effective`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Policies.Apply.Effective_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// The host identifier.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// The effective policies that impact the apply operation
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, host: &str) -> C::Output<crate::api::esx::settings::hosts::policies::apply::effective::EffectivePolicySpec> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/policies/apply/effective")
                .path(&host)
                .json(),
        )
    }
}

