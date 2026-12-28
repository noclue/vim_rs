// Auto-generated API structs

/// The Vcenter.CertificateManagement.Vcenter.SigningCertificate interface provides operations to view and manage vCenter signing certificates which are used to sign and verify tokens issued by vCenter token service. 
///
///  Versioning is the same as for the com.vmware.vcenter package. 
///
///  1.23 - vSphere 7.0 U3
///
/// This resource was added in __vSphere API 7.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SigningCertificate<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SigningCertificate<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Generates a certificate signing request and stage the corresponding private key on the appliance. The private key is not returned. Use *PATCH /vcenter/certificate-management/vcenter/signing-certificate* with the signed certificate chain to complete replacement; the private key is combined only inside the appliance.
    ///
    /// This operation was added in __vSphere API 9.1.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `CertificateManagement.Administer`.
    ///
    /// `POST /api/vcenter/certificate-management/vcenter/signing-certificate`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.SigningCertificate_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Subject and key parameters for the CSR.
    ///
    ///
    /// ## Returns:
    ///
    /// The CSR in PEM format.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If the specification is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If a CSR could not be created.
    pub fn create(
        &self,
        body: &crate::api::vcenter::certificate_management::vcenter::signing_certificate::CreateSpec,
    ) -> C::Output<crate::api::vcenter::certificate_management::vcenter::signing_certificate::CreateResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/certificate-management/vcenter/signing-certificate")
                .body(&body)
                .json(),
        )
    }

    /// Retrieve the signing certificate chains for validating vCenter-issued tokens.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/certificate-management/vcenter/signing-certificate`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.SigningCertificate_get`
    ///
    /// ## Returns:
    ///
    /// The active certificate chain and signing certificate chains for validating tokens.
    pub fn get(&self) -> C::Output<crate::api::vcenter::certificate_management::vcenter::signing_certificate::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/certificate-management/vcenter/signing-certificate")
                .json(),
        )
    }

    /// Refresh the vCenter signing certificate chain. The new signing certificate will be issued in accordance with vCenter CA policy and set as the active signing certificate for the vCenter token service. The certificate will immediately be used to sign tokens issued by vCenter token service. If a third-party/custom certificate has been configured as the signing certificate for compliance reasons, refresh may take vCenter out of compliance.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `CertificateManagement.Administer`.
    ///
    /// `POST /api/vcenter/certificate-management/vcenter/signing-certificate?action=refresh`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.SigningCertificate_refresh`
    ///
    /// ## Returns:
    ///
    /// The signing certificate chain created during the refresh.
    pub fn refresh(&self, options: &crate::api::vcenter::certificate_management::vcenter::signing_certificate::RefreshOptions) -> C::Output<crate::api::vcenter::certificate_management::X509CertChain> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/certificate-management/vcenter/signing-certificate?action=refresh")
                .field("force", &options.force)
                .json(),
        )
    }

    /// Set the active signing certificate for vCenter. The certificate will immediately be used to sign tokens issued by vCenter token service.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `CertificateManagement.Administer`.
    ///
    /// `PUT /api/vcenter/certificate-management/vcenter/signing-certificate`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.SigningCertificate_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Signing certificate chain and private key which the vCenter token service will actively use to sign tokens.
    pub fn set(
        &self,
        body: &crate::api::vcenter::certificate_management::vcenter::signing_certificate::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/certificate-management/vcenter/signing-certificate")
                .body(&body)
                .empty(),
        )
    }

    /// Updates the active STS signing certificate with an externally signed chain while using the private key staged for the most recent CSR created with *POST /vcenter/certificate-management/vcenter/signing-certificate*. The private key must not be provided in the request; if no staged key exists, the operation fails.
    ///
    /// This operation was added in __vSphere API 9.1.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `CertificateManagement.Administer`.
    ///
    /// `PATCH /api/vcenter/certificate-management/vcenter/signing-certificate`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.SigningCertificate_update`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Signed certificate chain to install. If `signing_cert_chain` is missing or `null`, the operation is a no-op.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If the certificate chain is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If no private key is staged from a previous CSR generation, or the staged key is missing in the key store.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If replacement fails.
    pub fn update(
        &self,
        body: &crate::api::vcenter::certificate_management::vcenter::signing_certificate::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/certificate-management/vcenter/signing-certificate")
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.CertificateManagement.Vcenter.Tls interface provides operations to replace Tls certificate.
///
/// This resource was added in __vSphere API 6.7.2__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Tls<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Tls<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the rhttpproxy TLS certificate.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/certificate-management/vcenter/tls`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.Tls_get`
    ///
    /// ## Returns:
    ///
    /// TLS certificate.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the rhttpproxy certificate is not present in VECS store.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if failed due to generic exception.
    pub fn get(&self) -> C::Output<crate::api::vcenter::certificate_management::vcenter::tls::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/certificate-management/vcenter/tls")
                .json(),
        )
    }

    /// Renews the TLS certificate for the given duration period. 
    ///
    /// After this operation completes, the services using the certificate will be restarted for the new certificate to take effect.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `CertificateManagement.Administer`.
    ///
    /// `POST /api/vcenter/certificate-management/vcenter/tls?action=renew`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.Tls_renew`
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Unsupported*** If the TLS certificate is not VMCA generated.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** If the duration period specified is invalid.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the system failed to renew the TLS certificate.
    pub fn renew(&self, options: &crate::api::vcenter::certificate_management::vcenter::tls::RenewOptions) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/certificate-management/vcenter/tls?action=renew")
                .field("duration", &options.duration)
                .empty(),
        )
    }

    /// Replace MACHINE SSL with VMCA signed one with the given Spec.The system will go for restart. 
    ///
    ///  After this operation completes, the services using the certificate will be restarted for the new certificate to take effect.
    ///
    /// This operation was added in __vSphere API 6.9.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `CertificateManagement.Administer`.
    ///
    /// `POST /api/vcenter/certificate-management/vcenter/tls?action=replace-vmca-signed`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.Tls_replaceVmcaSigned`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The information needed to generate VMCA signed Machine SSL
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If the Spec given is not complete or invalid
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the system failed to replace the machine ssl certificate
    pub fn replace_vmca_signed(
        &self,
        body: &crate::api::vcenter::certificate_management::vcenter::tls::ReplaceSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/certificate-management/vcenter/tls?action=replace-vmca-signed")
                .body(&body)
                .empty(),
        )
    }

    /// Replaces the rhttpproxy TLS certificate with the specified certificate. This operation can be used in three scenarios : 
    ///    1.  When the CSR is created and the private key is already stored, this operation can replace the certificate. The *Vcenter.CertificateManagement.Vcenter.Tls.Spec.cert* (but not *Vcenter.CertificateManagement.Vcenter.Tls.Spec.key* and *Vcenter.CertificateManagement.Vcenter.Tls.Spec.root_cert*) must be provided as input. 
    ///    2.  When the certificate is signed by a third party certificate authority/VMCA and the root certificate of the third party certificate authority/VMCA is already one of the trusted roots in the trust store, this operation can replace the certificate and private key. The *Vcenter.CertificateManagement.Vcenter.Tls.Spec.cert* and *Vcenter.CertificateManagement.Vcenter.Tls.Spec.key* (but not *Vcenter.CertificateManagement.Vcenter.Tls.Spec.root_cert*) must be provided as input. 
    ///    3.  When the certificate is signed by a third party certificate authority and the root certificate of the third party certificate authority is not one of the trusted roots in the trust store, this operation can replace the certificate, private key and root CA certificate. The *Vcenter.CertificateManagement.Vcenter.Tls.Spec.cert*,*Vcenter.CertificateManagement.Vcenter.Tls.Spec.key* and *Vcenter.CertificateManagement.Vcenter.Tls.Spec.root_cert* must be provided as input. 
    ///   After this operation completes, the services using the certificate will be restarted for the new certificate to take effect. 
    ///
    /// The above three scenarios are only supported from vsphere 7.0 onwards.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `CertificateManagement.Administer`.
    ///
    /// `PUT /api/vcenter/certificate-management/vcenter/tls`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.Tls_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The information needed to replace the TLS certificate.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.AlreadyExists***: If the specified certificate thumbprint is the same as the existing TLS certificate thumbprint.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the private key is not present in the VECS store.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the system failed to replace the TLS certificate.
    pub fn set(
        &self,
        body: &crate::api::vcenter::certificate_management::vcenter::tls::Spec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/certificate-management/vcenter/tls")
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.CertificateManagement.Vcenter.TlsCsr interface provides operations to generate certificate signing request.
///
/// This resource was added in __vSphere API 6.7.2__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct TlsCsr<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> TlsCsr<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Generates a CSR with the given Spec.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `CertificateManagement.Manage` and `CertificateManagement.Administer`.
    ///
    /// `POST /api/vcenter/certificate-management/vcenter/tls-csr`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.TlsCsr_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The information needed to create a CSR.
    ///
    ///
    /// ## Returns:
    ///
    /// A Certificate Signing Request.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: If CSR could not be created for given spec for a generic error.
    pub fn create(
        &self,
        body: &crate::api::vcenter::certificate_management::vcenter::tls_csr::Spec,
    ) -> C::Output<crate::api::vcenter::certificate_management::vcenter::tls_csr::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/certificate-management/vcenter/tls-csr")
                .body(&body)
                .json(),
        )
    }
}

/// The Vcenter.CertificateManagement.Vcenter.TrustedRootChains interface provides operations to create, modify, delete and read trusted root certificate chains.
///
/// This resource was added in __vSphere API 6.7.2__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct TrustedRootChains<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> TrustedRootChains<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a new trusted root certificate chain from the CreateSpec.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `CertificateManagement.Manage` and `CertificateManagement.Administer`.
    ///
    /// `POST /api/vcenter/certificate-management/vcenter/trusted-root-chains`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.TrustedRootChains_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The information needed to create a trusted root certificate chain.
    ///
    ///
    /// ## Returns:
    ///
    /// The unique identifier for the new trusted root chain.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.AlreadyExists***: if a trusted root certificate chain exists with id in given spec.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if authorization is not given to caller.
    pub fn create(
        &self,
        body: &crate::api::vcenter::certificate_management::vcenter::trusted_root_chains::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/certificate-management/vcenter/trusted-root-chains")
                .body(&body)
                .json(),
        )
    }

    /// Deletes trusted root certificate chain for a given identifier.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `CertificateManagement.Manage` and `CertificateManagement.Administer`.
    ///
    /// `DELETE /api/vcenter/certificate-management/vcenter/trusted-root-chains/{chain}`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.TrustedRootChains_delete`
    ///
    /// ## Parameters:
    ///
    /// ### chain
    /// Unique identifier for a trusted root cert chain.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if authorization is not given to caller.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a trusted root certificate chain does not exist for given id.
    pub fn delete(&self, chain: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/certificate-management/vcenter/trusted-root-chains/{chain}")
                .path(&chain)
                .empty(),
        )
    }

    /// Retrieve a trusted root certificate chain for a given identifier.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/certificate-management/vcenter/trusted-root-chains/{chain}`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.TrustedRootChains_get`
    ///
    /// ## Parameters:
    ///
    /// ### chain
    /// Unique identifier for a trusted root cert chain.
    ///
    ///
    /// ## Returns:
    ///
    /// TrustedRootChain.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if authorization is not given to caller.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a trusted root certificate chain does not exist for given id.
    pub fn get(&self, chain: &str) -> C::Output<crate::api::vcenter::certificate_management::vcenter::trusted_root_chains::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/certificate-management/vcenter/trusted-root-chains/{chain}")
                .path(&chain)
                .json(),
        )
    }

    /// Returns summary information for each trusted root certificate chain.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/certificate-management/vcenter/trusted-root-chains`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.TrustedRootChains_list`
    ///
    /// ## Returns:
    ///
    /// List of trusted root certificate chains summaries.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if authorization is not given to caller.
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::certificate_management::vcenter::trusted_root_chains::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/certificate-management/vcenter/trusted-root-chains")
                .json(),
        )
    }
}

/// The Vcenter.CertificateManagement.Vcenter.VmcaRoot interface provides operations to replace VMware Certificate Authority (VMCA) root certificate.
///
/// This resource was added in __vSphere API 6.9.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct VmcaRoot<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> VmcaRoot<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Replace Root Certificate with VMCA signed one using the given Spec. 
    ///
    /// After this operation completes, the services using the certificate will be restarted for the new certificate to take effect.
    ///
    /// This operation was added in __vSphere API 6.9.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `CertificateManagement.Administer`.
    ///
    /// `POST /api/vcenter/certificate-management/vcenter/vmca-root`
    ///
    /// Operation ID: `Vcenter.CertificateManagement.Vcenter.VmcaRoot_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The information needed to generate VMCA signed Root Certificate.
    ///
    /// Default values will be set for all null parameters.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the operation is executed on a platform where it is not supported.
    ///
    /// This error was added in __vSphere API 8.0.2.0__.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the system failed to renew the TLS certificate.
    pub fn create(
        &self,
        body: Option<&crate::api::vcenter::certificate_management::vcenter::vmca_root::CreateSpec>,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/certificate-management/vcenter/vmca-root")
                .body(&body)
                .empty(),
        )
    }
}

