// Auto-generated API structs

/// The Vcenter.Vm.Hardware.Boot.Device resource provides operations for configuring the device order used when booting a virtual machine. 
///
///  The boot order may be specified using a mixture of device classes and device instances, chosen from among the following: 
///    - *Vcenter.Vm.Hardware.Boot.Device.Type.CDROM*: Boot from a virtual CD-ROM drive; the device instance(s) will be chosen by the BIOS subsystem.
///    - *Vcenter.Vm.Hardware.Boot.Device.Type.FLOPPY*: Boot from a virtual floppy drive; the device instance(s) will be chosen by the BIOS subsystem.
///    - *Vcenter.Vm.Hardware.Boot.Device.Type.DISK*: Boot from a virtual disk device; the device instance is specified explicitly in *Vcenter.Vm.Hardware.Boot.Device.Entry.disks* list, and multiple instances may be specified in the list.
///    - *Vcenter.Vm.Hardware.Boot.Device.Type.ETHERNET*: Boot from a virtual Ethernet adapter; the device instance is specified explicitly as *Vcenter.Vm.Hardware.Boot.Device.Entry.nic*, and multiple adapters may be specified in the boot order list.
///
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Device<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Device<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns an ordered list of boot devices for the virtual machine. If the list is empty, the virtual machine uses a default boot sequence.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/boot/device`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Boot.Device_get`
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
    /// Ordered list of configured boot devices.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(&self, vm: &str) -> C::Output<Vec<crate::api::vcenter::vm::hardware::boot::device::Entry>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/boot/device")
                .path(&vm)
                .json(),
        )
    }

    /// Sets the virtual devices that will be used to boot the virtual machine. The virtual machine will check the devices in order, attempting to boot from each, until the virtual machine boots successfully. If the list is empty, the virtual machine will use a default boot sequence. There should be no more than one instance of *Vcenter.Vm.Hardware.Boot.Device.Entry* for a given device type except *Vcenter.Vm.Hardware.Boot.Device.Type.ETHERNET* in the list.
    ///
    /// `PUT /api/vcenter/vm/{vm}/hardware/boot/device`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Boot.Device_set`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### devices
    /// Ordered list of boot devices.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if a any of the Device.Type values appears in more than one Vcenter.Vm.Hardware.Boot.Device.Entry with the exception of *Vcenter.Vm.Hardware.Boot.Device.Type.ETHERNET*, which may appear multiple times if the virtual machine has been configured with multiple Ethernet adapters.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found, or if any of the specified virtual devices is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn set(
        &self,
        vm: &str,
        devices: &[crate::api::vcenter::vm::hardware::boot::device::Entry],
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/vm/{vm}/hardware/boot/device")
                .path(&vm)
                .field("devices", &devices)
                .empty(),
        )
    }
}

