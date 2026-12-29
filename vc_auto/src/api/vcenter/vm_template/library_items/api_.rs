// Auto-generated API structs

/// The Vcenter.VmTemplate.LibraryItems.CheckOuts resource provides operations for managing the checkouts of a library item containing a virtual machine template. This resource provides operations to check out a library item to update the virtual machine template, and to check in the library item when the virtual machine changes are complete.
///
/// This resource was added in __vSphere API 6.9.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct CheckOuts<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> CheckOuts<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Checks in a virtual machine into the library item. This operation updates the library item to contain the virtual machine being checked in as a template. This template becomes the latest version of the library item. The previous virtual machine template contained in the library item is available as a backup and its information can be queried using the Vcenter.VmTemplate.LibraryItems.Versions resource. At most one previous version of a virtual machine template is retained in the library item.
    ///
    /// This operation was added in __vSphere API 6.9.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the parameter templateLibraryItem requires `ContentLibrary.CheckInTemplate`. 
    ///   -  The resource `VirtualMachine` referenced by the parameter vm requires `System.Read`.
    ///
    /// `POST /api/vcenter/vm-template/library-items/{templateLibraryItem}/check-outs/{vm}?action=check-in`
    ///
    /// Operation ID: `Vcenter.VmTemplate.LibraryItems.CheckOuts_checkIn`
    ///
    /// ## Parameters:
    ///
    /// ### template_library_item
    /// Identifier of the content library item in which the virtual machine is checked in.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### vm
    /// Identifier of the virtual machine to check into the library item.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification used to check in the virtual machine into the library item.
    ///
    /// This parameter is currently required. In the future, if this parameter is missing or `null`, the system will apply suitable defaults.
    ///
    ///
    /// ## Returns:
    ///
    /// The new version of the library item.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.content.library.item.Version`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// -  if any of the specified parameters are invalid.
    /// -  if the virtual machine identified by vm was not checked out of the item specified by templateLibraryItem.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the operation cannot be performed because of the virtual machine's current state. For example, if the virtual machine is not powered off.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the item specified by templateLibraryItem does not exist.
    ///
    ///  if the virtual machine specified by vm does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceInaccessible***  if there is an error accessing a file from the virtual machine.
    ///
    /// ***Vapi.Std.Errors.Error***  if the system reports an error while responding to the request.
    pub fn check_in(
        &self,
        template_library_item: &str,
        vm: &str,
        body: Option<&crate::api::vcenter::vm_template::library_items::check_outs::CheckInSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm-template/library-items/{templateLibraryItem}/check-outs/{vm}?action=check-in")
                .path(&template_library_item)
                .path(&vm)
                .body(&body)
                .json(),
        )
    }

    /// Checks out a library item containing a virtual machine template. This operation makes a copy of the source virtual machine template contained in the library item as a virtual machine. The virtual machine is copied with the same storage specification as the source virtual machine template. Changes to the checked out virtual machine do not affect the virtual machine template contained in the library item. To save these changes back into the library item, *POST /vcenter/vm-template/library-items/{templateLibraryItem}/check-outs/{vm}?action=check-in* the virtual machine. To discard the changes, *DELETE /vcenter/vm-template/library-items/{templateLibraryItem}/check-outs/{vm}* the virtual machine.
    ///
    /// This operation was added in __vSphere API 6.9.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the parameter templateLibraryItem requires `ContentLibrary.CheckOutTemplate`. 
    ///   -  The resource `Folder` referenced by the property *Vcenter.VmTemplate.LibraryItems.CheckOuts.PlacementSpec.folder* requires `System.Read`. 
    ///   -  The resource `ResourcePool` referenced by the property *Vcenter.VmTemplate.LibraryItems.CheckOuts.PlacementSpec.resource_pool* requires `System.Read`. 
    ///   -  The resource `HostSystem` referenced by the property *Vcenter.VmTemplate.LibraryItems.CheckOuts.PlacementSpec.host* requires `System.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Vcenter.VmTemplate.LibraryItems.CheckOuts.PlacementSpec.cluster* requires `System.Read`.
    ///
    /// `POST /api/vcenter/vm-template/library-items/{templateLibraryItem}/check-outs?action=check-out`
    ///
    /// Operation ID: `Vcenter.VmTemplate.LibraryItems.CheckOuts_checkOut`
    ///
    /// ## Parameters:
    ///
    /// ### template_library_item
    /// Identifier of the content library item containing the source virtual machine template to be checked out.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### body
    /// Specification used to check out the source virtual machine template as a virtual machine.
    ///
    /// This parameter is currently required. In the future, if this parameter is missing or `null`, the system will apply suitable defaults.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the virtual machine that was checked out of the library item.
    ///
    /// The response will be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists***  if a virtual machine with the name specified by *Vcenter.VmTemplate.LibraryItems.CheckOuts.CheckOutSpec.name* already exists in the folder specified by *Vcenter.VmTemplate.LibraryItems.CheckOuts.PlacementSpec.folder*.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***:
    /// -  if spec contains invalid arguments.
    /// -  if the library item is a member of a subscribed library.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item specified by templateLibraryItem cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceInaccessible***  if there is an error accessing the files of the source virtual machine template contained in the library item specified by templateLibraryItem.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource***  if the limit for the number of virtual machines checked out of a library item (currently 1) has been exceeded.
    ///
    /// ***Vapi.Std.Errors.Error***  if the system reports an error while responding to the request.
    pub fn check_out(
        &self,
        template_library_item: &str,
        body: Option<&crate::api::vcenter::vm_template::library_items::check_outs::CheckOutSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm-template/library-items/{templateLibraryItem}/check-outs?action=check-out")
                .path(&template_library_item)
                .body(&body)
                .json(),
        )
    }

    /// Deletes the checked out virtual machine.
    ///
    /// This operation was added in __vSphere API 6.9.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.Inventory.Delete`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the parameter templateLibraryItem requires `System.Read`.
    ///
    /// `DELETE /api/vcenter/vm-template/library-items/{templateLibraryItem}/check-outs/{vm}`
    ///
    /// Operation ID: `Vcenter.VmTemplate.LibraryItems.CheckOuts_delete`
    ///
    /// ## Parameters:
    ///
    /// ### template_library_item
    /// Identifier of the VM template library item.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### vm
    /// Identifier of the checked out virtual machine to delete.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***  if the virtual machine is not checked out of the library item.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the virtual machine is running (powered on).
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item or virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceBusy***  if the virtual machine is busy performing another operation.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible***  if the virtual machine's configuration state cannot be accessed.
    ///
    /// ***Vapi.Std.Errors.Error***  if the system reports an error while responding to the request.
    pub fn delete(
        &self,
        template_library_item: &str,
        vm: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/vm-template/library-items/{templateLibraryItem}/check-outs/{vm}")
                .path(&template_library_item)
                .path(&vm)
                .empty(),
        )
    }

    /// Returns the information about a checked out virtual machine.
    ///
    /// This operation was added in __vSphere API 6.9.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the parameter templateLibraryItem requires `System.Read`. 
    ///   -  The resource `VirtualMachine` referenced by the parameter vm requires `System.Read`.
    ///
    /// `GET /api/vcenter/vm-template/library-items/{templateLibraryItem}/check-outs/{vm}`
    ///
    /// Operation ID: `Vcenter.VmTemplate.LibraryItems.CheckOuts_get`
    ///
    /// ## Parameters:
    ///
    /// ### template_library_item
    /// Identifier of the VM template library item.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### vm
    /// Identifier of the checked out virtual machine.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about a check out.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the virtual machine is not checked out of the library item.
    ///
    ///  if the library item does not contain a virtual machine template.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item or virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        template_library_item: &str,
        vm: &str,
    ) -> C::Output<crate::api::vcenter::vm_template::library_items::check_outs::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm-template/library-items/{templateLibraryItem}/check-outs/{vm}")
                .path(&template_library_item)
                .path(&vm)
                .json(),
        )
    }

    /// Returns commonly used information about the virtual machines that are checked out of the library item.
    ///
    /// This operation was added in __vSphere API 6.9.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the parameter templateLibraryItem requires `System.Read`.
    ///
    /// `GET /api/vcenter/vm-template/library-items/{templateLibraryItem}/check-outs`
    ///
    /// Operation ID: `Vcenter.VmTemplate.LibraryItems.CheckOuts_list`
    ///
    /// ## Parameters:
    ///
    /// ### template_library_item
    /// Identifier of the VM template library item.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of commonly used information about the check outs.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the library item does not contain a virtual machine template.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, template_library_item: &str) -> C::Output<Vec<crate::api::vcenter::vm_template::library_items::check_outs::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm-template/library-items/{templateLibraryItem}/check-outs")
                .path(&template_library_item)
                .json(),
        )
    }
}

/// The Vcenter.VmTemplate.LibraryItems.Versions resource provides operations for managing the live versions of the virtual machine templates contained in a library item. Live versions include the latest and previous virtual machine templates that are available on disk. As new versions of virtual machine templates are checked in, old versions of virtual machine templates are automatically purged. Currently, at most one previous virtual machine template version is stored.
///
/// This resource was added in __vSphere API 6.9.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Versions<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Versions<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Deletes the virtual machine template contained in the library item at the specified version.
    ///
    /// This operation was added in __vSphere API 6.9.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the parameter templateLibraryItem requires `ContentLibrary.DeleteLibraryItem`. 
    ///   -  The resource `com.vmware.content.library.item.Version` referenced by the parameter version requires `System.Read`.
    ///
    /// `DELETE /api/vcenter/vm-template/library-items/{templateLibraryItem}/versions/{version}`
    ///
    /// Operation ID: `Vcenter.VmTemplate.LibraryItems.Versions_delete`
    ///
    /// ## Parameters:
    ///
    /// ### template_library_item
    /// Identifier of the VM template library item.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### version
    /// Version of the library item to delete.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.Version`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the specified version is the latest version of the library item.
    ///
    ///  if the library item does not contain a virtual machine template.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item or version is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceInaccessible***  if the virtual machine template's configuration state cannot be accessed.
    ///
    /// ***Vapi.Std.Errors.Error***  if the system reports an error while responding to the request.
    pub fn delete(
        &self,
        template_library_item: &str,
        version: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/vm-template/library-items/{templateLibraryItem}/versions/{version}")
                .path(&template_library_item)
                .path(&version)
                .empty(),
        )
    }

    /// Returns information about the live version of a library item containing a virtual machine template.
    ///
    /// This operation was added in __vSphere API 6.9.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the parameter templateLibraryItem requires `System.Read`. 
    ///   -  The resource `com.vmware.content.library.item.Version` referenced by the parameter version requires `System.Read`.
    ///
    /// `GET /api/vcenter/vm-template/library-items/{templateLibraryItem}/versions/{version}`
    ///
    /// Operation ID: `Vcenter.VmTemplate.LibraryItems.Versions_get`
    ///
    /// ## Parameters:
    ///
    /// ### template_library_item
    /// Identifier of the VM template library item.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### version
    /// Version of the library item.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.Version`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified library item version.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the library item does not contain a virtual machine template.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item or version is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        template_library_item: &str,
        version: &str,
    ) -> C::Output<crate::api::vcenter::vm_template::library_items::versions::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm-template/library-items/{templateLibraryItem}/versions/{version}")
                .path(&template_library_item)
                .path(&version)
                .json(),
        )
    }

    /// Returns commonly used information about the live versions of a virtual machine template library item.
    ///
    /// This operation was added in __vSphere API 6.9.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the parameter templateLibraryItem requires `System.Read`.
    ///
    /// `GET /api/vcenter/vm-template/library-items/{templateLibraryItem}/versions`
    ///
    /// Operation ID: `Vcenter.VmTemplate.LibraryItems.Versions_list`
    ///
    /// ## Parameters:
    ///
    /// ### template_library_item
    /// Identifier of the VM template library item.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of commonly used information about the library item versions.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the library item does not contain a virtual machine template.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, template_library_item: &str) -> C::Output<Vec<crate::api::vcenter::vm_template::library_items::versions::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm-template/library-items/{templateLibraryItem}/versions")
                .path(&template_library_item)
                .json(),
        )
    }

    /// Rollbacks a library item containing a virtual machine template to a previous version. The virtual machine template at the specified version becomes the latest virtual machine template with a new version identifier.
    ///
    /// This operation was added in __vSphere API 6.9.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the parameter templateLibraryItem requires `ContentLibrary.CheckInTemplate`. 
    ///   -  The resource `com.vmware.content.library.item.Version` referenced by the parameter version requires `System.Read`.
    ///
    /// `POST /api/vcenter/vm-template/library-items/{templateLibraryItem}/versions/{version}?action=rollback`
    ///
    /// Operation ID: `Vcenter.VmTemplate.LibraryItems.Versions_rollback`
    ///
    /// ## Parameters:
    ///
    /// ### template_library_item
    /// Identifier of the VM template library item.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### version
    /// Version of the library item to rollback.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.Version`.
    ///
    /// ### body
    /// Specification to rollback the library item.
    ///
    /// This parameter is currently required. In the future, if this parameter is missing or `null`, the system will apply suitable defaults.
    ///
    ///
    /// ## Returns:
    ///
    /// The new version of the library item.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.content.library.item.Version`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// -  if the specified version is the latest version of the library item.
    /// -  if the library item does not contain a virtual machine template.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if a virtual machine is checked out of the library item.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item or version is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn rollback(
        &self,
        template_library_item: &str,
        version: &str,
        body: Option<&crate::api::vcenter::vm_template::library_items::versions::RollbackSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm-template/library-items/{templateLibraryItem}/versions/{version}?action=rollback")
                .path(&template_library_item)
                .path(&version)
                .body(&body)
                .json(),
        )
    }
}

