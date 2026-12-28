// Auto-generated API structs

/// The Esx.Settings.Hosts.Software.Reports.ApplyImpact resource provides operations to get the impact of an apply operation on a standalone ESXi host.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ApplyImpact<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ApplyImpact<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns a summary of how a standalone ESXi host will be impacted during an apply operation. The impact is generated from the compliance information obtained from *GET /esx/settings/hosts/{host}/software/compliance*
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareRemediation.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/software/reports/apply-impact`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Reports.ApplyImpact_get`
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
    /// Summary of how hosts will be impacted during an apply operation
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
    pub fn get(&self, host: &str) -> C::Output<crate::api::esx::settings::hosts::software::reports::apply_impact::HostImpact> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/software/reports/apply-impact")
                .path(&host)
                .json(),
        )
    }
}

/// The Esx.Settings.Hosts.Software.Reports.LastApplyResult resource provides operations to get the most recent available result of applying the desired software document to a standalone ESXi host.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LastApplyResult<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LastApplyResult<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the most recent available result of applying the desired software document to the standalone ESXi host.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareRemediation.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/software/reports/last-apply-result`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Reports.LastApplyResult_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// the host identifier.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// Most recent available result of applying the desired software document to the standalone ESXi host.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no standalone host associated with host in the system or if there is no result associated with the host host
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, host: &str) -> C::Output<crate::api::esx::settings::hosts::software::reports::last_apply_result::ApplyResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/software/reports/last-apply-result")
                .path(&host)
                .json(),
        )
    }
}

/// The Esx.Settings.Hosts.Software.Reports.LastCheckResult resource provides operations to get the most recent available result of the checks that have been run on the standalone host before the application of the desired software document to the host.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LastCheckResult<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LastCheckResult<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the most recent available result of checks run on the standalone host before the application of the desired software document to the host.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareRemediation.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/software/reports/last-check-result`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Reports.LastCheckResult_get`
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
    /// Most recent available result of the checks run on the host.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no standalone host associated with host in the system or if there is no result associated with the host host.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, host: &str) -> C::Output<crate::api::esx::settings::hosts::software::reports::last_check_result::CheckResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/software/reports/last-check-result")
                .path(&host)
                .json(),
        )
    }
}

