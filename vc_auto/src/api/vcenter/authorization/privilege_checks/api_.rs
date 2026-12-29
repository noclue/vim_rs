// Auto-generated API structs

/// The LatestPrivilegeChecks resource provides operations for getting the latest recorded privilege check.
///
/// This resource was added in __vSphere API 8.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Latest<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Latest<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns a marker to the last recorded privilege check.
    ///
    /// This operation was added in __vSphere API 8.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Sessions.CollectPrivilegeChecks`.
    ///
    /// `GET /api/vcenter/authorization/privilege-checks/latest`
    ///
    /// Operation ID: `Vcenter.Authorization.PrivilegeChecks.Latest_get`
    ///
    /// ## Returns:
    ///
    /// A marker for the most recently recorded privilege check.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn get(&self) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/authorization/privilege-checks/latest")
                .json(),
        )
    }
}

