// Auto-generated API structs

/// The Vcenter.Vm.DataSets resource provides operations for sharing information between a virtual machine and its guest operating system. 
///
///  See the VMware Guest SDK Programming Guide for details on using DataSets from within a virtual machine. 
///
///  Information is grouped into data sets, each of which contains key-value entries comprising the data. It's expected that each application using the service will have at least one unique data set in which to store its data to avoid conflict with other applications. Each data set has attributes defining its access control and interoperability configuration. 
///
///  It's not recommended that sensitive data (for example, passwords or private keys) be stored in plain-text. The data will be visible to other applications, running both on the management network and within the guest. The data can also be exposed by backups or templates. 
///
///  Data set support requires the virtual machine be at virtual hardware version *Vcenter.Vm.Hardware.Version.VMX_20* or later. 
///
///  Data sets should only be modified by the application that creates them. Otherwise the application may stop working.
///
/// This resource was added in __vSphere API 8.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct DataSets<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> DataSets<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a new data set.
    ///
    /// This operation was added in __vSphere API 8.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.DataSets.DataSetCreate`.
    ///
    /// `POST /api/vcenter/vm/{vm}/data-sets`
    ///
    /// Operation ID: `Vcenter.Vm.DataSets_create`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Identifier of the virtual machine.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification of the data set to be created.
    ///
    ///
    /// ## Returns:
    ///
    /// The identifier of the new data set.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.vm.DataSet`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if the data set with the same name already exists.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the specification is incorrect.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is in a state that doesn't allow modifications, for example suspended.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the virtual hardware version of the virtual machine does not support DataSets
    /// - if the ESXi host version does not support DataSets
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the new data set requires more resources than are available.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::data_sets::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/data-sets")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }

    /// Delete a data set.
    ///
    /// This operation was added in __vSphere API 8.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.DataSets.DataSetDelete`.
    ///
    /// `DELETE /api/vcenter/vm/{vm}/data-sets/{dataSet}`
    ///
    /// Operation ID: `Vcenter.Vm.DataSets_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Identifier of the virtual machine.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### data_set
    /// Identifier of the data set to be deleted.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.DataSet`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is in a state that doesn't allow modifications, for example suspended.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** if the data set is not empty and force is not set.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the virtual hardware version of the virtual machine does not support DataSets
    /// - if the ESXi host version does not support DataSets
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if the data set is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn delete(
        &self,
        vm: &str,
        data_set: &str,
        options: &crate::api::vcenter::vm::data_sets::DeleteOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/vm/{vm}/data-sets/{dataSet}")
                .path(&vm)
                .path(&data_set)
                .query("force", &options.force)
                .empty(),
        )
    }

    /// Returns information describing a data set.
    ///
    /// This operation was added in __vSphere API 8.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.DataSets.DataSetGet`.
    ///
    /// `GET /api/vcenter/vm/{vm}/data-sets/{dataSet}`
    ///
    /// Operation ID: `Vcenter.Vm.DataSets_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Identifier of the virtual machine.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### data_set
    /// Identifier of the data set to be queried.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.DataSet`.
    ///
    ///
    /// ## Returns:
    ///
    /// Details about the data set.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the virtual hardware version of the virtual machine does not support DataSets
    ///
    /// if the ESXi host version does not support DataSets
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if the data set is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(
        &self,
        vm: &str,
        data_set: &str,
    ) -> C::Output<crate::api::vcenter::vm::data_sets::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/data-sets/{dataSet}")
                .path(&vm)
                .path(&data_set)
                .json(),
        )
    }

    /// Lists the data sets of a virtual machine.
    ///
    /// This operation was added in __vSphere API 8.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.DataSets.DataSetList`.
    ///
    /// `GET /api/vcenter/vm/{vm}/data-sets`
    ///
    /// Operation ID: `Vcenter.Vm.DataSets_list`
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
    /// The list of data sets.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the virtual hardware version of the virtual machine does not support DataSets
    ///
    /// if the ESXi host version does not support DataSets
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(&self, vm: &str) -> C::Output<Vec<crate::api::vcenter::vm::data_sets::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/data-sets")
                .path(&vm)
                .json(),
        )
    }

    /// Modifies the attributes of a data set.
    ///
    /// This operation was added in __vSphere API 8.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.DataSets.DataSetUpdate`.
    ///
    /// `PATCH /api/vcenter/vm/{vm}/data-sets/{dataSet}`
    ///
    /// Operation ID: `Vcenter.Vm.DataSets_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Identifier of the virtual machine.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### data_set
    /// Identifier of the data set to be queried.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.DataSet`.
    ///
    /// ### body
    /// new attributes of the data set. Data sets should only be modified by the application that creates them. Otherwise the application may stop working.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if any of the new attributes are invalid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is in a state that doesn't allow modification, for example suspended.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the virtual hardware version of the virtual machine does not support DataSets
    /// - if the ESXi host version does not support DataSets
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if the data set is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the new data set attributes requires more resources than are available.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn update(
        &self,
        vm: &str,
        data_set: &str,
        body: &crate::api::vcenter::vm::data_sets::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/vm/{vm}/data-sets/{dataSet}")
                .path(&vm)
                .path(&data_set)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.EvcMode resource provides operations to manage the com.vmware.evc_mode.EvcMode settings of a virtual machine.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct EvcMode<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> EvcMode<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get the EvcMode set for a VM.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `System.Read`.
    ///
    /// `GET /api/vcenter/vm/{vm}/evc-mode`
    ///
    /// Operation ID: `Vcenter.Vm.EvcMode_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// The identifier of the VM.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Returns:
    ///
    /// The EvcMode of the VM.
    ///
    /// If missing or `null`, then no EvcMode is set on the VM.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the correct privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified VM is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::evc_mode::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/evc-mode")
                .path(&vm)
                .json(),
        )
    }

    /// Set the EvcMode for a VM.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.Config.Settings`.
    ///
    /// `PUT /api/vcenter/vm/{vm}/evc-mode?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Vm.EvcMode_set$Task`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// The identifier for the VM.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Information about how to enable EvcMode for the VM.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if there are any errors in the input.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the correct privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified VM is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn set_task(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::evc_mode::SetSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/vm/{vm}/evc-mode?vmw-task=true")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }
}

/// The Vcenter.Vm.Hardware resource provides operations for configuring the virtual hardware of a virtual machine.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Hardware<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Hardware<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the virtual hardware settings of a virtual machine.
    ///
    /// `GET /api/vcenter/vm/{vm}/hardware`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware_get`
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
    /// Virtual hardware settings of the virtual machine.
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
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::hardware::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/hardware")
                .path(&vm)
                .json(),
        )
    }

    /// Updates the virtual hardware settings of a virtual machine.
    ///
    /// `PATCH /api/vcenter/vm/{vm}/hardware`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification for updating the virtual hardware settings of the virtual machine.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual machine is already configured for the desired hardware version.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the requested virtual hardware version is not newer than the current version.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the requested virtual hardware version is not supported by the server.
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
        body: &crate::api::vcenter::vm::hardware::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/vm/{vm}/hardware")
                .path(&vm)
                .body(&body)
                .empty(),
        )
    }

    /// Upgrades the virtual machine to a newer virtual hardware version.
    ///
    /// `POST /api/vcenter/vm/{vm}/hardware?action=upgrade`
    ///
    /// Operation ID: `Vcenter.Vm.Hardware_upgrade`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not powered off.
    ///
    /// ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual machine is already configured for the desired hardware version.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if version is older than the current virtual hardware version.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if version is not supported by the server.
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
    pub fn upgrade(
        &self,
        vm: &str,
        options: &crate::api::vcenter::vm::hardware::UpgradeOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/hardware?action=upgrade")
                .path(&vm)
                .field("version", &options.version)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.LibraryItem resource provides operations to identify virtual machines managed by Content Library.
///
/// This resource was added in __vSphere API 6.9.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LibraryItem<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LibraryItem<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the information about the library item associated with the virtual machine.
    ///
    /// This operation was added in __vSphere API 6.9.1__.
    ///
    /// `GET /api/vcenter/vm/{vm}/library-item`
    ///
    /// Operation ID: `Vcenter.Vm.LibraryItem_get`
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
    /// Information about the library item associated with the virtual machine.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::library_item::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/library-item")
                .path(&vm)
                .json(),
        )
    }
}

/// The Vcenter.Vm.Power resource provides operations for managing the power state of a virtual machine.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Power<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Power<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the power state information of a virtual machine.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `System.Read`.
    ///
    /// `GET /api/vcenter/vm/{vm}/power`
    ///
    /// Operation ID: `Vcenter.Vm.Power_get`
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
    /// Power state information for the specified virtual machine.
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
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration or execution state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::power::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/power")
                .path(&vm)
                .json(),
        )
    }

    /// Resets a powered-on virtual machine.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.Interact.Reset`.
    ///
    /// `POST /api/vcenter/vm/{vm}/power?action=reset`
    ///
    /// Operation ID: `Vcenter.Vm.Power_reset`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the virtual machine is powered off or suspended.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is performing another operation
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn reset(&self, vm: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/power?action=reset")
                .path(&vm)
                .empty(),
        )
    }

    /// Powers on a powered-off or suspended virtual machine.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.Interact.PowerOn`.
    ///
    /// `POST /api/vcenter/vm/{vm}/power?action=start`
    ///
    /// Operation ID: `Vcenter.Vm.Power_start`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual machine is already powered on.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the virtual machine does not support being powered on (e.g. marked as a template, serving as a fault-tolerance secondary virtual machine).
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** if resources required by the virtual machine are in use (e.g. virtual machine configuration files or virtual disks are locked, host containing the virtual machine is an HA failover host).
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if resources cannot be allocated for the virtual machine (e.g. physical resource allocation policy cannot be satisfied, insufficient licenses are available to run the virtual machine).
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if resources required by the virtual machine are not accessible (e.g. virtual machine configuration files or virtual disks are on inaccessible storage, no hosts are available to run the virtual machine).
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is performing another operation.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn start(&self, vm: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/power?action=start")
                .path(&vm)
                .empty(),
        )
    }

    /// Powers off a powered-on or suspended virtual machine.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.Interact.PowerOff`.
    ///
    /// `POST /api/vcenter/vm/{vm}/power?action=stop`
    ///
    /// Operation ID: `Vcenter.Vm.Power_stop`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.AlreadyInDesiredState***: if the virtual machine is already powered off.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is performing another operation.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn stop(&self, vm: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/power?action=stop")
                .path(&vm)
                .empty(),
        )
    }

    /// Suspends a powered-on virtual machine.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.Interact.Suspend`.
    ///
    /// `POST /api/vcenter/vm/{vm}/power?action=suspend`
    ///
    /// Operation ID: `Vcenter.Vm.Power_suspend`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual machine is already suspended.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is powered off.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is performing another operation.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn suspend(&self, vm: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/power?action=suspend")
                .path(&vm)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.Tools resource provides operations for managing VMware Tools in the guest operating system.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Tools<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Tools<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get the properties of VMware Tools.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `GET /api/vcenter/vm/{vm}/tools`
    ///
    /// Operation ID: `Vcenter.Vm.Tools_get`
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
    /// VMware Tools properties.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::tools::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/tools")
                .path(&vm)
                .json(),
        )
    }

    /// Update the properties of VMware Tools.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `PATCH /api/vcenter/vm/{vm}/tools`
    ///
    /// Operation ID: `Vcenter.Vm.Tools_update`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Identifier of the virtual machine.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// The new values.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the *Vcenter.Vm.Tools.UpdateSpec.upgrade_policy* property contains a value that is not supported by the server.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::tools::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/vm/{vm}/tools")
                .path(&vm)
                .body(&body)
                .empty(),
        )
    }

    /// Begins the Tools upgrade process. To monitor the status of the Tools upgrade, clients should check the Tools status by calling *GET /vcenter/vm/{vm}/tools* and examining version_status and run_state.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `POST /api/vcenter/vm/{vm}/tools?action=upgrade`
    ///
    /// Operation ID: `Vcenter.Vm.Tools_upgrade`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Identifier of the virtual machine.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not powered on.
    ///
    /// ***Vapi.Std.Errors.AlreadyInDesiredState*** is an upgrade is already in progress.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the upgrade process fails inside the guest operating system.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware Tools are not running.
    pub fn upgrade(
        &self,
        vm: &str,
        options: &crate::api::vcenter::vm::tools::UpgradeOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/tools?action=upgrade")
                .path(&vm)
                .field("command_line_options", &options.command_line_options)
                .empty(),
        )
    }
}

