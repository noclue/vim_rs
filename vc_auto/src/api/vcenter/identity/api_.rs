// Auto-generated API structs

/// The Vcenter.Identity.Providers interface provides operations to list, read and modify vCenter Server identity providers.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Providers<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Providers<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Create a vCenter Server identity provider.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIdentityProviders.Create` and `VcIdentityProviders.Manage`.
    ///
    /// `POST /api/vcenter/identity/providers`
    ///
    /// Operation ID: `Vcenter.Identity.Providers_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// the CreateSpec contains the information used to create the provider
    ///
    ///
    /// ## Returns:
    ///
    /// The identifier of the created identity provider.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.identity.Providers`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if invalid arguments are provided in createSpec.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** if provider exists for provider ID in given spec.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if authorization is not given to caller.
    pub fn create(
        &self,
        body: &crate::api::vcenter::identity::providers::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/identity/providers")
                .body(&body)
                .json(),
        )
    }

    /// Delete a vCenter Server identity provider.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIdentityProviders.Manage`.
    ///
    /// `DELETE /api/vcenter/identity/providers/{provider}`
    ///
    /// Operation ID: `Vcenter.Identity.Providers_delete`
    ///
    /// ## Parameters:
    ///
    /// ### provider
    /// the identifier of the provider to delete
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.identity.Providers`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if authorization is not given to caller.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no provider found with the given provider identifier.
    pub fn delete(&self, provider: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/identity/providers/{provider}")
                .path(&provider)
                .empty(),
        )
    }

    /// Retrieve detailed information of the specified identity provider.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIdentityProviders.Read` and `VcIdentityProviders.Manage`.
    ///
    /// `GET /api/vcenter/identity/providers/{provider}`
    ///
    /// Operation ID: `Vcenter.Identity.Providers_get`
    ///
    /// ## Parameters:
    ///
    /// ### provider
    /// the identifier of the provider
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.identity.Providers`.
    ///
    ///
    /// ## Returns:
    ///
    /// Detailed information of the specified identity provider.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if authorization is not given to caller.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no provider found with the given provider identifier.
    pub fn get(&self, provider: &str) -> C::Output<crate::api::vcenter::identity::providers::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/identity/providers/{provider}")
                .path(&provider)
                .json(),
        )
    }

    /// Retrieve all identity providers.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIdentityProviders.Read` and `VcIdentityProviders.Manage`.
    ///
    /// `GET /api/vcenter/identity/providers`
    ///
    /// Operation ID: `Vcenter.Identity.Providers_list`
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the identity providers.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if authorization is not given to caller.
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::identity::providers::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/identity/providers")
                .json(),
        )
    }

    /// Update a vCenter Server identity provider.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIdentityProviders.Manage`.
    ///
    /// `PATCH /api/vcenter/identity/providers/{provider}`
    ///
    /// Operation ID: `Vcenter.Identity.Providers_update`
    ///
    /// ## Parameters:
    ///
    /// ### provider
    /// the identifier of the provider to update
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.identity.Providers`.
    ///
    /// ### body
    /// the UpdateSpec contains the information used to update the provider
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if invalid arguments are provided in updateSpec.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if authorization is not given to caller.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no provider found with the given provider identifier.
    pub fn update(
        &self,
        provider: &str,
        body: &crate::api::vcenter::identity::providers::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/identity/providers/{provider}")
                .path(&provider)
                .body(&body)
                .empty(),
        )
    }
}

