// Auto-generated API structs

/// The Vcenter.TrustedInfrastructure.Hosts.Hardware.Tpm interface provides operations to get available Trusted Platform Module (TPM) information on a host.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Tpm<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Tpm<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get the TPM details on a host.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `HostSystem` referenced by the parameter host requires `Host.Tpm.Read`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/hosts/{host}/hardware/tpm/{tpm}`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.Hosts.Hardware.Tpm_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### tpm
    /// the TPM identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.hosts.hardware.Tpm`.
    ///
    ///
    /// ## Returns:
    ///
    /// The TPM info.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if any argument is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the TPM is not found or host is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if too many requests are in progress.
    pub fn get(
        &self,
        host: &str,
        tpm: &str,
    ) -> C::Output<crate::api::vcenter::trusted_infrastructure::hosts::hardware::tpm::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/hosts/{host}/hardware/tpm/{tpm}")
                .path(&host)
                .path(&tpm)
                .json(),
        )
    }

    /// Return a list of configured TPMs on a host.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `HostSystem` referenced by the parameter host requires `Host.Tpm.Read`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/hosts/{host}/hardware/tpm`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.Hosts.Hardware.Tpm_list`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// A list of configured TPMs.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if any argument is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the host is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if too many requests are in progress.
    pub fn list(
        &self,
        host: &str,
        options: &crate::api::vcenter::trusted_infrastructure::hosts::hardware::tpm::ListOptions,
    ) -> C::Output<Vec<crate::api::vcenter::trusted_infrastructure::hosts::hardware::tpm::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/hosts/{host}/hardware/tpm")
                .path(&host)
                .query("filter", &options.filter)
                .query("major_versions", &options.major_versions)
                .json(),
        )
    }
}

