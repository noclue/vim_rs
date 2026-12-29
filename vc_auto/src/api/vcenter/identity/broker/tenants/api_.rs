// Auto-generated API structs

/// The Vcenter.Identity.Broker.Tenants.AdminClient interface provides operations to read the token info of tenant admin client. The tenant client belongs to the pre-configured tenant(s), that were created at bootstrap of vcenter trustmanagement service. The tenant admin client tokens can be used to perform API invocations within a tenant entity.
///
/// This resource was added in __vSphere API 8.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct AdminClient<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> AdminClient<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the tenant admin client token info associated with pre-configured tenant(s) owned by vcenter trustmanagment service.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIdentityProviders.Manage`.
    ///
    /// `GET /api/vcenter/identity/broker/tenants/{tenant}/admin-client`
    ///
    /// Operation ID: `Vcenter.Identity.Broker.Tenants.AdminClient_get`
    ///
    /// ## Parameters:
    ///
    /// ### tenant
    /// The tenant name for which the admin client token needs to be returned.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.identity.broker.tenant`.
    ///
    ///
    /// ## Returns:
    ///
    /// *Vcenter.Identity.Broker.Tenants.TokenInfo* schema that contains a newly issued tenant admin client token.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if not authorized to invoke the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no tenant owned by vcenter trustmanagment service, with the input parameter found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any other error occurs.
    pub fn get(&self, tenant: &str) -> C::Output<crate::api::vcenter::identity::broker::tenants::TokenInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/identity/broker/tenants/{tenant}/admin-client")
                .path(&tenant)
                .json(),
        )
    }
}

/// The Vcenter.Identity.Broker.Tenants.OperatorClient interface provides operations to read the token info of operator client. The operator client belongs to the pre-configured HWS tenant, that was created at bootstrap/installation of broker. The operator client tokens can be used to call the tenant management APIs like create, get and delete of tenant entity.
///
/// This resource was added in __vSphere API 8.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct OperatorClient<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> OperatorClient<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Return the operator client token info in Broker. The operator client was created at bootstrap or installation of broker. This token can be used to manage tenant entity APIs.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIdentityProviders.Manage`.
    ///
    /// `GET /api/vcenter/identity/broker/tenants/operator-client`
    ///
    /// Operation ID: `Vcenter.Identity.Broker.Tenants.OperatorClient_get`
    ///
    /// ## Returns:
    ///
    /// *Vcenter.Identity.Broker.Tenants.TokenInfo* schema that contains a newly issued operator client token.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if not authorized to invoke the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no operator client details found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any other error occurs.
    pub fn get(&self) -> C::Output<crate::api::vcenter::identity::broker::tenants::TokenInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/identity/broker/tenants/operator-client")
                .json(),
        )
    }
}

