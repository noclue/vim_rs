// Auto-generated API structs

/// The Vcenter.Storage.Policies resource provides operations for managing the storage policies.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Policies<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Policies<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns datastore compatibility summary about a specific storage policy.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/storage/policies/{policy}?action=check-compatibility`
    ///
    /// Operation ID: `Vcenter.Storage.Policies_checkCompatibility`
    ///
    /// ## Parameters:
    ///
    /// ### policy
    /// The storage policy identifier
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.StoragePolicy`.
    ///
    /// ### datastores
    /// Datastores used to check compatibility against a storage policy. The number of datastores is limited to 1024.
    ///
    /// The parameter must contain identifiers for the resource type: `Datastore`.
    ///
    ///
    /// ## Returns:
    ///
    /// datastore compatibility summary about a specific storage policy.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the storage policy specified does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if input more than 1024 datastores.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn check_compatibility(
        &self,
        policy: &str,
        datastores: &[String],
    ) -> C::Output<crate::api::vcenter::storage::policies::CompatibilityInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/storage/policies/{policy}?action=check-compatibility")
                .path(&policy)
                .field("datastores", &datastores)
                .json(),
        )
    }

    /// Returns information about at most 1024 visible (subject to permission checks) storage policies available in vCenter. These storage policies can be used for provisioning virtual machines or disks.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/storage/policies`
    ///
    /// Operation ID: `Vcenter.Storage.Policies_list`
    ///
    /// ## Returns:
    ///
    /// Commonly used Information about the storage policies.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the *Vcenter.Storage.Policies.FilterSpec* contains a value that is not supported by the server.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.UnableToAllocateResource***: if more than 1024 storage policies exist.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(&self, options: &crate::api::vcenter::storage::policies::ListOptions) -> C::Output<Vec<crate::api::vcenter::storage::policies::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/storage/policies")
                .query("policies", &options.policies)
                .json(),
        )
    }
}

