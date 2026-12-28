// Auto-generated API structs

/// The Vcenter.VmTemplate.LibraryItems resource provides operations to deploy virtual machines from library items containing virtual machine templates, as well as operations to create library items containing virtual machine templates. 
///
///  The Vcenter.VmTemplate.LibraryItems resource also provides an operation to retrieve information about the template contained in the library item.
///
/// This resource was added in __vSphere API 6.8__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LibraryItems<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LibraryItems<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a library item in content library from a virtual machine. 
    ///
    ///  This operation creates a library item in content library whose content is a virtual machine template created from the source virtual machine, using the supplied create specification. The virtual machine template is stored in a newly created library item.
    ///
    /// This operation was added in __vSphere API 6.8__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.content.Library` referenced by the property *Vcenter.VmTemplate.LibraryItems.CreateSpec.library* requires `ContentLibrary.AddLibraryItem`. 
    ///   -  The resource `VirtualMachine` referenced by the property *Vcenter.VmTemplate.LibraryItems.CreateSpec.source_vm* requires `System.Read`. 
    ///   -  The resource `Datastore` referenced by the property *Vcenter.VmTemplate.LibraryItems.CreateSpecVmHomeStorage.datastore* requires `System.Read`. 
    ///   -  The resource `com.vmware.spbm.StorageProfile` referenced by the property *Vcenter.VmTemplate.LibraryItems.CreateSpecVmHomeStoragePolicy.policy* requires `System.Read`. 
    ///   -  The resource `Datastore` referenced by the property *Vcenter.VmTemplate.LibraryItems.CreateSpecDiskStorage.datastore* requires `System.Read`. 
    ///   -  The resource `com.vmware.spbm.StorageProfile` referenced by the property *Vcenter.VmTemplate.LibraryItems.CreateSpecDiskStoragePolicy.policy* requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.vm.hardware.Disk` referenced by the map key of property *Vcenter.VmTemplate.LibraryItems.CreateSpec.disk_storage_overrides* requires `System.Read`. 
    ///   -  The resource `Folder` referenced by the property *Vcenter.VmTemplate.LibraryItems.CreatePlacementSpec.folder* requires `System.Read`. 
    ///   -  The resource `ResourcePool` referenced by the property *Vcenter.VmTemplate.LibraryItems.CreatePlacementSpec.resource_pool* requires `System.Read`. 
    ///   -  The resource `HostSystem` referenced by the property *Vcenter.VmTemplate.LibraryItems.CreatePlacementSpec.host* requires `System.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Vcenter.VmTemplate.LibraryItems.CreatePlacementSpec.cluster* requires `System.Read`.
    ///
    /// `POST /api/vcenter/vm-template/library-items`
    ///
    /// Operation ID: `Vcenter.VmTemplate.LibraryItems_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// information used to create the library item from the source virtual machine.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the newly created library item.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists***  if an entity with the name specified by *Vcenter.VmTemplate.LibraryItems.CreateSpec.name* already exists in the folder specified by *Vcenter.VmTemplate.LibraryItems.CreatePlacementSpec.folder*.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***  if *Vcenter.VmTemplate.LibraryItems.CreateSpec* contains invalid arguments.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the operation cannot be performed because of the source virtual machine's current state.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse***  if the source virtual machine is busy.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the source virtual machine specified by *Vcenter.VmTemplate.LibraryItems.CreateSpec.source_vm* does not exist.
    ///
    ///  if the library specified by *Vcenter.VmTemplate.LibraryItems.CreateSpec.library* does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error***  if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible***  if there was an error accessing a file from the source virtual machine.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource***  if any of the resources needed to create the virtual machine template could not be allocated.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if any of the services involved in the operation are unavailable.
    pub fn create(
        &self,
        body: &crate::api::vcenter::vm_template::library_items::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm-template/library-items")
                .body(&body)
                .json(),
        )
    }

    /// Deploys a virtual machine as a copy of the source virtual machine template contained in the library item specified by templateLibraryItem. It uses the deployment specification in spec. 
    ///
    ///  If *Vcenter.VmTemplate.LibraryItems.DeploySpec.powered_on* and/or *Vcenter.VmTemplate.LibraryItems.DeploySpec.guest_customization* are specified, the server triggers the power on and/or guest customization operations, which are executed asynchronously.
    ///
    /// This operation was added in __vSphere API 6.8__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the parameter templateLibraryItem requires `VirtualMachine.Provisioning.DeployTemplate`. 
    ///   -  The resource `Datastore` referenced by the property *Vcenter.VmTemplate.LibraryItems.DeploySpecVmHomeStorage.datastore* requires `System.Read`. 
    ///   -  The resource `com.vmware.spbm.StorageProfile` referenced by the property *Vcenter.VmTemplate.LibraryItems.DeploySpecVmHomeStoragePolicy.policy* requires `System.Read`. 
    ///   -  The resource `Datastore` referenced by the property *Vcenter.VmTemplate.LibraryItems.DeploySpecDiskStorage.datastore* requires `System.Read`. 
    ///   -  The resource `com.vmware.spbm.StorageProfile` referenced by the property *Vcenter.VmTemplate.LibraryItems.DeploySpecDiskStoragePolicy.policy* requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.vm.hardware.Disk` referenced by the map key of property *Vcenter.VmTemplate.LibraryItems.DeploySpec.disk_storage_overrides* requires `System.Read`. 
    ///   -  The resource `Folder` referenced by the property *Vcenter.VmTemplate.LibraryItems.DeployPlacementSpec.folder* requires `System.Read`. 
    ///   -  The resource `ResourcePool` referenced by the property *Vcenter.VmTemplate.LibraryItems.DeployPlacementSpec.resource_pool* requires `System.Read`. 
    ///   -  The resource `HostSystem` referenced by the property *Vcenter.VmTemplate.LibraryItems.DeployPlacementSpec.host* requires `System.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Vcenter.VmTemplate.LibraryItems.DeployPlacementSpec.cluster* requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.vm.hardware.Ethernet` referenced by the map key of property *Vcenter.VmTemplate.LibraryItems.HardwareCustomizationSpec.nics* requires `System.Read`. 
    ///   -  The resource `Network` referenced by the property *Vcenter.VmTemplate.LibraryItems.EthernetUpdateSpec.network* requires `System.Read`. 
    ///   -  The resource `Folder` referenced by the property *Vcenter.VmTemplate.LibraryItems.EthernetUpdateSpec.subnet* requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.vm.hardware.Disk` referenced by the property *Vcenter.VmTemplate.LibraryItems.HardwareCustomizationSpec.disks_to_remove* requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.vm.hardware.Disk` referenced by the map key of property *Vcenter.VmTemplate.LibraryItems.HardwareCustomizationSpec.disks_to_update* requires `System.Read`.
    ///
    /// `POST /api/vcenter/vm-template/library-items/{templateLibraryItem}?action=deploy`
    ///
    /// Operation ID: `Vcenter.VmTemplate.LibraryItems_deploy`
    ///
    /// ## Parameters:
    ///
    /// ### template_library_item
    /// identifier of the content library item containing the source virtual machine template to be deployed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### body
    /// specification of how the virtual machine should be deployed.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the deployed virtual machine.
    ///
    /// The response will be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists***  if a virtual machine with the name specified by *Vcenter.VmTemplate.LibraryItems.DeploySpec.name* already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***  if spec contains invalid arguments.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if either a specified host or a specified datastore is in an invalid state for the deployment, such as maintenance mode.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item specified by templateLibraryItem cannot be found.
    ///
    ///  if any resource specified by a property of the *Vcenter.VmTemplate.LibraryItems.DeploySpec* schema, specified by spec cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error***  if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible***:
    /// -  if there was an error accessing the source virtual machine template contained in the library item specified by templateLibraryItem.
    /// -  if there an error accessing any of the resources specified in the spec.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource***  if there was an error in allocating any of the resources required by the operation.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if any of the services involved in the operation are unavailable.
    pub fn deploy(
        &self,
        template_library_item: &str,
        body: &crate::api::vcenter::vm_template::library_items::DeploySpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm-template/library-items/{templateLibraryItem}?action=deploy")
                .path(&template_library_item)
                .body(&body)
                .json(),
        )
    }

    /// Returns information about a virtual machine template contained in the library item specified by templateLibraryItem
    ///
    /// This operation was added in __vSphere API 6.8__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the parameter templateLibraryItem requires `System.Read`.
    ///
    /// `GET /api/vcenter/vm-template/library-items/{templateLibraryItem}`
    ///
    /// Operation ID: `Vcenter.VmTemplate.LibraryItems_get`
    ///
    /// ## Parameters:
    ///
    /// ### template_library_item
    /// identifier of the library item containing the virtual machine template.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the virtual machine template item contained in the library item.
    ///
    /// If missing or `null`, the library item specified by templateLibraryItem does not contain a virtual machine template.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item could not be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error***  if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible***  if the virtual machine template's configuration state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if any of the services involved in the operation are unavailable.
    pub fn get(&self, template_library_item: &str) -> C::Output<Option<crate::api::vcenter::vm_template::library_items::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm-template/library-items/{templateLibraryItem}")
                .path(&template_library_item)
                .json(),
        )
    }
}

