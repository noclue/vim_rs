// Auto-generated API structs

/// The Esx.Settings.Clusters.Configuration.Reports.LastApplyResult resource provides operations to get the most recent available result of applying the configuration to all hosts within a cluster.
///
/// This resource was added in __vSphere API 8.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LastApplyResult<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LastApplyResult<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the most recent available result of applying the configuration document to all hosts within the cluster.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/configuration/reports/last-apply-result`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Reports.LastApplyResult_get`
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
    /// Most recent available result of applying the desired configuration to all hosts within the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller does not have the necessary privileges to perform the request.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or if there is no result associated with the cluster cluster
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::configuration::ApplyResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/configuration/reports/last-apply-result")
                .path(&cluster)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.Configuration.Reports.LastComplianceResult resource provides operations to get the last available check compliance result for the cluster.
///
/// This resource was added in __vSphere API 8.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LastComplianceResult<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LastComplianceResult<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This API provides results from the last completed Check Compliance operation on the cluster.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/configuration/reports/last-compliance-result`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Reports.LastComplianceResult_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no last compliance result was found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::configuration::ClusterCompliance> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/configuration/reports/last-compliance-result")
                .path(&cluster)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.Configuration.Reports.LastPrecheckResult resource provides operations to get the most recent available result of Precheck.
///
/// This resource was added in __vSphere API 8.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LastPrecheckResult<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LastPrecheckResult<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This API returns results from the last Precheck operation on the cluster.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/configuration/reports/last-precheck-result`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Reports.LastPrecheckResult_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Most recent available result of Precheck.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller does not have the necessary privileges to perform the request.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or if there is no result associated with the cluster cluster.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::configuration::ClusterPrecheckResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/configuration/reports/last-precheck-result")
                .path(&cluster)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.Configuration.Reports.RecentTasks resource provides operations to get the most recent configuration-related tasks.
///
/// This resource was added in __vSphere API 8.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct RecentTasks<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> RecentTasks<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This API returns the IDs of the configuration tasks most recently executed on this cluster.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/configuration/reports/recent-tasks`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Reports.RecentTasks_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// A structure containing the most recent executions of draft- related tasks.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller does not have the necessary privileges to perform the request.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::configuration::reports::recent_tasks::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/configuration/reports/recent-tasks")
                .path(&cluster)
                .json(),
        )
    }
}

