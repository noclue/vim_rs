// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vcenter trusted infrastructure. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Tpm2.CaCertificates resource provides operations to manage Trusted Platform Module (TPM) CA certificates. 
///
///  Endorsement Keys are typically packaged in a certificate that is signed by a certificate authority (CA). This resource allows the CA certificate to be registered with the Attestation Service in order to validate TPM EK certificates when presented at attestation time.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct CaCertificates<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> CaCertificates<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Add a new TPM CA certificate on a cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ConfigureHostCertificates`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `POST /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/ca-certificates?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Tpm2.CaCertificates_create$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The id of the cluster on which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// The new CA certificate details.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if the certificate name exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the configuration is invalid or the cluster id is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster doesn't match to any cluster in the vCenter.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn create_task(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::trusted_infrastructure::trust_authority_clusters::attestation::tpm_2::ca_certificates::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/ca-certificates?vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Remove a TPM CA certificate on a cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ConfigureHostCertificates`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `DELETE /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/ca-certificates/{name}?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Tpm2.CaCertificates_delete$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The id of the cluster on which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### name
    /// The CA certificate name.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.trust_authority_clusters.attestation.tpm2.CaCertificate`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the name is invalid or cluster id is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the cluster doesn't match to any cluster in the vCenter or given name is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn delete_task(
        &self,
        cluster: &str,
        name: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/ca-certificates/{name}?vmw-task=true")
                .path(&cluster)
                .path(&name)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Get the TPM CA certificate details on a cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.RetrieveTPMHostCertificates`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/ca-certificates/{name}?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Tpm2.CaCertificates_get$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The id of the cluster on which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### name
    /// The CA certificate name.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.trust_authority_clusters.attestation.tpm2.CaCertificate`.
    ///
    ///
    /// ## Returns:
    ///
    /// CA certificate info.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the name is invalid or cluster id is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the CA certificate is not found or cluster doesn't match to any cluster in the vCenter.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn get_task(
        &self,
        cluster: &str,
        name: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/ca-certificates/{name}?vmw-task=true")
                .path(&cluster)
                .path(&name)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Return a list of configured TPM CA certificates on a cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.RetrieveTPMHostCertificates`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/ca-certificates?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Tpm2.CaCertificates_list$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The id of the cluster on which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// A list of configured TPM CA certificates.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if cluster id is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the cluster doesn't match to any cluster in the vCenter or given name is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn list_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/ca-certificates?vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }
}

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vcenter trusted infrastructure. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Tpm2.EndorsementKeys resource provides operations to manage Trusted Platform Module (TPM) Endorsement Keys (EK) on a cluster level.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct EndorsementKeys<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> EndorsementKeys<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Add a new TPM endorsement key on a cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ConfigureHostCertificates`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `POST /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/endorsement-keys?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Tpm2.EndorsementKeys_create$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The id of the cluster on which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// The configuration.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if the endorsement key name exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the configuration is invalid or cluster id is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster doesn't match to any cluster in the vCenter.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn create_task(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::trusted_infrastructure::trust_authority_clusters::attestation::tpm_2::endorsement_keys::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/endorsement-keys?vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Remove a TPM endorsement key on a cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ConfigureHostCertificates`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `DELETE /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/endorsement-keys/{name}?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Tpm2.EndorsementKeys_delete$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The id of the cluster on which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### name
    /// The endorsement key name.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.trust_authority_clusters.attestation.tpm2.EndorsementKey`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the name is invalid or cluster id is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the name is not found or cluster doesn't match to any cluster in the vCenter.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn delete_task(
        &self,
        cluster: &str,
        name: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/endorsement-keys/{name}?vmw-task=true")
                .path(&cluster)
                .path(&name)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Get the TPM endorsement key details on a cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.RetrieveTPMHostCertificates`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/endorsement-keys/{name}?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Tpm2.EndorsementKeys_get$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The id of the cluster on which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### name
    /// The endorsement key name.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.trust_authority_clusters.attestation.tpm2.EndorsementKey`.
    ///
    ///
    /// ## Returns:
    ///
    /// The endorsement key info.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the name is invalid or cluster id is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the endorsement key is not found or cluster doesn't match to any cluster in the vCenter.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn get_task(
        &self,
        cluster: &str,
        name: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/endorsement-keys/{name}?vmw-task=true")
                .path(&cluster)
                .path(&name)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Return a list of configured TPM endorsement keys in a cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.RetrieveTPMHostCertificates`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/endorsement-keys?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Tpm2.EndorsementKeys_list$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The id of the cluster on which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// A list of configured endorsement keys.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the cluster id is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the cluster is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn list_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/endorsement-keys?vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }
}

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vcenter trusted infrastructure. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Tpm2.Settings interface provides operations to get or update settings related to the TPM 2.0 attestation protocol behavior.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Settings<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Settings<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Return the TPM 2.0 protocol settings.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.RetrieveTPMHostCertificates`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/settings?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Tpm2.Settings_get$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The id of the cluster on which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// The settings.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the cluster id is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster doesn't match to any cluster in the vCenter.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn get_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/settings?vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Set the TPM 2.0 protocol settings.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ConfigureHostCertificates`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `PATCH /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/settings?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Tpm2.Settings_update$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The id of the cluster on which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// The settings.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the spec is invalid or cluster id is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster doesn't match to any cluster in the vCenter.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn update_task(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::trusted_infrastructure::trust_authority_clusters::attestation::tpm_2::settings::UpdateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/tpm2/settings?vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }
}

