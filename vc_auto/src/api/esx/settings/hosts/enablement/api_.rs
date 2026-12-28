// Auto-generated API structs

/// The Esx.Settings.Hosts.Enablement.Software resource provides operations to control whether the host is managed with a single software specification.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Software<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Software<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Checks the possibility to manage the host with a single software specification.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `POST /api/esx/settings/hosts/{host}/enablement/software?action=check&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Enablement.Software_check$Task`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### body
    /// Check specification.
    ///
    /// If missing or `null`, all checks are performed.
    ///
    ///
    /// ## Returns:
    ///
    /// Result of the check.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** If the feature is already enabled for the given host.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn check_task(
        &self,
        host: &str,
        body: Option<&crate::api::esx::settings::hosts::enablement::software::CheckSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/hosts/{host}/enablement/software?action=check&vmw-task=true")
                .path(&host)
                .body(&body)
                .json(),
        )
    }

    /// Enables the feature which manages the host with a single software specification.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `PUT /api/esx/settings/hosts/{host}/enablement/software?vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Enablement.Software_enable$Task`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### body
    /// Enablement specification.
    ///
    /// If missing or `null`, all checks are performed.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** If the feature is already enabled for the given host.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system
    ///
    /// ***500 Vapi.Std.Errors.Error***: If feature enablement failed for the given host. The value of the data property of *Vapi.Std.Errors.Error* will be a schema that contains all the properties defined in *Esx.Settings.Hosts.Enablement.Software.CheckResult*.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn enable_task(
        &self,
        host: &str,
        body: Option<&crate::api::esx::settings::hosts::enablement::software::EnableSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/hosts/{host}/enablement/software?vmw-task=true")
                .path(&host)
                .body(&body)
                .json(),
        )
    }

    /// Returns whether the given standalone host is managed with a single software specification.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/enablement/software`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Enablement.Software_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// True if feature is enabled, false otherwise.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, host: &str) -> C::Output<crate::api::esx::settings::hosts::enablement::software::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/enablement/software")
                .path(&host)
                .json(),
        )
    }
}

