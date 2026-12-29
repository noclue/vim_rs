// Auto-generated API structs

/// The Esx.Settings.Clusters.Policies.Apply resource provides operations to configure the policies that will impact how the software and configuration specification documents are applied to an ESXi cluster.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Apply<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Apply<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the configured policy that has been set for the cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/policies/apply`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Policies.Apply_get`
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
    /// The configured policies that impact the apply operation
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
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::policies::apply::ConfiguredPolicySpec> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/policies/apply")
                .path(&cluster)
                .json(),
        )
    }

    /// This API will set the configured policy specification for the cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `PUT /api/esx/settings/clusters/{cluster}/policies/apply`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Policies.Apply_set`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster identifier.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// The policy that needs to be configured.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If invalid value is provided.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::policies::apply::ConfiguredPolicySpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/clusters/{cluster}/policies/apply")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Clusters.Policies.ConfigurationServicesPolicy resource provides operations to configure the policies that govern desired-state configuration management operations on an ESXi cluster.
///
/// This resource was added in __vSphere API 9.1.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ConfigurationServicesPolicy<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ConfigurationServicesPolicy<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the configuration services policy for the cluster. Any property or section that has not been explicitly configured is returned with its system default value.
    ///
    /// This operation was added in __vSphere API 9.1.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/policies/configuration-services-policy`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Policies.ConfigurationServicesPolicy_get`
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
    /// The configuration services policy for the cluster, with system defaults filled in for any unconfigured field or section.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If Vsphere Configuration Profiles (VCP) is not enabled on the cluster cluster.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::policies::configuration_services_policy::PolicyInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/policies/configuration-services-policy")
                .path(&cluster)
                .json(),
        )
    }

    /// Resets the configuration services policy for the cluster back to system default values, at the granularity of whole sections or individual fields within a section.
    ///
    /// This operation was added in __vSphere API 9.1.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/policies/configuration-services-policy?action=reset`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Policies.ConfigurationServicesPolicy_reset`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster identifier.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Specification of which sections and/or individual fields to reset. Callers must explicitly select *Esx.Settings.Clusters.Policies.ConfigurationServicesPolicy.ResetSpec.reset_all* (to reset everything), *Esx.Settings.Clusters.Policies.ConfigurationServicesPolicy.CommonPolicyResetField.ALL* (or the equivalent value of a future section's enumeration, to reset a whole section), or specific fields;
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If an invalid value is provided, including if *Esx.Settings.Clusters.Policies.ConfigurationServicesPolicy.ResetSpec.reset_all* is `true` while another field of spec is also set, or if any section of spec combines *Esx.Settings.Clusters.Policies.ConfigurationServicesPolicy.CommonPolicyResetField.ALL* with another value in the same set. If Vsphere Configuration Profiles (VCP) is not enabled on the cluster cluster.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn reset(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::policies::configuration_services_policy::ResetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/policies/configuration-services-policy?action=reset")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }

    /// Sets the configuration services policy for the cluster. This replaces the entire configuration services policy for the cluster; any property or section that is not explicitly provided as input is reset to its system default value.
    ///
    /// This operation was added in __vSphere API 9.1.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `PUT /api/esx/settings/clusters/{cluster}/policies/configuration-services-policy`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Policies.ConfigurationServicesPolicy_set`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster identifier.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// The configuration services policy specification to be configured. Any missing or `null` field or section is reset to its system default value.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If an invalid value is provided. If Vsphere Configuration Profiles (VCP) is not enabled on the cluster cluster.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::policies::configuration_services_policy::PolicySpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/clusters/{cluster}/policies/configuration-services-policy")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }
}

