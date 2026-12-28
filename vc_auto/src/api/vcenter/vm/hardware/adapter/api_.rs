// Auto-generated API structs

/// The Vcenter.Vm.Hardware.Adapter.Nvme resource provides operations for configuring the virtual NVMe adapters of a virtual machine.
///
/// This resource was added in __vSphere API 7.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Nvme<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Nvme<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Adds a virtual NVMe adapter to the virtual machine.
    ///
    /// This operation was added in __vSphere API 7.0.0.1__.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/adapter/nvme`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Adapter.Nvme_create`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification for the new virtual NVMe adapter.
    ///
    ///
    /// ## Returns:
    ///
    /// Virtual NVMe adapter identifier.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.NvmeAdapter`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is suspended
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** if the specified NVMe bus or PCI address is in use.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the specified NVMe bus or PCI address is out of bounds.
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
    /// - if the system reports an error while responding to the request.
    /// - if the system reported that the NVMe adapter was created but was unable to confirm the creation because the identifier of the new adapter could not be determined.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if there are no more available NVMe buses on the virtual machine.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::hardware::adapter::nvme::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/adapter/nvme")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }

    /// Removes a virtual NVMe adapter from the virtual machine.
    ///
    /// This operation was added in __vSphere API 7.0.0.1__.
    ///
    /// `DELETE /api/vcenter/vm/{vm}/hardware/adapter/nvme/{adapter}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Adapter.Nvme_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### adapter
    /// Virtual NVMe adapter identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.NvmeAdapter`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is suspended
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual NVMe adapter is not found.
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
        adapter: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/vm/{vm}/hardware/adapter/nvme/{adapter}")
                .path(&vm)
                .path(&adapter)
                .empty(),
        )
    }

    /// Returns information about a virtual NVMe adapter.
    ///
    /// This operation was added in __vSphere API 7.0.0.1__.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/adapter/nvme/{adapter}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Adapter.Nvme_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### adapter
    /// Virtual NVMe adapter identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.NvmeAdapter`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified virtual NVMe adapter.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual NVMe adapter is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(
        &self,
        vm: &str,
        adapter: &str,
    ) -> C::Output<crate::api::vcenter::vm::hardware::adapter::nvme::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/adapter/nvme/{adapter}")
                .path(&vm)
                .path(&adapter)
                .json(),
        )
    }

    /// Returns commonly used information about the virtual NVMe adapters belonging to the virtual machine.
    ///
    /// This operation was added in __vSphere API 7.0.0.1__.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/adapter/nvme`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Adapter.Nvme_list`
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
    /// List of commonly used information about virtual NVMe adapters.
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
    pub fn list(&self, vm: &str) -> C::Output<Vec<crate::api::vcenter::vm::hardware::adapter::nvme::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/adapter/nvme")
                .path(&vm)
                .json(),
        )
    }
}

/// The Vcenter.Vm.Hardware.Adapter.Sata resource provides operations for configuring the virtual SATA adapters of a virtual machine.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Sata<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Sata<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Adds a virtual SATA adapter to the virtual machine.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/adapter/sata`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Adapter.Sata_create`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification for the new virtual SATA adapter.
    ///
    ///
    /// ## Returns:
    ///
    /// Virtual SATA adapter identifier.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.SataAdapter`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is suspended
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** if the specified SATA bus or PCI address is in use.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the specified SATA bus or PCI address is out of bounds.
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
    /// - if the system reports an error while responding to the request.
    /// - if the system reported that the SATA adapter was created but was unable to confirm the creation because the identifier of the new adapter could not be determined.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if there are no more available SATA buses on the virtual machine.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::hardware::adapter::sata::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/adapter/sata")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }

    /// Removes a virtual SATA adapter from the virtual machine.
    ///
    /// `DELETE /api/vcenter/vm/{vm}/hardware/adapter/sata/{adapter}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Adapter.Sata_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### adapter
    /// Virtual SATA adapter identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.SataAdapter`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is suspended
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual SATA adapter is not found.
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
        adapter: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/vm/{vm}/hardware/adapter/sata/{adapter}")
                .path(&vm)
                .path(&adapter)
                .empty(),
        )
    }

    /// Returns information about a virtual SATA adapter.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/adapter/sata/{adapter}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Adapter.Sata_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### adapter
    /// Virtual SATA adapter identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.SataAdapter`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified virtual SATA adapter.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual SATA adapter is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(
        &self,
        vm: &str,
        adapter: &str,
    ) -> C::Output<crate::api::vcenter::vm::hardware::adapter::sata::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/adapter/sata/{adapter}")
                .path(&vm)
                .path(&adapter)
                .json(),
        )
    }

    /// Returns commonly used information about the virtual SATA adapters belonging to the virtual machine.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/adapter/sata`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Adapter.Sata_list`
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
    /// List of commonly used information about virtual SATA adapters.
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
    pub fn list(&self, vm: &str) -> C::Output<Vec<crate::api::vcenter::vm::hardware::adapter::sata::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/adapter/sata")
                .path(&vm)
                .json(),
        )
    }
}

/// The Vcenter.Vm.Hardware.Adapter.Scsi resource provides operations for configuring the virtual SCSI adapters of a virtual machine.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Scsi<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Scsi<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Adds a virtual SCSI adapter to the virtual machine.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware/adapter/scsi`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Adapter.Scsi_create`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification for the new virtual SCSI adapter.
    ///
    ///
    /// ## Returns:
    ///
    /// Virtual SCSI adapter identifier.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.ScsiAdapter`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is suspended
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** if the specified SCSI bus is in use.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the specified SATA bus or PCI address is out of bounds.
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
    /// - if the system reported that the SCSI adapter was created but was unable to confirm the creation because the identifier of the new adapter could not be determined.
    /// - if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if there are no more available SCSI buses on the virtual machine.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::hardware::adapter::scsi::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware/adapter/scsi")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }

    /// Removes a virtual SCSI adapter from the virtual machine.
    ///
    /// `DELETE /api/vcenter/vm/{vm}/hardware/adapter/scsi/{adapter}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Adapter.Scsi_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### adapter
    /// Virtual SCSI adapter identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.ScsiAdapter`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is suspended
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual SCSI adapter is not found.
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
        adapter: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/vm/{vm}/hardware/adapter/scsi/{adapter}")
                .path(&vm)
                .path(&adapter)
                .empty(),
        )
    }

    /// Returns information about a virtual SCSI adapter.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/adapter/scsi/{adapter}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Adapter.Scsi_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### adapter
    /// Virtual SCSI adapter identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.ScsiAdapter`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified virtual SCSI adapter.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual SCSI adapter is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(
        &self,
        vm: &str,
        adapter: &str,
    ) -> C::Output<crate::api::vcenter::vm::hardware::adapter::scsi::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/adapter/scsi/{adapter}")
                .path(&vm)
                .path(&adapter)
                .json(),
        )
    }

    /// Returns commonly used information about the virtual SCSI adapters belonging to the virtual machine.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware/adapter/scsi`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Adapter.Scsi_list`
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
    /// List of commonly used information about virtual SCSI adapters.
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
    pub fn list(&self, vm: &str) -> C::Output<Vec<crate::api::vcenter::vm::hardware::adapter::scsi::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware/adapter/scsi")
                .path(&vm)
                .json(),
        )
    }

    /// Updates the configuration of a virtual SCSI adapter.
    ///
    /// `PATCH /api/vcenter/vm/{vm}/hardware/adapter/scsi/{adapter}`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware.Adapter.Scsi_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### adapter
    /// Virtual SCSI adapter identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.ScsiAdapter`.
    ///
    /// ### body
    /// Specification for updating the virtual SCSI adapter.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if one or more of the properties specified in the spec parameter cannot be modified due to the current power state of the virtual machine or the connection state of the virtual SCSI adapter.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual SCSI adapter is not found.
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
        adapter: &str,
        body: &crate::api::vcenter::vm::hardware::adapter::scsi::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/vm/{vm}/hardware/adapter/scsi/{adapter}")
                .path(&vm)
                .path(&adapter)
                .body(&body)
                .empty(),
        )
    }
}

