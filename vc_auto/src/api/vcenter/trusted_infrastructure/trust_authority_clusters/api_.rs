// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vcenter trusted infrastructure. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.TrustedInfrastructure.TrustAuthorityClusters.ConsumerPrincipals resource configures the token policies and STS trust necessary for the workload vCenter to query the trusted services for their status.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ConsumerPrincipals<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ConsumerPrincipals<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Creates a profile with the specified connection information on all hosts from a Trust Authority Cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ManageAttestingSSO`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `POST /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/consumer-principals?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.ConsumerPrincipals_create$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The ID of the Trust Authority Cluster to configure.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// The CreateSpec specifying the connection information.
    ///
    ///
    /// ## Returns:
    ///
    /// a unique identifier of the profile
    ///
    /// The response will be an identifier for the resource type: `com.vmware.esx.authentication.clientprofile`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.AlreadyExists***: if a profile for the issuer already exists.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no such cluster.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn create_task(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::trusted_infrastructure::trust_authority_clusters::consumer_principals::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/consumer-principals?vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Removes the read-only policy configured on ESX for a specific principal.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ManageAttestingSSO`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `DELETE /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/consumer-principals/{profile}?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.ConsumerPrincipals_delete$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The ID of the Trust Authority Cluster to configure.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### profile
    /// The ID of the connection profile to modify.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.authentication.clientprofile`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no profile configured with that ID.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn delete_task(
        &self,
        cluster: &str,
        profile: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/consumer-principals/{profile}?vmw-task=true")
                .path(&cluster)
                .path(&profile)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Retrieve information for a specific profile.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadAttestingSSO`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/consumer-principals/{profile}?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.ConsumerPrincipals_get$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The ID of the Trust Authority Cluster on which the profile is configured.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### profile
    /// The ID of the profile.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.authentication.clientprofile`.
    ///
    ///
    /// ## Returns:
    ///
    /// information for a specific profile.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no profile configured with that ID.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn get_task(
        &self,
        cluster: &str,
        profile: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/consumer-principals/{profile}?vmw-task=true")
                .path(&cluster)
                .path(&profile)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Lists all policies configured on a specific cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadAttestingSSO`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `POST /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/consumer-principals?action=query&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.ConsumerPrincipals_list$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The ID of the Trust Authority Cluster on which the profile is configured.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// A FilterSpec specifying the profiles to be listed.
    ///
    /// If missing or `null` return all policies.
    ///
    ///
    /// ## Returns:
    ///
    /// the list of profiles matching the filter for that cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no profile configured with that ID.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn list_task(
        &self,
        cluster: &str,
        body: Option<&crate::api::vcenter::trusted_infrastructure::trust_authority_clusters::consumer_principals::FilterSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/consumer-principals?action=query&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }
}

