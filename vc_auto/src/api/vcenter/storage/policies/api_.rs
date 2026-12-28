// Auto-generated API structs

/// The Compliance resource provides operations related to all the associated entities of given compliance statuses.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Compliance<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Compliance<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns compliance information about entities matching the filter *Vcenter.Storage.Policies.Compliance.FilterSpec*. Entities without storage policy association are not returned.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/storage/policies/entities/compliance`
    ///
    /// Operation ID: `Vcenter.Storage.Policies.Compliance_list`
    ///
    /// ## Parameters:
    ///
    /// ### status
    /// Compliance Status that a virtual machine must have to match the filter.
    ///
    /// Possible values:
    ///   - `COMPLIANT`: Entity is in compliance.
    ///   - `NON_COMPLIANT`: Entity is out of compliance.
    ///   - `UNKNOWN`: Compliance status of the entity is not known.
    ///   - `NOT_APPLICABLE`: Compliance computation is not applicable for this entity because it does not have any storage requirement that apply to the object-based datastore on which the entity is placed.
    ///   - `OUT_OF_DATE`: Compliance status becomes out of date when the profile associated with the entity is edited and not applied. The compliance status will remain out of date until the latest policy is applied to the entity.
    ///
    ///
    /// For more information see: *Vcenter.Storage.Policies.Compliance.Status*.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    ///
    /// ## Returns:
    ///
    /// compliance information about entities matching the filter *Vcenter.Storage.Policies.Compliance.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the *Vcenter.Storage.Policies.Compliance.FilterSpec.status* property contains a value that is not supported by the server.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(
        &self,
        status: &[crate::api::vcenter::storage::policies::compliance::Status],
    ) -> C::Output<Vec<crate::api::vcenter::storage::policies::compliance::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/storage/policies/entities/compliance")
                .query("status", &status)
                .json(),
        )
    }
}

/// The Vcenter.Storage.Policies.VM resource provides operations managing the storage policy association for a virtual machine and its virtual disks.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Vm<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Vm<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about the virtual machines and/or their virtual disks that are associated with the given storage policy.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/storage/policies/{policy}/vm`
    ///
    /// Operation ID: `Vcenter.Storage.Policies.VM_list`
    ///
    /// ## Parameters:
    ///
    /// ### policy
    /// storage policy identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.StoragePolicy`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the virtual machines and/or their virtual disks that are associated with the given storage policy.
    ///
    /// The key in the response map will be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no policy associated with policy in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.UnableToAllocateResource*** if more than 1000 virtual machines are associated with the specified policy.
    ///
    /// ***Vapi.Std.Errors.Error*** if the backend server encounters some an error while processing the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service necessary to complete the request.
    pub fn list(&self, policy: &str) -> C::Output<::std::collections::BTreeMap<String, crate::api::vcenter::storage::policies::vm::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/storage/policies/{policy}/vm")
                .path(&policy)
                .json(),
        )
    }
}

