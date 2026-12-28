// Auto-generated API structs

/// The Esx.Hosts.Software resource provides operations to get and extract the current software specification applied to the host.
///
/// This resource was added in __vSphere API 7.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Software<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Software<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns details about the current software specification applied to the host.
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/software`
    ///
    /// Operation ID: `Esx.Hosts.Software_get`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// ConnectionSpec connection spec for the host.
    ///
    ///
    /// ## Returns:
    ///
    /// Info details about the current software specification applied to the host.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the ConnectionSpec.HostCredentials property of spec is invalid or the hash algorithm used to generate ConnectionSpec.HostCredentials#sslThumbPrint is not SHA-1 or SHA-256.
    ///
    /// ***Vapi.Std.Errors.UnverifiedPeer*** If the SSL certificate of the target node cannot be validated by comparing with the thumbprint provided in ConnectionSpec.HostCredentials#sslThumbPrint or the full certificate provided in ConnectionSpec.HostCredentials#sslCertificate. The value of the {@link UnverifiedPeer#data) {@term field} will be a {@term structure} that contains the {@term fields} defined in {@link com.vmware.esx.hosts.CertificateInfo}.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no ConnectionSpec.HostCredentials#hostName property associated with host id in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        body: &crate::api::esx::hosts::software::ConnectionSpec,
    ) -> C::Output<crate::api::esx::hosts::software::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/software")
                .body(&body)
                .json(),
        )
    }
}

