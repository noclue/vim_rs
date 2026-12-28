// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vcenter trusted infrastructure. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Attestation resource contains information necessary to connect to the hosts running Attestation Service.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Attestation<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Attestation<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Returns the connection info about the Attestation Service running on the specified host.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadTrustedHosts`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trust-authority-hosts/{host}/attestation/`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Attestation_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// *Vcenter.Host* id.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Attestation.Info* instance which contains the information necessary to connect to the Attestation Service.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if host doesn't match to any Host.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if service's TLS certificate chain is not valid.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if connection to host failed.
    #[deprecated]
    pub fn get(&self, host: &str) -> C::Output<crate::api::vcenter::trusted_infrastructure::trust_authority_hosts::attestation::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trust-authority-hosts/{host}/attestation/")
                .path(&host)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Returns a list of the hosts running a Attestation Service matching the specified *Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Attestation.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadTrustedHosts`. 
    ///   -  The resource `HostSystem` referenced by the property *Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Attestation.FilterSpec.hosts* requires `System.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Attestation.FilterSpec.clusters* requires `System.View`.
    ///
    /// `POST /api/vcenter/trusted-infrastructure/trust-authority-hosts/attestation`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Attestation_list`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Return details about Attestation Services matching the filter.
    ///
    /// If missing or `null` return all registered Attestation Services.
    ///
    ///
    /// ## Returns:
    ///
    /// List of *Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Attestation.Summary* of Attestation Services.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the response data will exceed the message limit.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    #[deprecated]
    pub fn list(
        &self,
        body: Option<&crate::api::vcenter::trusted_infrastructure::trust_authority_hosts::attestation::FilterSpec>,
        options: &crate::api::vcenter::trusted_infrastructure::trust_authority_hosts::attestation::ListOptions,
    ) -> C::Output<Vec<crate::api::vcenter::trusted_infrastructure::trust_authority_hosts::attestation::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/trusted-infrastructure/trust-authority-hosts/attestation")
                .body(&body)
                .query("projection", &options.projection)
                .json(),
        )
    }
}

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vcenter trusted infrastructure. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Kms resource contains information necessary to connect to the hosts running Key Provider Service.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Kms<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Kms<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Returns the connection info about the Key Provider Service running on the specified host.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadTrustedHosts`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trust-authority-hosts/{host}/kms/`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Kms_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// *Vcenter.Host* id.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Kms.Info* instance which contains the information necessary to connect to the Key Provider Service.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if host doesn't match to any Host.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if service's TLS certificate chain is not valid.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if connection to host failed.
    #[deprecated]
    pub fn get(&self, host: &str) -> C::Output<crate::api::vcenter::trusted_infrastructure::trust_authority_hosts::kms::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trust-authority-hosts/{host}/kms/")
                .path(&host)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Returns a list of the hosts running a Key Provider Service matching the specified *Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Kms.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadTrustedHosts`. 
    ///   -  The resource `HostSystem` referenced by the property *Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Kms.FilterSpec.hosts* requires `System.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Kms.FilterSpec.clusters* requires `System.View`.
    ///
    /// `POST /api/vcenter/trusted-infrastructure/trust-authority-hosts/kms?action=query`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Kms_list`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Return details about Key Provider Services matching the filter.
    ///
    /// If missing or `null` return all registered Key Provider Services.
    ///
    ///
    /// ## Returns:
    ///
    /// List of *Vcenter.TrustedInfrastructure.TrustAuthorityHosts.Kms.Summary* of Key Provider Services.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the response data will exceed the message limit.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    #[deprecated]
    pub fn list(
        &self,
        body: Option<&crate::api::vcenter::trusted_infrastructure::trust_authority_hosts::kms::FilterSpec>,
        options: &crate::api::vcenter::trusted_infrastructure::trust_authority_hosts::kms::ListOptions,
    ) -> C::Output<Vec<crate::api::vcenter::trusted_infrastructure::trust_authority_hosts::kms::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/trusted-infrastructure/trust-authority-hosts/kms?action=query")
                .body(&body)
                .query("projection", &options.projection)
                .json(),
        )
    }
}

