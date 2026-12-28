// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vcenter trusted infrastructure. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Kms.Providers.ClientCertificate.Csr interface provides operations to create a certificate signing request(CSR).
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Csr<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Csr<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Generate a certificate signing request (CSR) for the client certificate. This overwrites any existing CSR. 
    ///
    ///  The CSR will allow the certificate to be signed by a third party. Once the CSR is signed, certificate may be added as a client certificate. 
    ///
    ///  Calling the API repeatedly will result in a generating a new CSR each time.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ManageKMSTrust`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `POST /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/kms/providers/{provider}/client-certificate/csr?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Kms.Providers.ClientCertificate.Csr_create$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### provider
    /// Identifier of the provider.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.trust_authority_clusters.kms.Provider`.
    ///
    ///
    /// ## Returns:
    ///
    /// The client CSR, PEM and host ID which issued it.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If cluster or provider id are empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the provider or cluster is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn create_task(
        &self,
        cluster: &str,
        provider: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/kms/providers/{provider}/client-certificate/csr?vmw-task=true")
                .path(&cluster)
                .path(&provider)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Get existing certificate signing request (CSR) for the client certificate. 
    ///
    ///  The CSR will allow the certificate to be signed by a third party. Once the CSR is signed, certificate may be added as a client certificate. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadKMSTrust`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/kms/providers/{provider}/client-certificate/csr?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Kms.Providers.ClientCertificate.Csr_get$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### provider
    /// Identifier of the provider.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.trust_authority_clusters.kms.Provider`.
    ///
    ///
    /// ## Returns:
    ///
    /// The client CSR, PEM and host ID which issued it.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If cluster or provider id are empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the provider or cluster is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn get_task(
        &self,
        cluster: &str,
        provider: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/kms/providers/{provider}/client-certificate/csr?vmw-task=true")
                .path(&cluster)
                .path(&provider)
                .json(),
        )
    }
}

