// Auto-generated API structs

/// The Esx.Settings.Clusters.Software.Reports.HardwareCompatibility.Details resource provides operations to retrieve selected results from a previously initiated HCL compliance scan.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Details<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Details<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the HCL validation check detailed results.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.HardwareCompatibility.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.HardwareCompatibility.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/reports/hardware-compatibility/details`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Reports.HardwareCompatibility.Details_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// CheckResult HCL validation result.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or if desired software document is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some other unknown internal error. The accompanying error message will give more details about the failure and any possible resolution(s).
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::software::reports::CheckResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/reports/hardware-compatibility/details")
                .path(&cluster)
                .json(),
        )
    }
}

