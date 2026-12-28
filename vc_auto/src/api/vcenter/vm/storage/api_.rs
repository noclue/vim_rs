// Auto-generated API structs

/// The Vcenter.Vm.Storage.Policy resource provides operations to configure the storage policies associated with the virtual machine home and/or its virtual disks.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Policy<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Policy<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns Information about Storage Policy associated with a virtual machine's home directory and/or its virtual hard disks.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/vm/{vm}/storage/policy`
    ///
    /// Operation ID: `Vcenter.Vm.Storage.Policy_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Returns:
    ///
    /// Overview of Storage Policy associated with a virtual machine's home directory and/or its associated virtual hard disks.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::storage::policy::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/storage/policy")
                .path(&vm)
                .json(),
        )
    }

    /// Updates the storage policy configuration of a virtual machine and/or its associated virtual hard disks.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PATCH /api/vcenter/vm/{vm}/storage/policy`
    ///
    /// Operation ID: `Vcenter.Vm.Storage.Policy_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Storage Policy Specification for updating the virtual machine and virtual disks.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the storage policy specified is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine or disk is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine or disk's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn update(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::storage::policy::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/vm/{vm}/storage/policy")
                .path(&vm)
                .body(&body)
                .empty(),
        )
    }
}

