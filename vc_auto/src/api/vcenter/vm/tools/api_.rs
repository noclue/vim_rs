// Auto-generated API structs

/// The Vcenter.Vm.Tools.Installer (@term service} provides operations to install VMware Tools in the guest operating system.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Installer<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Installer<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Connects the VMware Tools CD installer as a CD-ROM for the guest operating system. On Windows guest operating systems with autorun, this should cause the installer to initiate the Tools installation which will need user input to complete. On other (non-Windows) guest operating systems this will make the Tools installation available, and a a user will need to do guest-specific actions. On Linux, this includes opening an archive and running the installer. To monitor the status of the Tools install, clients should check the version_status and run_state from *GET /vcenter/vm/{vm}/tools*
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `POST /api/vcenter/vm/{vm}/tools/installer?action=connect`
    ///
    /// Operation ID: `Vcenter.Vm.Tools.Installer_connect`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine ID
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not powered on.
    ///
    /// ***Vapi.Std.Errors.AlreadyInDesiredState*** if the VMware Tools CD is already connected.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the Tools installation fails in the guest operating system.
    pub fn connect(&self, vm: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/tools/installer?action=connect")
                .path(&vm)
                .empty(),
        )
    }

    /// Disconnect the VMware Tools installer CD image.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `POST /api/vcenter/vm/{vm}/tools/installer?action=disconnect`
    ///
    /// Operation ID: `Vcenter.Vm.Tools.Installer_disconnect`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine ID
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is not powered on.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn disconnect(&self, vm: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/tools/installer?action=disconnect")
                .path(&vm)
                .empty(),
        )
    }

    /// Get information about the VMware Tools installer.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `GET /api/vcenter/vm/{vm}/tools/installer`
    ///
    /// Operation ID: `Vcenter.Vm.Tools.Installer_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Identifier of the virtual machine.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Returns:
    ///
    /// information about the VMware Tools installer.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::tools::installer::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/tools/installer")
                .path(&vm)
                .json(),
        )
    }
}

