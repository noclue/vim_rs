// Auto-generated API structs

/// The Vcenter.Vm.Guest.Filesystem.Directories resource provides operations to manage directories in the guest filesystem.
///
/// This resource was added in __vSphere API 7.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Directories<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Directories<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a directory in the guest operating system. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Modify`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/filesystem/directories?action=create`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Filesystem.Directories_create`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual Machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    /// ### path
    /// The complete path to the directory to be created.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if path already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if path is too long. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not running.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware Tools in the guest operating system.
    /// - if the operation is disabled by the VMware Tools in the guest operating system.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials object was not valid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if path cannot be created because the guest authentication will not allow the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if path does not exist and createParents is not set. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware Tools is not running.
    pub fn create(
        &self,
        vm: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
        path: &str,
        options: &crate::api::vcenter::vm::guest::filesystem::directories::CreateOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/filesystem/directories?action=create")
                .path(&vm)
                .field("credentials", &credentials)
                .field("path", &path)
                .field("create_parents", &options.create_parents)
                .empty(),
        )
    }

    /// Creates a temporary directory. 
    ///
    ///  Creates a new unique temporary directory for the user to use as needed. The guest operating system may clean up the directory after a guest specific amount of time if parentPath is not set, or the user can remove the directory when no longer needed. 
    ///
    ///  The new directory name will be created in a guest-specific format using prefix, a guest generated string and suffix in parentPath. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Modify`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/filesystem/directories?action=createTemporary`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Filesystem.Directories_createTemporary`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual Machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    /// ### prefix
    /// The prefix to be given to the new temporary directory.
    ///
    /// ### suffix
    /// The suffix to be given to the new temporary directory.
    ///
    ///
    /// ## Returns:
    ///
    /// The absolute path of the temporary directory that is created.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// - if parentPath is not a directory. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    /// - if parentPath is too long. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not running.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware Tools in the guest operating system.
    /// - if the operation is disabled by the VMware Tools in the guest operating system.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials object was not valid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if parentPath cannot be accessed.
    ///
    /// if a file cannot be created because the guest authentication will not allow the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if parentPath is set and does not exist. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware Tools is not running.
    pub fn create_temporary(
        &self,
        vm: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
        prefix: &str,
        suffix: &str,
        options: &crate::api::vcenter::vm::guest::filesystem::directories::CreateTemporaryOptions,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/filesystem/directories?action=createTemporary")
                .path(&vm)
                .field("credentials", &credentials)
                .field("prefix", &prefix)
                .field("suffix", &suffix)
                .field("parent_path", &options.parent_path)
                .json(),
        )
    }

    /// Deletes a directory in the guest operating system. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Modify`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/filesystem/directories?action=delete`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Filesystem.Directories_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual Machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    /// ### path
    /// The complete path to the directory to be deleted.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// - if path is not a directory. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    /// - if path is too long. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not running.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** if path has content and recursive is missing or `null`.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware Tools in the guest operating system.
    /// - if the operation is disabled by the VMware Tools in the guest operating system.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials object was not valid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if path cannot be accessed.
    ///
    /// if path cannot be deleted because the guest authentication will not allow the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if path is not found. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware Tools is not running.
    pub fn delete(
        &self,
        vm: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
        path: &str,
        options: &crate::api::vcenter::vm::guest::filesystem::directories::DeleteOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/filesystem/directories?action=delete")
                .path(&vm)
                .field("credentials", &credentials)
                .field("path", &path)
                .field("recursive", &options.recursive)
                .empty(),
        )
    }

    /// Renames a directory in the guest. 
    ///
    ///  Renames the directory, or copies and deletes the old contents as required by the underlying filesystem. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Modify`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/filesystem/directories?action=move`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Filesystem.Directories_move`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual Machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    /// ### path
    /// The complete path to the directory to be moved.
    ///
    /// ### new_path
    /// The complete path to where the directory is moved or its new name. It cannot be a path to an existing directory or an existing file.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if newPath already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***:
    /// - if path is not a directory. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    /// - if path is too long. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    /// - if newPath is too long. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not running.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware Tools in the guest operating system.
    /// - if the operation is disabled by the VMware Tools in the guest operating system.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials object was not valid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if a path cannot be accessed.
    ///
    /// if a path cannot be renamed or moved because the guest authentication will not allow the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if path is not found. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// if the parent directory of newPath does not exist. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware Tools is not running.
    pub fn r#move(
        &self,
        vm: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
        path: &str,
        new_path: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/filesystem/directories?action=move")
                .path(&vm)
                .field("credentials", &credentials)
                .field("path", &path)
                .field("new_path", &new_path)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.Guest.Filesystem.Files resource provides operations to manage the files in the guest filesystem.
///
/// This resource was added in __vSphere API 7.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Files<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Files<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a temporary file. 
    ///
    ///  Creates a new unique temporary file for the user to use as needed. The user is responsible for removing it when it is no longer needed. 
    ///
    ///  The new file name will be created in a guest-specific format using prefix, a guest generated string and suffix in parentPath. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Modify`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/filesystem/files?action=createTemporary`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Filesystem.Files_createTemporary`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual Machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    /// ### prefix
    /// The prefix to be given to the new temporary file.
    ///
    /// ### suffix
    /// The suffix to be given to the new temporary file.
    ///
    ///
    /// ## Returns:
    ///
    /// The absolute path of the temporary file that is created.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// - if parentPath is set and is not a directory. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    /// - if parentPath is too long. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not running.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware Tools in the guest operating system.
    /// - if the operation is disabled by the VMware Tools in the guest operating system.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials object was not valid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if parentPath cannot be accessed.
    ///
    /// if a file cannot be created because the guest authentication will not allow the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if parentPath is set and does not exist. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware Tools is not running.
    pub fn create_temporary(
        &self,
        vm: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
        prefix: &str,
        suffix: &str,
        options: &crate::api::vcenter::vm::guest::filesystem::files::CreateTemporaryOptions,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/filesystem/files?action=createTemporary")
                .path(&vm)
                .field("credentials", &credentials)
                .field("prefix", &prefix)
                .field("suffix", &suffix)
                .field("parent_path", &options.parent_path)
                .json(),
        )
    }

    /// Deletes a file in the guest operating system 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Modify`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/filesystem/files/{path}?action=delete`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Filesystem.Files_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual Machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### path
    /// The complete path to the file or symbolic link to be deleted.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// - if path is not a file. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    /// - if path is too long. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not running.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware Tools in the guest operating system.
    /// - if the operation is disabled by the VMware Tools in the guest operating system.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials object was not valid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if path cannot be accessed.
    ///
    /// if path cannot be deleted because the guest authentication will not allow the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if path is not found. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware Tools is not running.
    pub fn delete(
        &self,
        vm: &str,
        path: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/filesystem/files/{path}?action=delete")
                .path(&vm)
                .path(&path)
                .field("credentials", &credentials)
                .empty(),
        )
    }

    /// Returns information about a file or directory in the guest. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Query`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/filesystem/files/{path}?action=get`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Filesystem.Files_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual Machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### path
    /// The complete path to the file.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    ///
    /// ## Returns:
    ///
    /// *Vcenter.Vm.Guest.Filesystem.Files.Info* object containing information for the file.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if path is too long. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not running.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware Tools in the guest operating system.
    /// - if the operation is disabled by the VMware Tools in the guest operating system.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials object was not valid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if path cannot be accessed.
    ///
    /// if path cannot be listed because the guest authentication will not allow the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if path is not found. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware Tools is not running.
    pub fn get(
        &self,
        vm: &str,
        path: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
    ) -> C::Output<crate::api::vcenter::vm::guest::filesystem::files::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/filesystem/files/{path}?action=get")
                .path(&vm)
                .path(&path)
                .field("credentials", &credentials)
                .json(),
        )
    }

    /// Returns information about files and directories in the guest. 
    ///
    ///  Files are returned in operating system-specific (inode) order. If the directory is modified between queries, missing or duplicate results can occur. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Query`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/filesystem/files?action=list`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Filesystem.Files_list`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual Machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    /// ### path
    /// The complete path to the directory or file to query.
    ///
    ///
    /// ## Returns:
    ///
    /// A *Vcenter.Vm.Guest.Filesystem.Files.ListResult* object containing information for all the matching files in filter and the total number of files that can be returned.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if path is too long. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not running.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware Tools in the guest operating system.
    /// - if the operation is disabled by the VMware Tools in the guest operating system.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials object was not valid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if path cannot be accessed.
    ///
    /// if path cannot be listed because the guest authentication will not allow the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if path is not found. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware Tools is not running.
    pub fn list(
        &self,
        vm: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
        path: &str,
        options: &crate::api::vcenter::vm::guest::filesystem::files::ListOptions,
    ) -> C::Output<crate::api::vcenter::vm::guest::filesystem::files::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/filesystem/files?action=list")
                .path(&vm)
                .field("credentials", &credentials)
                .field("path", &path)
                .field("iteration", &options.iteration)
                .field("filter", &options.filter)
                .json(),
        )
    }

    /// Renames a file in the guest. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Modify`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/filesystem/files?action=move`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Filesystem.Files_move`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual Machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    /// ### path
    /// The complete path to the original file or symbolic link to be moved.
    ///
    /// ### new_path
    /// The complete path to the new file. It cannot be a path to an existing directory.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if the newPath already exists and overwrite is false.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***:
    /// - if path is not a file. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    /// - if path is too long. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    /// - if newPath is too long. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine not running.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware Tools in the guest operating system.
    /// - if the operation is disabled by the VMware Tools in the guest operating system.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials object was not valid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if a path cannot be accessed.
    ///
    /// if a path cannot be renamed because the guest authentication will not allow the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if path does not exist. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// if the parent directory of newPath does not exist. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware Tools is not running.
    pub fn r#move(
        &self,
        vm: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
        path: &str,
        new_path: &str,
        options: &crate::api::vcenter::vm::guest::filesystem::files::MoveOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/filesystem/files?action=move")
                .path(&vm)
                .field("credentials", &credentials)
                .field("path", &path)
                .field("new_path", &new_path)
                .field("overwrite", &options.overwrite)
                .empty(),
        )
    }

    /// Changes the file attributes of a specified file or directory inside the guest. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Modify`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/filesystem/files?action=update`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Filesystem.Files_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual Machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    /// ### path
    /// The complete path to the file or directory to be changed in the guest. If the file points to an symbolic link, then the attributes of the target file are changed.
    ///
    /// ### file_attributes
    /// File attributes used for updating an existing file with *POST /vcenter/vm/{vm}/guest/filesystem/files?action=update*
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// - if fileAttributes does not apply to the guest operating system.
    /// - if path is not a file. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    /// - if path is too long. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not running.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware Tools in the guest operating system.
    /// - if the operation is disabled by the VMware Tools in the guest operating system.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials object was not valid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if path cannot be accessed.
    ///
    /// if path cannot be updated because the guest authentication will not allow the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if path is not found. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware Tools is not running.
    pub fn update(
        &self,
        vm: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
        path: &str,
        file_attributes: &crate::api::vcenter::vm::guest::filesystem::files::FileAttributesUpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/filesystem/files?action=update")
                .path(&vm)
                .field("credentials", &credentials)
                .field("path", &path)
                .field("file_attributes", &file_attributes)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.Guest.Filesystem.Transfers resource provides operations to copy files into and out of the guest file system.
///
/// This resource was added in __vSphere API 7.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Transfers<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Transfers<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Initiates an operation to transfer a file to or from the guest. 
    ///
    ///  If the power state of the Virtual Machine is changed when the file transfer is in progress, or the Virtual Machine is migrated, then the transfer operation is aborted. 
    ///
    ///  When transferring a file into the guest and overwriting an existing file, the old file attributes are not preserved. 
    ///
    ///  In order to ensure a secure connection to the host when transferring a file using HTTPS, the X.509 certificate for the host must be used to authenticate the remote end of the connection. The certificate of the host that the virtual machine is running on can be retrieved using the following fields: XXX insert link to certificate in Host config XXX 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Modify`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/filesystem?action=create`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Filesystem.Transfers_create`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual Machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    /// ### spec
    /// The Vcenter.Vm.Guest.Filesystem.Transfers.CreateSpec schema describes the details of a file transfer operation.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    ///
    /// ## Returns:
    ///
    /// The URL to which the user has to send an HTTP request. The URL will become invalid once a successful request is sent. If the file is being transferred from the guest, an HTTP GET should be used. If the file is being transferred to the guest, HTTP PUT should be used.   
    ///  The URL is valid only for 10 minutes from the time it is generated. The URL becomes invalid whenever the virtual machine is powered off, suspended, unregistered or migrated to a new host. The host part of the URL is returned as __*__ if the hostname to be used is the name of the server to which the call was made. For example, if the call is made to __esx-svr-1.domain1.com__, and the file is available for download from https://esx-svr-1.domain1.com/guestFile?id=1&token=1234, the URL returned may be https://&#42;/guestFile?id=1&token=1234. The client replaces the asterisk with the server name on which it invoked the call.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if *Vcenter.Vm.Guest.Filesystem.Transfers.CreateSpec.path* in spec exists and *Vcenter.Vm.Guest.Filesystem.Transfers.FileCreationAttributes.overwrite* is false when transferring a file to the guest.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***:
    /// - if *Vcenter.Vm.Guest.Filesystem.Transfers.CreateSpec.path* in spec is not a file. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    /// - if *Vcenter.Vm.Guest.Filesystem.Transfers.CreateSpec.path* in spec is too long. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not running.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware Tools in the guest OS.
    /// - if the operation is disabled by the VMware Tools in the guest OS.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials object was not valid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if *Vcenter.Vm.Guest.Filesystem.Transfers.CreateSpec.path* in spec cannot be accessed.
    ///
    /// if *Vcenter.Vm.Guest.Filesystem.Transfers.CreateSpec.path* in spec cannot be copied because the guest authentication will not allow the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if *Vcenter.Vm.Guest.Filesystem.Transfers.CreateSpec.path* in spec is not found. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if is insufficient space for the new file when transferring a file to the guest.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware Tools is not running.
    pub fn create(
        &self,
        vm: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
        spec: &crate::api::vcenter::vm::guest::filesystem::transfers::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/filesystem?action=create")
                .path(&vm)
                .field("credentials", &credentials)
                .field("spec", &spec)
                .json(),
        )
    }
}

