// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vCenter Migration Assistant. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.Deployment.Migrate.ActiveDirectory resource provides operations to check if the migrated vCenter Server appliance can join to the given domain using the provided credentials.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ActiveDirectory<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ActiveDirectory<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Checks whether the provided Active Directory user has permission to join the migrated vCenter Server appliance to the domain.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `POST /api/vcenter/deployment/migrate/active-directory?action=check`
    ///
    /// Operation ID: `Vcenter.Deployment.Migrate.ActiveDirectory_check`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Information to connect to Active Directory.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the success or failure of the checks that were performed.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if passed arguments are invalid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the appliance is not in INITIALIZED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    #[deprecated]
    pub fn check(
        &self,
        body: &crate::api::vcenter::deployment::migrate::active_directory::CheckSpec,
    ) -> C::Output<crate::api::vcenter::deployment::CheckInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/migrate/active-directory?action=check")
                .body(&body)
                .json(),
        )
    }
}

