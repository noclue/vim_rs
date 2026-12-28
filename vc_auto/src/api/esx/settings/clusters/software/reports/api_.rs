// Auto-generated API structs

/// The Esx.Settings.Clusters.Software.Reports.ApplyImpact resource provides operations to get the impact of an apply operation on a cluster.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ApplyImpact<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ApplyImpact<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns a summary of how hosts within the cluster will be impacted during an apply operation. The impact is generated from the compliance information obtained from *GET /esx/settings/clusters/{cluster}/software/compliance*
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareRemediation.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/reports/apply-impact`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Reports.ApplyImpact_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster identifier.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Summary of how hosts will be impacted during an apply operation
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        cluster: &str,
        options: &crate::api::esx::settings::clusters::software::reports::apply_impact::GetOptions,
    ) -> C::Output<crate::api::esx::settings::clusters::software::reports::apply_impact::ClusterImpact> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/reports/apply-impact")
                .path(&cluster)
                .query("hosts", &options.hosts)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.Software.Reports.HardwareCompatibility resource provides operations to manage HCL Validation of a software specification of an ESX cluster.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct HardwareCompatibility<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> HardwareCompatibility<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Initiates a Cluster HCL Validation check for a given cluster. The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.HardwareCompatibility.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.HardwareCompatibility.Read`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/software/reports/hardware-compatibility?action=check&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Reports.HardwareCompatibility_check$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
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
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some other unknown internal error. The accompanying error message will give more details about the failure and any possible resolution(s).
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn check_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/software/reports/hardware-compatibility?action=check&vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }

    /// Returns the HCL validation check summary.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.HardwareCompatibility.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.HardwareCompatibility.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/reports/hardware-compatibility`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Reports.HardwareCompatibility_get`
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
    /// CheckSummary HCL validation summary.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some other unknown internal error. The accompanying error message will give more details about the failure and any possible resolution(s).
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::software::reports::hardware_compatibility::CheckSummary> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/reports/hardware-compatibility")
                .path(&cluster)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.Software.Reports.LastApplyResult resource provides operations to get the most recent available result of applying the desired software document to all hosts within a cluster.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LastApplyResult<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LastApplyResult<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the most recent available result of applying the desired software document to all hosts within the cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareRemediation.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/reports/last-apply-result`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Reports.LastApplyResult_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster identifier.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Most recent available result of applying the desired software document to all hosts within the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or if there is no result associated with the cluster cluster
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::software::reports::last_apply_result::ApplyResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/reports/last-apply-result")
                .path(&cluster)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.Software.Reports.LastCheckResult resource provides operations to get the most recent available result of the checks that have been run on a cluster before the application of the desired software document to all hosts within the cluster.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LastCheckResult<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LastCheckResult<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the most recent available result of checks run on the cluster before the application of the desired software document to all hosts within the cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareRemediation.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/reports/last-check-result`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Reports.LastCheckResult_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster identifier.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Most recent result available of the checks run on the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or if there is no result associated with the cluster cluster
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::software::reports::last_check_result::CheckResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/reports/last-check-result")
                .path(&cluster)
                .json(),
        )
    }
}

