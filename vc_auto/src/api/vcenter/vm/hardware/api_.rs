// Auto-generated API structs

/// The Vcenter.Vm.Hardware.Boot resource provides operations for configuring the settings used when booting a virtual machine.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Boot<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Boot<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the boot-related settings of a virtual machine.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/boot`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Boot_get`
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
    /// Boot-related settings of the virtual machine.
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
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::hardware::boot::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/boot")
                .path(&vm)
                .json(),
        )
    }

    /// Updates the boot-related settings of a virtual machine.
    ///
    /// `PATCH /api/vcenter/vm/{vm}/hardware/boot`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Boot_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification for updating the boot-related settings of the virtual machine.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if one of the provided settings is not permitted; for example, specifying a negative value for delay.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn update(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::hardware::boot::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/vm/{vm}/hardware/boot")
                .path(&vm)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.Hardware.Cdrom resource provides operations for configuring the virtual CD-ROM devices of a virtual machine.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Cdrom<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Cdrom<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Connects a virtual CD-ROM device of a powered-on virtual machine to its backing. Connecting the virtual device makes the backing accessible from the perspective of the guest operating system. 
    ///
    ///  For a powered-off virtual machine, the *PATCH /vcenter/vm/{vm}/hardware/cdrom/{cdrom}* operation may be used to configure the virtual CD-ROM device to start in the connected state when the virtual machine is powered on.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/cdrom/{cdrom}?action=connect`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Cdrom_connect`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### cdrom
    /// Virtual CD-ROM device identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Cdrom`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual CD-ROM device is already connected.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not powered on.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual CD-ROM device is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn connect(
        &self,
        vm: &str,
        cdrom: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/cdrom/{cdrom}?action=connect")
                .path(&vm)
                .path(&cdrom)
                .empty(),
        )
    }

    /// Adds a virtual CD-ROM device to the virtual machine.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/cdrom`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Cdrom_create`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification for the new virtual CD-ROM device.
    ///
    ///
    /// ## Returns:
    ///
    /// Virtual CD-ROM device identifier.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Cdrom`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is suspended or if the virtual machine is powered on and virtual CD-ROM type is IDE.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** if the specified storage address is in use.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the specified storage address is out of bounds.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the guest operating system of the virtual machine is not supported and spec includes missing or `null` properties that default to guest-specific values.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error***:
    /// - if the system reported that the CD-ROM device was created but was unable to confirm the creation because the identifier of the new device could not be determined.
    /// - if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the specified storage address is unavailable; for example, if the SCSI adapter requested does not exist.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::hardware::cdrom::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/cdrom")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }

    /// Removes a virtual CD-ROM device from the virtual machine.
    ///
    /// `DELETE /api/vcenter/vm/{vm}/hardware/cdrom/{cdrom}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Cdrom_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### cdrom
    /// Virtual CD-ROM device identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Cdrom`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is suspended or if the virtual machine is powered on and virtual CD-ROM type is IDE.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual CD-ROM device is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn delete(
        &self,
        vm: &str,
        cdrom: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/vm/{vm}/hardware/cdrom/{cdrom}")
                .path(&vm)
                .path(&cdrom)
                .empty(),
        )
    }

    /// Disconnects a virtual CD-ROM device of a powered-on virtual machine from its backing. The virtual device is still present and its backing configuration is unchanged, but from the perspective of the guest operating system, the CD-ROM device is not connected to its backing resource. 
    ///
    ///  For a powered-off virtual machine, the *PATCH /vcenter/vm/{vm}/hardware/cdrom/{cdrom}* operation may be used to configure the virtual CD-ROM device to start in the disconnected state when the virtual machine is powered on.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/cdrom/{cdrom}?action=disconnect`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Cdrom_disconnect`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### cdrom
    /// Virtual CD-ROM device identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Cdrom`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual CD-ROM device is already disconnected.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not powered on.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual CD-ROM device is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn disconnect(
        &self,
        vm: &str,
        cdrom: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/cdrom/{cdrom}?action=disconnect")
                .path(&vm)
                .path(&cdrom)
                .empty(),
        )
    }

    /// Returns information about a virtual CD-ROM device.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/cdrom/{cdrom}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Cdrom_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### cdrom
    /// Virtual CD-ROM device identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Cdrom`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified virtual CD-ROM device.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual CD-ROM device is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(
        &self,
        vm: &str,
        cdrom: &str,
    ) -> C::Output<crate::api::vcenter::vm::hardware::cdrom::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/cdrom/{cdrom}")
                .path(&vm)
                .path(&cdrom)
                .json(),
        )
    }

    /// Returns commonly used information about the virtual CD-ROM devices belonging to the virtual machine.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/cdrom`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Cdrom_list`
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
    /// List of commonly used information about virtual CD-ROM devices.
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
    pub fn list(&self, vm: &str) -> C::Output<Vec<crate::api::vcenter::vm::hardware::cdrom::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/cdrom")
                .path(&vm)
                .json(),
        )
    }

    /// Updates the configuration of a virtual CD-ROM device.
    ///
    /// `PATCH /api/vcenter/vm/{vm}/hardware/cdrom/{cdrom}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Cdrom_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### cdrom
    /// Virtual CD-ROM device identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Cdrom`.
    ///
    /// ### body
    /// Specification for updating the virtual CD-ROM device.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if one or more of the properties specified in the spec parameter cannot be modified due to the current power state of the virtual machine or the connection state of the virtual CD-ROM device.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual CD-ROM device is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn update(
        &self,
        vm: &str,
        cdrom: &str,
        body: &crate::api::vcenter::vm::hardware::cdrom::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/vm/{vm}/hardware/cdrom/{cdrom}")
                .path(&vm)
                .path(&cdrom)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.Hardware.Cpu resource provides operations for configuring the CPU settings of a virtual machine.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Cpu<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Cpu<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the CPU-related settings of a virtual machine.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/cpu`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Cpu_get`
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
    /// CPU-related settings of the virtual machine.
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
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::hardware::cpu::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/cpu")
                .path(&vm)
                .json(),
        )
    }

    /// Updates the CPU-related settings of a virtual machine.
    ///
    /// `PATCH /api/vcenter/vm/{vm}/hardware/cpu`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Cpu_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification for updating the CPU-related settings of the virtual machine.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if one of the provided settings is not permitted; for example, specifying a negative value for count.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***:
    /// - if hot_add_enabled or hot_remove_enabled is specified and the virtual machine is not powered off.
    /// - if count is specified and is greater than count, hot_add_enabled is false, and the virtual machine is not powered off.
    /// - if count is specified and is less than count, hot_remove_enabled is false, and the virtual machine is not powered off.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn update(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::hardware::cpu::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/vm/{vm}/hardware/cpu")
                .path(&vm)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.Hardware.Disk resource provides operations for configuring the virtual disks of a virtual machine. A virtual disk has a backing such as a VMDK file. The backing has an independent lifecycle from the virtual machine when it is detached from the virtual machine. The *POST /vcenter/vm/{vm}/hardware/disk* operation provides the ability to create a new virtual disk. When creating a virtual disk, a new VMDK file may be created or an existing VMDK file may used as a backing. Once a VMDK file is associated with a virtual machine, its lifecycle will be bound to the virtual machine. In other words, it will be deleted when the virtual machine is deleted. The *DELETE /vcenter/vm/{vm}/hardware/disk/{disk}* operation provides the ability to detach a VMDK file from the virtual machine. The *DELETE /vcenter/vm/{vm}/hardware/disk/{disk}* operation does not delete the VMDK file that backs the virtual disk. Once detached, the VMDK file will not be destroyed when the virtual machine to which it was associated is deleted.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Disk<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Disk<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Adds a virtual disk to the virtual machine. While adding the virtual disk, a new VMDK file may be created or an existing VMDK file may be used to back the virtual disk.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/disk`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Disk_create`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification for the new virtual disk.
    ///
    ///
    /// ## Returns:
    ///
    /// Virtual disk identifier.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Disk`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is suspended or if the virtual machine is powered on and virtual disk type is IDE.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** if the specified storage address is in use.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the specified storage address is out of bounds or if the specified storage policy is invalid.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the guest operating system of the virtual machine is not supported and spec includes missing or `null` properties that default to guest-specific values.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error***:
    /// - if system reported that the disk device was created but was unable to confirm the creation because the identifier of the new device could not be determined.
    /// - if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the specified storage address is unavailable; for example, if the SCSI adapter requested does not exist.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::hardware::disk::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/disk")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }

    /// Removes a virtual disk from the virtual machine. This operation does not destroy the VMDK file that backs the virtual disk. It only detaches the VMDK file from the virtual machine. Once detached, the VMDK file will not be destroyed when the virtual machine to which it was associated is deleted.
    ///
    /// `DELETE /api/vcenter/vm/{vm}/hardware/disk/{disk}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Disk_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### disk
    /// Virtual disk identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Disk`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is suspended or if the virtual machine is powered on and virtual disk type is IDE.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual disk is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn delete(
        &self,
        vm: &str,
        disk: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/vm/{vm}/hardware/disk/{disk}")
                .path(&vm)
                .path(&disk)
                .empty(),
        )
    }

    /// Returns information about a virtual disk.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/disk/{disk}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Disk_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### disk
    /// Virtual disk identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Disk`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified virtual disk.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual disk is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(
        &self,
        vm: &str,
        disk: &str,
    ) -> C::Output<crate::api::vcenter::vm::hardware::disk::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/disk/{disk}")
                .path(&vm)
                .path(&disk)
                .json(),
        )
    }

    /// Returns commonly used information about the virtual disks belonging to the virtual machine.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/disk`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Disk_list`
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
    /// List of commonly used information about the virtual disks.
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
    pub fn list(&self, vm: &str) -> C::Output<Vec<crate::api::vcenter::vm::hardware::disk::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/disk")
                .path(&vm)
                .json(),
        )
    }

    /// Updates the configuration of a virtual disk. An update operation can be used to detach the existing VMDK file and attach another VMDK file to the virtual machine.
    ///
    /// `PATCH /api/vcenter/vm/{vm}/hardware/disk/{disk}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Disk_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### disk
    /// Virtual disk identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Disk`.
    ///
    /// ### body
    /// Specification for updating the virtual disk.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if one or more of the properties specified in the spec parameter cannot be modified due to the current power state of the virtual machine or the connection state of the virtual disk.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual disk is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn update(
        &self,
        vm: &str,
        disk: &str,
        body: &crate::api::vcenter::vm::hardware::disk::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/vm/{vm}/hardware/disk/{disk}")
                .path(&vm)
                .path(&disk)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.Hardware.Ethernet resource provides operations for configuring the virtual Ethernet adapters of a virtual machine.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Ethernet<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Ethernet<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Connects a virtual Ethernet adapter of a powered-on virtual machine to its backing. Connecting the virtual device makes the backing accessible from the perspective of the guest operating system. 
    ///
    ///  For a powered-off virtual machine, the *PATCH /vcenter/vm/{vm}/hardware/ethernet/{nic}* operation may be used to configure the virtual Ethernet adapter to start in the connected state when the virtual machine is powered on.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/ethernet/{nic}?action=connect`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Ethernet_connect`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### nic
    /// Virtual Ethernet adapter identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Ethernet`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual Ethernet adapter is already connected.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not powered on.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual Ethernet adapter is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn connect(
        &self,
        vm: &str,
        nic: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/ethernet/{nic}?action=connect")
                .path(&vm)
                .path(&nic)
                .empty(),
        )
    }

    /// Adds a virtual Ethernet adapter to the virtual machine.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/ethernet`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Ethernet_create`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification for the new virtual Ethernet adapter.
    ///
    ///
    /// ## Returns:
    ///
    /// Virtual Ethernet adapter identifier.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Ethernet`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the specified PCI address is out of bounds, HOST_DEVICE is specified as the type, or a backing cannot be found in the case that backing is left missing or `null`.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the guest operating system of the virtual machine is not supported and spec includes missing or `null` properties that default to guest-specific values.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or network backing is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error***:
    /// - if the system reported that the Ethernet adapter was created but was unable to confirm the creation because the identifier of the new adapter could not be determined.
    /// - if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the virtual machine already has the maximum number of supported Ethernet adapters.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::hardware::ethernet::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/ethernet")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }

    /// Removes a virtual Ethernet adapter from the virtual machine.
    ///
    /// `DELETE /api/vcenter/vm/{vm}/hardware/ethernet/{nic}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Ethernet_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### nic
    /// Virtual Ethernet adapter identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Ethernet`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual Ethernet adapter is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn delete(
        &self,
        vm: &str,
        nic: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/vm/{vm}/hardware/ethernet/{nic}")
                .path(&vm)
                .path(&nic)
                .empty(),
        )
    }

    /// Disconnects a virtual Ethernet adapter of a powered-on virtual machine from its backing. The virtual device is still present and its backing configuration is unchanged, but from the perspective of the guest operating system, the Ethernet adapter is not connected to its backing resource. 
    ///
    ///  For a powered-off virtual machine, the *PATCH /vcenter/vm/{vm}/hardware/ethernet/{nic}* operation may be used to configure the virtual Ethernet adapter to start in the disconnected state when the virtual machine is powered on.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/ethernet/{nic}?action=disconnect`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Ethernet_disconnect`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### nic
    /// Virtual Ethernet adapter identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Ethernet`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual Ethernet adapter is already disconnected.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not powered on.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual Ethernet adapter is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn disconnect(
        &self,
        vm: &str,
        nic: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/ethernet/{nic}?action=disconnect")
                .path(&vm)
                .path(&nic)
                .empty(),
        )
    }

    /// Returns information about a virtual Ethernet adapter.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/ethernet/{nic}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Ethernet_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### nic
    /// Virtual Ethernet adapter identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Ethernet`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified virtual Ethernet adapter.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual Ethernet adapter is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(
        &self,
        vm: &str,
        nic: &str,
    ) -> C::Output<crate::api::vcenter::vm::hardware::ethernet::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/ethernet/{nic}")
                .path(&vm)
                .path(&nic)
                .json(),
        )
    }

    /// Returns commonly used information about the virtual Ethernet adapters belonging to the virtual machine.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/ethernet`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Ethernet_list`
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
    /// List of commonly used information about virtual Ethernet adapters.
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
    pub fn list(&self, vm: &str) -> C::Output<Vec<crate::api::vcenter::vm::hardware::ethernet::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/ethernet")
                .path(&vm)
                .json(),
        )
    }

    /// Updates the configuration of a virtual Ethernet adapter.
    ///
    /// `PATCH /api/vcenter/vm/{vm}/hardware/ethernet/{nic}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Ethernet_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### nic
    /// Virtual Ethernet adapter identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Ethernet`.
    ///
    /// ### body
    /// Specification for updating the virtual Ethernet adapter.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if HOST_DEVICE is specified as the type.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine, virtual Ethernet adapter, or backing network is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn update(
        &self,
        vm: &str,
        nic: &str,
        body: &crate::api::vcenter::vm::hardware::ethernet::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/vm/{vm}/hardware/ethernet/{nic}")
                .path(&vm)
                .path(&nic)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.Hardware.Floppy resource provides operations for configuring the virtual floppy drives of a virtual machine.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Floppy<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Floppy<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Connects a virtual floppy drive of a powered-on virtual machine to its backing. Connecting the virtual device makes the backing accessible from the perspective of the guest operating system. 
    ///
    ///  For a powered-off virtual machine, the *PATCH /vcenter/vm/{vm}/hardware/floppy/{floppy}* operation may be used to configure the virtual floppy drive to start in the connected state when the virtual machine is powered on.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/floppy/{floppy}?action=connect`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Floppy_connect`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### floppy
    /// Virtual floppy drive identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Floppy`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual floppy drive is already connected.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not powered on.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual floppy drive is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn connect(
        &self,
        vm: &str,
        floppy: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/floppy/{floppy}?action=connect")
                .path(&vm)
                .path(&floppy)
                .empty(),
        )
    }

    /// Adds a virtual floppy drive to the virtual machine.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/floppy`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Floppy_create`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification for the new virtual floppy drive.
    ///
    ///
    /// ## Returns:
    ///
    /// Virtual floppy drive identifier.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Floppy`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is not powered off.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error***:
    /// - if the system reported that the floppy device was created but was unable to confirm the creation because the identifier of the new device could not be determined.
    /// - if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the virtual machine already has the maximum number of supported floppy drives.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::hardware::floppy::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/floppy")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }

    /// Removes a virtual floppy drive from the virtual machine.
    ///
    /// `DELETE /api/vcenter/vm/{vm}/hardware/floppy/{floppy}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Floppy_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### floppy
    /// Virtual floppy drive identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Floppy`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is not powered off.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual floppy drive is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn delete(
        &self,
        vm: &str,
        floppy: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/vm/{vm}/hardware/floppy/{floppy}")
                .path(&vm)
                .path(&floppy)
                .empty(),
        )
    }

    /// Disconnects a virtual floppy drive of a powered-on virtual machine from its backing. The virtual device is still present and its backing configuration is unchanged, but from the perspective of the guest operating system, the floppy drive is not connected to its backing resource. 
    ///
    ///  For a powered-off virtual machine, the *PATCH /vcenter/vm/{vm}/hardware/floppy/{floppy}* operation may be used to configure the virtual floppy floppy to start in the disconnected state when the virtual machine is powered on.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/floppy/{floppy}?action=disconnect`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Floppy_disconnect`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### floppy
    /// Virtual floppy drive identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Floppy`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual floppy drive is already disconnected.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not powered on.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual floppy drive is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn disconnect(
        &self,
        vm: &str,
        floppy: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/floppy/{floppy}?action=disconnect")
                .path(&vm)
                .path(&floppy)
                .empty(),
        )
    }

    /// Returns information about a virtual floppy drive.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/floppy/{floppy}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Floppy_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### floppy
    /// Virtual floppy drive identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Floppy`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified virtual floppy drive.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual floppy drive is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(
        &self,
        vm: &str,
        floppy: &str,
    ) -> C::Output<crate::api::vcenter::vm::hardware::floppy::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/floppy/{floppy}")
                .path(&vm)
                .path(&floppy)
                .json(),
        )
    }

    /// Returns commonly used information about the virtual floppy drives belonging to the virtual machine.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/floppy`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Floppy_list`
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
    /// List of commonly used information about virtual floppy drives.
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
    pub fn list(&self, vm: &str) -> C::Output<Vec<crate::api::vcenter::vm::hardware::floppy::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/floppy")
                .path(&vm)
                .json(),
        )
    }

    /// Updates the configuration of a virtual floppy drive.
    ///
    /// `PATCH /api/vcenter/vm/{vm}/hardware/floppy/{floppy}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Floppy_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### floppy
    /// Virtual floppy drive identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Floppy`.
    ///
    /// ### body
    /// Specification for updating the virtual floppy drive.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if one or more of the properties specified in the spec parameter cannot be modified due to the current power state of the virtual machine or the connection state of the virtual floppy drive.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual floppy drive is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn update(
        &self,
        vm: &str,
        floppy: &str,
        body: &crate::api::vcenter::vm::hardware::floppy::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/vm/{vm}/hardware/floppy/{floppy}")
                .path(&vm)
                .path(&floppy)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.Hardware.Memory resource provides operations for configuring the memory settings of a virtual machine.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Memory<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Memory<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the memory-related settings of a virtual machine.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/memory`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Memory_get`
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
    /// Memory-related settings of the virtual machine.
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
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::hardware::memory::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/memory")
                .path(&vm)
                .json(),
        )
    }

    /// Updates the memory-related settings of a virtual machine.
    ///
    /// `PATCH /api/vcenter/vm/{vm}/hardware/memory`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Memory_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification for updating the memory-related settings of the virtual machine.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if one of the provided settings is not permitted; for example, specifying a negative value for size_MiB.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***:
    /// - if hot_add_enabled is specified and the virtual machine is not powered off.
    /// - if size_MiB is specified, hot_add_enabled is false, and the virtual machine is not powered off.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn update(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::hardware::memory::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/vm/{vm}/hardware/memory")
                .path(&vm)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.Hardware.Parallel resource provides operations for configuring the virtual parallel ports of a virtual machine.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Parallel<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Parallel<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Connects a virtual parallel port of a powered-on virtual machine to its backing. Connecting the virtual device makes the backing accessible from the perspective of the guest operating system. 
    ///
    ///  For a powered-off virtual machine, the *PATCH /vcenter/vm/{vm}/hardware/parallel/{port}* operation may be used to configure the virtual parallel port to start in the connected state when the virtual machine is powered on.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/parallel/{port}?action=connect`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Parallel_connect`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### port
    /// Virtual parallel port identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.ParallelPort`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual parallel port is already connected.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not powered on.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual parallel port is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn connect(
        &self,
        vm: &str,
        port: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/parallel/{port}?action=connect")
                .path(&vm)
                .path(&port)
                .empty(),
        )
    }

    /// Adds a virtual parallel port to the virtual machine.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/parallel`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Parallel_create`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification for the new virtual parallel port.
    ///
    ///
    /// ## Returns:
    ///
    /// Virtual parallel port identifier.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.ParallelPort`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is not powered off.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error***:
    /// - if the system reported that the parallel port device was created but was unable to confirm the creation because the identifier of the new device could not be determined.
    /// - if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the virtual machine already has the maximum number of supported parallel ports.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::hardware::parallel::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/parallel")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }

    /// Removes a virtual parallel port from the virtual machine.
    ///
    /// `DELETE /api/vcenter/vm/{vm}/hardware/parallel/{port}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Parallel_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### port
    /// Virtual parallel port identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.ParallelPort`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is not powered off.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual parallel port is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn delete(
        &self,
        vm: &str,
        port: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/vm/{vm}/hardware/parallel/{port}")
                .path(&vm)
                .path(&port)
                .empty(),
        )
    }

    /// Disconnects a virtual parallel port of a powered-on virtual machine from its backing. The virtual device is still present and its backing configuration is unchanged, but from the perspective of the guest operating system, the parallel port is not connected to its backing. 
    ///
    ///  For a powered-off virtual machine, the *PATCH /vcenter/vm/{vm}/hardware/parallel/{port}* operation may be used to configure the virtual parallel port to start in the disconnected state when the virtual machine is powered on.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/parallel/{port}?action=disconnect`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Parallel_disconnect`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### port
    /// Virtual parallel port identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.ParallelPort`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual parallel port is already disconnected.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not powered on.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual parallel port is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn disconnect(
        &self,
        vm: &str,
        port: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/parallel/{port}?action=disconnect")
                .path(&vm)
                .path(&port)
                .empty(),
        )
    }

    /// Returns information about a virtual parallel port.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/parallel/{port}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Parallel_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### port
    /// Virtual parallel port identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.ParallelPort`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified virtual parallel port.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual parallel port is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(
        &self,
        vm: &str,
        port: &str,
    ) -> C::Output<crate::api::vcenter::vm::hardware::parallel::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/parallel/{port}")
                .path(&vm)
                .path(&port)
                .json(),
        )
    }

    /// Returns commonly used information about the virtual parallel ports belonging to the virtual machine.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/parallel`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Parallel_list`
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
    /// List of commonly used information about virtual parallel ports.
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
    pub fn list(&self, vm: &str) -> C::Output<Vec<crate::api::vcenter::vm::hardware::parallel::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/parallel")
                .path(&vm)
                .json(),
        )
    }

    /// Updates the configuration of a virtual parallel port.
    ///
    /// `PATCH /api/vcenter/vm/{vm}/hardware/parallel/{port}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Parallel_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### port
    /// Virtual parallel port identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.ParallelPort`.
    ///
    /// ### body
    /// Specification for updating the virtual parallel port.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if one or more of the properties specified in the spec parameter cannot be modified due to the current power state of the virtual machine or the connection state of the virtual parallel port.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual parallel port is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn update(
        &self,
        vm: &str,
        port: &str,
        body: &crate::api::vcenter::vm::hardware::parallel::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/vm/{vm}/hardware/parallel/{port}")
                .path(&vm)
                .path(&port)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.Hardware.Serial resource provides operations for configuring the virtual serial ports of a virtual machine.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Serial<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Serial<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Connects a virtual serial port of a powered-on virtual machine to its backing. Connecting the virtual device makes the backing accessible from the perspective of the guest operating system. 
    ///
    ///  For a powered-off virtual machine, the *PATCH /vcenter/vm/{vm}/hardware/serial/{port}* operation may be used to configure the virtual serial port to start in the connected state when the virtual machine is powered on.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/serial/{port}?action=connect`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Serial_connect`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### port
    /// Virtual serial port identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.SerialPort`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual serial port is already connected.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not powered on.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual serial port is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn connect(
        &self,
        vm: &str,
        port: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/serial/{port}?action=connect")
                .path(&vm)
                .path(&port)
                .empty(),
        )
    }

    /// Adds a virtual serial port to the virtual machine.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/serial`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Serial_create`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification for the new virtual serial port.
    ///
    ///
    /// ## Returns:
    ///
    /// Virtual serial port identifier.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.SerialPort`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is not powered off.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error***:
    /// - if the system reported that the serial port device was created but was unable to confirm the creation because the identifier of the new device could not be determined.
    /// - if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the virtual machine already has the maximum number of supported serial ports.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::hardware::serial::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/serial")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }

    /// Removes a virtual serial port from the virtual machine.
    ///
    /// `DELETE /api/vcenter/vm/{vm}/hardware/serial/{port}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Serial_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### port
    /// Virtual serial port identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.SerialPort`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is not powered off.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual serial port is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn delete(
        &self,
        vm: &str,
        port: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/vm/{vm}/hardware/serial/{port}")
                .path(&vm)
                .path(&port)
                .empty(),
        )
    }

    /// Disconnects a virtual serial port of a powered-on virtual machine from its backing. The virtual device is still present and its backing configuration is unchanged, but from the perspective of the guest operating system, the serial port is not connected to its backing. 
    ///
    ///  For a powered-off virtual machine, the *PATCH /vcenter/vm/{vm}/hardware/serial/{port}* operation may be used to configure the virtual serial port to start in the disconnected state when the virtual machine is powered on.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/serial/{port}?action=disconnect`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Serial_disconnect`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### port
    /// Virtual serial port identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.SerialPort`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual serial port is already disconnected.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not powered on.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual serial port is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn disconnect(
        &self,
        vm: &str,
        port: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/serial/{port}?action=disconnect")
                .path(&vm)
                .path(&port)
                .empty(),
        )
    }

    /// Returns information about a virtual serial port.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/serial/{port}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Serial_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### port
    /// Virtual serial port identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.SerialPort`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified virtual serial port.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual serial port is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(
        &self,
        vm: &str,
        port: &str,
    ) -> C::Output<crate::api::vcenter::vm::hardware::serial::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/serial/{port}")
                .path(&vm)
                .path(&port)
                .json(),
        )
    }

    /// Returns commonly used information about the virtual serial ports belonging to the virtual machine.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/serial`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Serial_list`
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
    /// List of commonly used information about virtual serial ports.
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
    pub fn list(&self, vm: &str) -> C::Output<Vec<crate::api::vcenter::vm::hardware::serial::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/serial")
                .path(&vm)
                .json(),
        )
    }

    /// Updates the configuration of a virtual serial port.
    ///
    /// `PATCH /api/vcenter/vm/{vm}/hardware/serial/{port}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Serial_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### port
    /// Virtual serial port identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.SerialPort`.
    ///
    /// ### body
    /// Specification for updating the virtual serial port.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if one or more of the properties specified in the spec parameter cannot be modified due to the current power state of the virtual machine or the connection state of the virtual serial port.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual serial port is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn update(
        &self,
        vm: &str,
        port: &str,
        body: &crate::api::vcenter::vm::hardware::serial::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/vm/{vm}/hardware/serial/{port}")
                .path(&vm)
                .path(&port)
                .body(&body)
                .empty(),
        )
    }
}

