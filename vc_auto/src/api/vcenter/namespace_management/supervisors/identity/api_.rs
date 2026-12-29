// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.Identity.Domains resource provides operations to configure an Identity domain on Supervisor that acts as an OIDC provider.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Domains<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Domains<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about an identity domain configured for a Supervisor.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/identity/domains/{domain}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Identity.Domains_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// identifier for the Supervisor for which the identity domain is being read.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### domain
    /// identifier for the supervisor identity domain that is being read.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.identity.domain`.
    ///
    ///
    /// ## Returns:
    ///
    /// An {#link Info} representing the requested supervisor identity domain.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the System.Read privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given identity domain or Supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        supervisor: &str,
        domain: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::identity::domains::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/identity/domains/{domain}")
                .path(&supervisor)
                .path(&domain)
                .json(),
        )
    }

    /// List the identity domains configured for a given Supervisor.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/identity/domains`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Identity.Domains_list`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// the Supervisor for which identity domains are being listed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// A list of {#link Summary} with details about the identity domains associated with a given Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the System.Read privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given Supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::identity::domains::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/identity/domains")
                .path(&supervisor)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.Identity.Providers resource provides operations to configure identity management on a Supervisor.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Providers<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Providers<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Create a new identity provider to be used with a Supervisor. Currently, only a single identity provider can be created.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{supervisor}/identity/providers`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Identity.Providers_create`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// the Supervisor for which the identity provider is being registered.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// the {#link CreateSpec} describing the identity provider to be registered.
    ///
    ///
    /// ## Returns:
    ///
    /// a unique identifier for the identity provider that was registered.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.namespace_management.identity.Provider`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the specified Supervisor does not exist, or if an identity provider is already configured.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the Namespaces.Manage privilege on the Supervisor.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::identity::providers::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{supervisor}/identity/providers")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }

    /// Remove an identity provider configured with a given Supervisor. This will result in users no longer being able to log in to either the Supervisor or any of its workload clusters with that identity provider.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `DELETE /api/vcenter/namespace-management/supervisors/{supervisor}/identity/providers/{provider}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Identity.Providers_delete`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// the identifier of the Supervisor which is associated with the identity provider being removed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### provider
    /// the identifier for the identity provider that is to be deleted.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.identity.Provider`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the Namespaces.Manage privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given identity provider or Supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(
        &self,
        supervisor: &str,
        provider: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespace-management/supervisors/{supervisor}/identity/providers/{provider}")
                .path(&supervisor)
                .path(&provider)
                .empty(),
        )
    }

    /// Returns information about an identity provider configured for a Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/identity/providers/{provider}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Identity.Providers_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// identifier for the Supervisor for which the identity provider is being read.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### provider
    /// identifier for the identity provider that is being read.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.identity.Provider`.
    ///
    ///
    /// ## Returns:
    ///
    /// An {#link Info} representing the requested identity provider.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the System.Read privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given identity provider or Supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        supervisor: &str,
        provider: &str,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::identity::providers::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/identity/providers/{provider}")
                .path(&supervisor)
                .path(&provider)
                .json(),
        )
    }

    /// List the identity providers configured for a given Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/identity/providers`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Identity.Providers_list`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// the Supervisor for which identity providers are being listed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// A list of {#link Summary} with details about the identity providers associated with a given Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the System.Read privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given Supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, supervisor: &str) -> C::Output<Vec<crate::api::vcenter::namespace_management::supervisors::identity::providers::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/identity/providers")
                .path(&supervisor)
                .json(),
        )
    }

    /// Update the entire configuration for an existing identity provider used with a Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `PUT /api/vcenter/namespace-management/supervisors/{supervisor}/identity/providers/{provider}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Identity.Providers_set`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// the identifier for the Supervisor associated with the identity provider to be updated.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### provider
    /// the identifier for the identity provider that is to be updated.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.identity.Provider`.
    ///
    /// ### body
    /// the {#link SetSpec} to be applied to the identity provider configuration.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the spec contains any errors.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the Namespaces.Manage privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given identity provider or Supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn set(
        &self,
        supervisor: &str,
        provider: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::identity::providers::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/namespace-management/supervisors/{supervisor}/identity/providers/{provider}")
                .path(&supervisor)
                .path(&provider)
                .body(&body)
                .empty(),
        )
    }

    /// Update an existing identity provider used with a Supervisor.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `PATCH /api/vcenter/namespace-management/supervisors/{supervisor}/identity/providers/{provider}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Identity.Providers_update`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// the identifier for the Supervisor associated with the identity provider to be updated.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### provider
    /// the identifier for the identity provider that is to be updated.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.identity.Provider`.
    ///
    /// ### body
    /// the {#UpdateSpec} to be applied to the identity provider configuration.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the spec contains any errors.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the Namespaces.Manage privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given identity provider or Supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        supervisor: &str,
        provider: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::identity::providers::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespace-management/supervisors/{supervisor}/identity/providers/{provider}")
                .path(&supervisor)
                .path(&provider)
                .body(&body)
                .empty(),
        )
    }
}

