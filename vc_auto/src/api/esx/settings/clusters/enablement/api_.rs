// Auto-generated API structs

/// The Esx.Settings.Clusters.Enablement.Configuration resource provides operations to control whether the cluster is managed using desired configuration platform semantics.
///
/// This resource was added in __vSphere API 8.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Configuration<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Configuration<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns whether the given cluster is managed using a desired configuration platform.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/enablement/configuration`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Enablement.Configuration_get`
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
    /// Information about the feature enablement.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::enablement::configuration::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/enablement/configuration")
                .path(&cluster)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.Enablement.Software resource provides operations to control whether the cluster is managed with a single software specification.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Software<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Software<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Checks the possibility to manage the cluster with a single software specification.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/enablement/software?action=check&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Enablement.Software_check$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Check specification.
    ///
    /// If missing or `null`, all checks are performed.
    ///
    ///
    /// ## Returns:
    ///
    /// The result of the check operation
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: If the feature is already enabled for the given cluster.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn check_task(
        &self,
        cluster: &str,
        body: Option<&crate::api::esx::settings::clusters::enablement::software::CheckSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/enablement/software?action=check&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// Enables the feature which manages the cluster with a single software specification.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `PUT /api/esx/settings/clusters/{cluster}/enablement/software?vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Enablement.Software_enable$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Enablement specification.
    ///
    /// If missing or `null`, all checks are performed.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: If the feature is already enabled for the given cluster.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system
    ///
    /// ***500 Vapi.Std.Errors.Error***: If feature enablement failed for the given cluster. The value of the data property of *Vapi.Std.Errors.Error* will be a schema that contains all the properties defined in *Esx.Settings.Clusters.Enablement.Software.CheckResult*.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn enable_task(
        &self,
        cluster: &str,
        body: Option<&crate::api::esx::settings::clusters::enablement::software::EnableSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/clusters/{cluster}/enablement/software?vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// Returns whether the given cluster is managed with a single software specification.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/enablement/software`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Enablement.Software_get`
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
    /// Information about the feature enablement.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::enablement::software::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/enablement/software")
                .path(&cluster)
                .json(),
        )
    }
}

