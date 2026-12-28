// Auto-generated API structs

/// Provides an interface to mount and unmount an ISO image on a virtual machine. 
///
///  This is an API that will let its client mount or unmount an ISO image on a virtual machine as a CD-ROM. 
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Image<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Image<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Mounts an ISO image from a content library on a virtual machine.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.Config.AddRemoveDevice`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the parameter libraryItem requires `ContentLibrary.DownloadSession`.
    ///
    /// `POST /api/vcenter/iso/image?action=mount`
    ///
    /// Operation ID: `Vcenter.Iso.Image_mount`
    ///
    /// ## Parameters:
    ///
    /// ### library_item
    /// The identifier of the library item having the ISO image to mount on the virtual machine.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### vm
    /// The identifier of the virtual machine where the specified ISO image will be mounted.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Returns:
    ///
    /// The identifier of the newly created virtual CD-ROM backed by the specified ISO image.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Cdrom`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If no .iso file is present on the library item.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** When the operation is not allowed on the virtual machine in its current state.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If either vm or the libraryItem is not found.
    ///
    /// ***500 Vapi.Std.Errors.ResourceInaccessible***: Error!
    pub fn mount(
        &self,
        library_item: &str,
        vm: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/iso/image?action=mount")
                .field("library_item", &library_item)
                .field("vm", &vm)
                .json(),
        )
    }

    /// Unmounts a previously mounted CD-ROM using an ISO image as a backing.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.Config.AddRemoveDevice`. 
    ///   -  The resource `com.vmware.vcenter.vm.hardware.Cdrom` referenced by the parameter cdrom requires `System.Read`.
    ///
    /// `POST /api/vcenter/iso/image?action=unmount`
    ///
    /// Operation ID: `Vcenter.Iso.Image_unmount`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// The identifier of the virtual machine from which to unmount the virtual CD-ROM.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### cdrom
    /// The device identifier of the CD-ROM.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.hardware.Cdrom`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: When the operation is not allowed on the virtual machine in its current state.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the virtual machine identified by vm is not found or the cdrom does not identify a virtual CD-ROM in the virtual machine.
    pub fn unmount(
        &self,
        vm: &str,
        cdrom: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/iso/image?action=unmount")
                .field("vm", &vm)
                .field("cdrom", &cdrom)
                .empty(),
        )
    }
}

