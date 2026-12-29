// Auto-generated API structs

/// The Vcenter.Vm.Compute.Policies resource provides operations to query the status of policies on virtual machines.
///
/// This resource was added in __vSphere API 7.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Policies<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Policies<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about the compliance of a virtual machine with a compute policy.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// `GET /api/vcenter/vm/{vm}/compute/policies/{policy}`
    ///
    /// Operation ID: `Vcenter.Vm.Compute.Policies_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Identifier of the virtual machine to query the status for.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### policy
    /// Identifier of the policy to query the status for.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.compute.Resources.COMPUTE_POLICY`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the compliance of the specified virtual machine with the specified compute policy.
    ///
    ///
    /// ## Errors:
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a virtual machine with the given identifier does not exist, or if a policy with the given identifier does not exist.
    pub fn get(
        &self,
        vm: &str,
        policy: &str,
    ) -> C::Output<crate::api::vcenter::vm::compute::policies::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/compute/policies/{policy}")
                .path(&vm)
                .path(&policy)
                .json(),
        )
    }
}

