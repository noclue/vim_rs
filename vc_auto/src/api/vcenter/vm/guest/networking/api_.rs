// Auto-generated API structs

/// The Vcenter.Vm.Guest.Networking.Interfaces resource provides operations for retrieving guest operating system network interface information.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Interfaces<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Interfaces<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about the networking interfaces in the guest operating system.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `GET /api/vcenter/vm/{vm}/guest/networking/interfaces`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Networking.Interfaces_list`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine ID
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the interfaces configured in the guest operating system. Interfaces are ordered in a guest operating system specific determined order.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if VMware Tools is not running.
    pub fn list(&self, vm: &str) -> C::Output<Vec<crate::api::vcenter::vm::guest::networking::interfaces::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/guest/networking/interfaces")
                .path(&vm)
                .json(),
        )
    }
}

/// The Vcenter.Vm.Guest.Networking.Routes resource provides operations for retrieving guest operating system network routing information.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Routes<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Routes<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about network routing in the guest operating system.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `GET /api/vcenter/vm/{vm}/guest/networking/routes`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Networking.Routes_list`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine ID
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the network routes configured in the guest operating system.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if VMware Tools is not running.
    pub fn list(&self, vm: &str) -> C::Output<Vec<crate::api::vcenter::vm::guest::networking::routes::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/guest/networking/routes")
                .path(&vm)
                .json(),
        )
    }
}

