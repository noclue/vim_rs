// Auto-generated API structs

/// This resource provides operations to list available releases for generating compatibility report for a specific ESXi host.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct CompatibilityReleases<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> CompatibilityReleases<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Lists the locally available ESXi releases for a given host that can be used to generate a compatibility report. Each host has its own list of supported releases depending on its current release.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.HardwareCompatibility.Read`.
    ///
    /// `GET /api/esx/hcl/hosts/{host}/compatibility-releases`
    ///
    /// Operation ID: `Esx.Hcl.Hosts.CompatibilityReleases_list`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Contains the MoID identifying the ESXi host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// Available releases for compatibility for a specified host.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if there is no compatibility data on the vCenter executing the operation.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the provided host is not supported.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no host with the given MoID can be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InternalServerError*** If there is some internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the vCenter this API is executed on is not part of the Customer Experience Improvement Program (CEIP).
    ///
    /// ***Vapi.Std.Errors.Error*** If there is some unknown error. The accompanying error message will give more details about the failure.
    pub fn list(&self, host: &str) -> C::Output<crate::api::esx::hcl::hosts::compatibility_releases::EsxiCompatibilityReleases> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/hcl/hosts/{host}/compatibility-releases")
                .path(&host)
                .json(),
        )
    }
}

/// This resource provides operations to generate hardware compatibility report for a given ESXi host against a specific ESXi release.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct CompatibilityReport<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> CompatibilityReport<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Generates hardware compatibility report for a specified ESXi host against specific ESXi release.
    ///
    ///  The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.HardwareCompatibility.Read`.
    ///
    /// `POST /api/esx/hcl/hosts/{host}/compatibility-report?vmw-task=true`
    ///
    /// Operation ID: `Esx.Hcl.Hosts.CompatibilityReport_create$Task`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Contains the MoID identifying the ESXi host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### body
    /// Specifies the input parameters for generating compatibility report.
    ///
    /// If missing or `null` host compatibility will be checked against the current release of the ESXi.
    ///
    ///
    /// ## Returns:
    ///
    /// Esx.Hcl.Hosts.CompatibilityReport.Result schema that contains the requested report and the identifier of the report.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Unsupported*** if the provided host is not supported.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if there is no compatibility data on the vCenter executing the operation.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no host with the given MoID can be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceInaccessible*** if the vCenter this API is executed on is not part of the Customer Experience Improvement Program (CEIP).
    ///
    /// ***Vapi.Std.Errors.Error*** If there is some unknown error. The accompanying error message will give more details about the failure.
    pub fn create_task(
        &self,
        host: &str,
        body: Option<&crate::api::esx::hcl::hosts::compatibility_report::Spec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/hcl/hosts/{host}/compatibility-report?vmw-task=true")
                .path(&host)
                .body(&body)
                .json(),
        )
    }

    /// Returns the last generated hardware compatibility report for the given host.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.HardwareCompatibility.Read`.
    ///
    /// `GET /api/esx/hcl/hosts/{host}/compatibility-report`
    ///
    /// Operation ID: `Esx.Hcl.Hosts.CompatibilityReport_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no report generated for the given host. This operation does not check if the host id is valid or it exists.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceInaccessible*** if the vCenter this API is executed on is not part of the Customer Experience Improvement Program (CEIP).
    ///
    /// ***Vapi.Std.Errors.Error*** If there is some unknown error. The accompanying error message will give more details about the failure.
    pub fn get(&self, host: &str) -> C::Output<crate::api::esx::hcl::hosts::compatibility_report::Result> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/hcl/hosts/{host}/compatibility-report")
                .path(&host)
                .json(),
        )
    }
}

