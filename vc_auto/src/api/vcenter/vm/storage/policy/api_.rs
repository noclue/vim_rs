// Auto-generated API structs

/// The Compliance resource provides operations that return the compliance status of virtual machine entities(virtual machine home directory and virtual disks) that specify storage policy requirements.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Compliance<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Compliance<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the storage policy Compliance *Vcenter.Vm.Storage.Policy.Compliance.Info* of a virtual machine after explicitly re-computing compliance check.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/vm/{vm}/storage/policy/compliance?action=check`
    ///
    /// Operation ID: `Vcenter.Vm.Storage.Policy.Compliance_check`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Parameter specifies the entities on which storage policy compliance check is to be invoked. The storage compliance Info *Vcenter.Vm.Storage.Policy.Compliance.Info* is returned.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.Vm.Storage.Policy.Compliance.CheckSpec* with CheckSpec#vmHome set to true and CheckSpec#disks populated with all disks attached to the virtual machine.
    ///
    ///
    /// ## Returns:
    ///
    /// Virtual machine storage policy compliance Vcenter.Vm.Storage.Policy.Compliance.Info schema .
    ///
    /// If missing or `null`, neither the virtual machine home directory nor any of it's virtual disks are associated with a storage policy.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service necessary to complete the request.
    pub fn check(
        &self,
        vm: &str,
        body: Option<&crate::api::vcenter::vm::storage::policy::compliance::CheckSpec>,
    ) -> C::Output<Option<crate::api::vcenter::vm::storage::policy::compliance::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/storage/policy/compliance?action=check")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }

    /// Returns the cached storage policy compliance information of a virtual machine.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/vm/{vm}/storage/policy/compliance`
    ///
    /// Operation ID: `Vcenter.Vm.Storage.Policy.Compliance_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Returns:
    ///
    /// Virtual machine storage policy compliance Info *Vcenter.Vm.Storage.Policy.Compliance.Info*.
    ///
    /// If missing or `null`, neither the virtual machine home directory nor any of it's virtual disks are associated with a storage policy.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(&self, vm: &str) -> C::Output<Option<crate::api::vcenter::vm::storage::policy::compliance::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/storage/policy/compliance")
                .path(&vm)
                .json(),
        )
    }
}

