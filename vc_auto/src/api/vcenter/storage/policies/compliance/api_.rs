// Auto-generated API structs

/// The Vcenter.Storage.Policies.Compliance.VM schema provides operations related to query virtual machines of given compliance statuses.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Vm<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Vm<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns compliance information about at most 1000 virtual machines matching the filter *Vcenter.Storage.Policies.Compliance.VM.FilterSpec*. If there are no virtual machines matching the *Vcenter.Storage.Policies.Compliance.VM.FilterSpec* an empty List is returned. Virtual machines without storage policy association are not returned.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/storage/policies/compliance/vm`
    ///
    /// Operation ID: `Vcenter.Storage.Policies.Compliance.VM_list`
    ///
    /// ## Parameters:
    ///
    /// ### status
    /// Compliance Status that a virtual machine must have to match the filter. Atleast one status must be specified.
    ///
    /// Possible values:
    ///   - `COMPLIANT`: The virtual machine or virtual disk is in compliance.
    ///   - `NON_COMPLIANT`: The virtual machine or virtual disk is in not in compliance.
    ///   - `UNKNOWN_COMPLIANCE`: Compliance status of the virtual machine or virtual disk is not known.
    ///   - `NOT_APPLICABLE`: Compliance computation is not applicable for this virtual machine or disk because it does not have any storage requirement that apply to the object-based datastore on which the entity is placed.
    ///   - `OUT_OF_DATE`: Compliance status becomes out of date when the profile associated with the virtual machine or disk is edited and not applied. The compliance status will remain out of date until the latest policy is applied.
    ///
    ///
    /// For more information see: *Vcenter.Storage.Policies.Compliance.VM.Status*.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    ///
    /// ## Returns:
    ///
    /// compliance information about virtual machines matching the filter *Vcenter.Storage.Policies.Compliance.VM.FilterSpec*.
    ///
    /// The key in the response map will be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the *Vcenter.Storage.Policies.Compliance.VM.FilterSpec.status* property contains a value that is not supported by the server.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the API is invoked against vCenter Server version is less than 6.5
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** If more than 1000 results match the *Vcenter.Storage.Policies.Compliance.VM.FilterSpec*
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(
        &self,
        status: &[crate::api::vcenter::storage::policies::compliance::vm::Status],
        options: &crate::api::vcenter::storage::policies::compliance::vm::ListOptions,
    ) -> C::Output<::std::collections::BTreeMap<String, crate::api::vcenter::storage::policies::compliance::vm::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/storage/policies/compliance/vm")
                .query("status", &status)
                .query("vms", &options.vms)
                .json(),
        )
    }
}

