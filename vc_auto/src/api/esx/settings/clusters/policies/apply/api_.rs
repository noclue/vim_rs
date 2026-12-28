// Auto-generated API structs

/// The Esx.Settings.Clusters.Policies.Apply.Effective resource provides operations to manage the effective policies that will impact how the software and configuration specification documents are applied to an ESXi cluster.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Effective<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Effective<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the effective apply policy based on system defaults and what has been configured for the cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/policies/apply/effective`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Policies.Apply.Effective_get`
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
    /// The effective policies that impact the apply operation on this cluster.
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
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::policies::apply::effective::EffectivePolicySpec> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/policies/apply/effective")
                .path(&cluster)
                .json(),
        )
    }
}

