// Auto-generated API structs

/// The Appliance.LocalAccounts.Policy resource provides operations to manage local user accounts
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Policy<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Policy<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get the global password policy.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/local-accounts/global-policy`
    ///
    /// Operation ID: `Appliance.LocalAccounts.Policy_get`
    ///
    /// ## Returns:
    ///
    /// Global password policy
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::local_accounts::policy::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/local-accounts/global-policy")
                .json(),
        )
    }

    /// Set the global password policy.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PUT /api/appliance/local-accounts/global-policy`
    ///
    /// Operation ID: `Appliance.LocalAccounts.Policy_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Global password policy
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if passed policy values are < -1 or > 99999
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn set(
        &self,
        body: &crate::api::appliance::local_accounts::policy::Info,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/local-accounts/global-policy")
                .body(&body)
                .empty(),
        )
    }
}

