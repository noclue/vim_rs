// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Storage.Profiles resource provides operations to get storage profiles compatible with control plane VMDKs which can be used to enable a Supervisor. A storage profile is compatible if it results in at least one datastore in each of the specified zones.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Profiles<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Profiles<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the compatible management storage profiles for enabling a WCP Supervisor across a given set of zones. A storage profile is compatible if it results in at least one datastore in each of the specified zones.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `POST /api/vcenter/namespace-management/storage/profiles?action=check_compatibility`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Storage.Profiles_check`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification of the zones to consider when finding compatible storage profiles. The *Vcenter.NamespaceManagement.Storage.Profiles.FilterSpec* must contain at least 1 zone.
    ///
    ///
    /// ## Returns:
    ///
    /// List of storage profiles compatible across the given *Vcenter.NamespaceManagement.Storage.Profiles.FilterSpec*. The profiles returned will each result in at least one datastore in each zone.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if one or more fields of the *Vcenter.NamespaceManagement.Storage.Profiles.FilterSpec* is incorrect.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege on all of the Cluster Compute Resources in the specified vSphere Zones.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn check(
        &self,
        body: &crate::api::vcenter::namespace_management::storage::profiles::FilterSpec,
    ) -> C::Output<Vec<crate::api::vcenter::namespace_management::storage::profiles::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/storage/profiles?action=check_compatibility")
                .body(&body)
                .json(),
        )
    }
}

