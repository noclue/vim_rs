// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.Certificates.KeySizes resource allows you to change the size of the signing key for Supervisor internal certificates.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct KeySizes<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> KeySizes<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get the list of supported key sizes that we can use to update, as well as the current signing key size for the internal certificates of the Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/certificates/key-sizes`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Certificates.KeySizes_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// list of supported key sizes and current key size used for Supervisor internal certificates for the given Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the Supervisor does not allow retrieving the key sizes.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege on the given Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::certificates::key_sizes::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/certificates/key-sizes")
                .path(&supervisor)
                .json(),
        )
    }

    /// Update the signing key size for Supervisor internal certificates.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/certificates/key-sizes`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Certificates.KeySizes_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Information about the Supervisor internal certificates signing key sizes. Specifying a supported key size generates new certificates with that key size.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the associated Supervisor is being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor does not support configuring the internal certificates signing key size. Updating key sizes is only supported on Supervisors with Kubernetes v1.31 or later.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor with the ID supervisor cannot be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::certificates::key_sizes::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/certificates/key-sizes")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }
}

/// Vcenter.NamespaceManagement.Supervisors.Certificates.SigningRequests interface provides operations to generate certificate signing requests.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SigningRequests<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SigningRequests<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Create creates a Certificate Signing Request. Certificate issued using this request can be used to update the corresponding certificate in the Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{supervisor}/certificates/signing-requests`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Certificates.SigningRequests_create`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier of the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Specification for the new Certificate Signing Request to be created.
    ///
    ///
    /// ## Returns:
    ///
    /// Certificate Signing Request in PEM format.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if spec contain any errors.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::certificates::signing_requests::CreateSpec,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::certificates::signing_requests::CreateResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{supervisor}/certificates/signing-requests")
                .path(&supervisor)
                .body(&body)
                .json(),
        )
    }
}

