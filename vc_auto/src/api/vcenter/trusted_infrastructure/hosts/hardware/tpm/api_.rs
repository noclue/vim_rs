// Auto-generated API structs

/// The Vcenter.TrustedInfrastructure.Hosts.Hardware.Tpm.EndorsementKeys interface provides operations to get the Trusted Platform Module (TPM) Endorsement Key (EK) on a host.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct EndorsementKeys<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> EndorsementKeys<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get the TPM endorsement key details on a host. 
    ///
    ///  The information returned is derived from executing the TPM2_ReadPublic command on the endorsement key object handle. 
    ///
    ///  Trusted Platform Module Library Part 3: Commands, Family "2.0", Level 00 Revision 01.59, November 8, 2019, Section 12.4 TPM2_ReadPublic
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `HostSystem` referenced by the parameter host requires `Host.Tpm.Read`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/hosts/{host}/hardware/tpm/{tpm}/endorsement-keys/{key}`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.Hosts.Hardware.Tpm.EndorsementKeys_get`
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
    /// ### key
    /// the endorsement key identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.hosts.hardware.tpm.EndorsementKey`.
    ///
    ///
    /// ## Returns:
    ///
    /// The endorsement key info.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the arguments are invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the endorsement key, or the TPM device, or the host is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if too many requests are in progress.
    pub fn get(
        &self,
        host: &str,
        tpm: &str,
        key: &str,
    ) -> C::Output<crate::api::vcenter::trusted_infrastructure::hosts::hardware::tpm::endorsement_keys::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/hosts/{host}/hardware/tpm/{tpm}/endorsement-keys/{key}")
                .path(&host)
                .path(&tpm)
                .path(&key)
                .json(),
        )
    }

    /// Return a list of configured endorsement keys on a host.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `HostSystem` referenced by the parameter host requires `Host.Tpm.Read`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/hosts/{host}/hardware/tpm/{tpm}/endorsement-keys`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.Hosts.Hardware.Tpm.EndorsementKeys_list`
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
    /// A list of configured endorsement keys.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the arguments are invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the TPM device, or the host is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if too many requests are in progress.
    pub fn list(
        &self,
        host: &str,
        tpm: &str,
        options: &crate::api::vcenter::trusted_infrastructure::hosts::hardware::tpm::endorsement_keys::ListOptions,
    ) -> C::Output<Vec<crate::api::vcenter::trusted_infrastructure::hosts::hardware::tpm::endorsement_keys::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/hosts/{host}/hardware/tpm/{tpm}/endorsement-keys")
                .path(&host)
                .path(&tpm)
                .query("types", &options.types)
                .json(),
        )
    }

    /// Unseal a secret that is bound to an endorsement key. 
    ///
    ///  Provided with duplicate key data, load the key as a child of the specified endorsement key using the TPM2_Import command and then unseal the secret data using the TPM2_Unseal command. 
    ///
    ///  The duplicate key must include only outer wrapping; inner wrapping is not supported. The duplicate key cannot have a complex authorization policy (e.g. including command selection, locality, etc). Only PCR policy authorization is supported at this time. 
    ///
    ///  Trusted Platform Module Library Part 1: Architecture, Family "2.0", Level 00 Revision 01.59, November 8, 2019, Section 23.3 Duplication 
    ///
    ///  Trusted Platform Module Library Part 3: Commands, Family "2.0", Level 00 Revision 01.59, November 8, 2019, Section 13.3 TPM2_Import 
    ///
    ///  Trusted Platform Module Library Part 3: Commands, Family "2.0", Level 00 Revision 01.59, November 8, 2019, Section 12.7 TPM2_Unseal
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `HostSystem` referenced by the parameter host requires `Host.Tpm.Unseal`.
    ///
    /// `POST /api/vcenter/trusted-infrastructure/hosts/{host}/hardware/tpm/{tpm}/endorsement-keys/{key}?action=unseal`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.Hosts.Hardware.Tpm.EndorsementKeys_unseal`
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
    /// ### key
    /// the endorsement key identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.hosts.hardware.tpm.EndorsementKey`.
    ///
    /// ### body
    /// the unseal spec.
    ///
    ///
    /// ## Returns:
    ///
    /// The unsealed secret.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the arguments are invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the endorsement key or TPM is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if too many requests are in progress.
    pub fn unseal(
        &self,
        host: &str,
        tpm: &str,
        key: &str,
        body: &crate::api::vcenter::trusted_infrastructure::hosts::hardware::tpm::endorsement_keys::UnsealSpec,
    ) -> C::Output<crate::api::support_::Base64Bytes> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/trusted-infrastructure/hosts/{host}/hardware/tpm/{tpm}/endorsement-keys/{key}?action=unseal")
                .path(&host)
                .path(&tpm)
                .path(&key)
                .body(&body)
                .json(),
        )
    }
}

/// The Vcenter.TrustedInfrastructure.Hosts.Hardware.Tpm.EventLog interface provides operations to get the Trusted Platform Module (TPM) event log on a host.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct EventLog<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> EventLog<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the event log associated with the TPM device.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `HostSystem` referenced by the parameter host requires `Host.Tpm.Read`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/hosts/{host}/hardware/tpm/{tpm}/event-log`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.Hosts.Hardware.Tpm.EventLog_get`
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
    /// The event information.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the argument is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if event log is not found, or tpm is not found or host is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if too many requests are in progress.
    pub fn get(
        &self,
        host: &str,
        tpm: &str,
    ) -> C::Output<crate::api::vcenter::trusted_infrastructure::hosts::hardware::tpm::event_log::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/hosts/{host}/hardware/tpm/{tpm}/event-log")
                .path(&host)
                .path(&tpm)
                .json(),
        )
    }
}

