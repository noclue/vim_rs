// Auto-generated API structs

/// The Vcenter.Vm.Guest.Customization resource provides operations to apply a customization specification to a virtual machine in powered-off status.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Customization<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Customization<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the status of the customization check operation for the virtual machine in vm. This operation checks whether the virtual machine is customizable or not.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `System.View`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/customization?action=check`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Customization_check`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// The unique identifier of the virtual machine that needs to be checked.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Returns:
    ///
    /// CheckInfo contains the status of the customization check operation.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the virtual machine vm is not found.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn check(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::guest::customization::CheckInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/customization?action=check")
                .path(&vm)
                .json(),
        )
    }

    /// Returns the status of the customization operation that has been applied for the virtual machine in vm.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `System.View`.
    ///
    /// `GET /api/vcenter/vm/{vm}/guest/customization`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Customization_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// The unique identifier of the virtual machine that needs to be queried.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Returns:
    ///
    /// The status of the customization operation applied for the virtual machine.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the virtual machine vm is not found.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::guest::customization::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/guest/customization")
                .path(&vm)
                .json(),
        )
    }

    /// Applies a customization specification in spec on the virtual machine in vm. This operation only sets the specification settings for the virtual machine. The actual customization happens inside the guest when the virtual machine is powered on. If spec has missing or `null` values, then any pending customization settings for the virtual machine are cleared. If there is a pending customization for the virtual machine and spec has valid content, then the existing customization setting will be overwritten with the new settings.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.Provisioning.Customize`.
    ///
    /// `PUT /api/vcenter/vm/{vm}/guest/customization`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Customization_set`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// The unique identifier of the virtual machine that needs to be customized.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// The customization settings to be applied to the guest operating system.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the customization settings in spec are not valid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine vm is not in a powered off state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a customization specification is not found with the unique name in spec.
    ///
    /// If the virtual machine vm is not found.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn set(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::guest::customization::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/vm/{vm}/guest/customization")
                .path(&vm)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.Guest.CustomizationLive resource provides operations to apply a customization specification to a virtual machine in powered-on status. If it needs to apply a customization specification to a powered-off virtual machine, please use *Vcenter.Vm.Guest.Customization*. 
///
///  Live customization only supports the *Vcenter.Guest.ConfigurationSpec* in RunSpec being configured as *Vcenter.Guest.ConfigurationSpec.linux_config*, also the *Vcenter.Guest.LinuxConfiguration.script_text* is not supported yet. If it needs to support other configurations please use *Vcenter.Vm.Guest.Customization*. 
///
///  Before using the Vcenter.Vm.Guest.CustomizationLive resource, the Guest Customization Engine needs to be installed in the virtual machine. For the steps to install please see: [ Guest Customization Engine](https://developer.vmware.com/docs/11721/vmware-vsphere-web-services-sdk-programming-guide/GUID-27783049-22E4-4F6E-9F0C-ED6A2135A398.html)
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct CustomizationLive<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> CustomizationLive<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the status of the last customization operation that has been applied for the virtual machine in vm.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `System.View`.
    ///
    /// `GET /api/vcenter/vm/{vm}/guest/customization-live`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.CustomizationLive_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// The unique identifier of the virtual machine that needs to be queried.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    ///
    /// ## Returns:
    ///
    /// The status of the customization operation applied for the virtual machine.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the virtual machine vm is not found.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::guest::customization_live::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/guest/customization-live")
                .path(&vm)
                .json(),
        )
    }

    /// Customizes a running virtual machine. Before using the operation, the Guest Customization Engine needs to be installed in the virtual machine. For the steps to install, please see [ Guest Customization Engine](https://developer.vmware.com/docs/11721/vmware-vsphere-web-services-sdk-programming-guide/GUID-27783049-22E4-4F6E-9F0C-ED6A2135A398.html) 
    ///
    ///  If there is a pending customization for the virtual machine and spec has valid content, then the existing customization setting will be overwritten with the new settings.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.Provisioning.Customize`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/customization-live?action=run&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.CustomizationLive_run$Task`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// The unique identifier of the virtual machine that needs to be customized.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// The customization settings to be applied to the guest operating system and the guest authentication data. The specification only supports to be configured as *Vcenter.Guest.ConfigurationSpec.linux_config*, also the *Vcenter.Guest.LinuxConfiguration.script_text* is not supported yet.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the customization settings in spec are not valid or spec and name do not exist at the same time.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the operation cannot be performed because of the virtual machine's current state. For example, if the virtual machine vm is not in a powered-on state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the virtual machine vm is not found.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn run_task(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::guest::customization_live::RunSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/customization-live?action=run&vmw-task=true")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }
}

/// The Vcenter.Vm.Guest.Environment resource provides operations to manage environment variables in the guest operating system.
///
/// This resource was added in __vSphere API 7.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Environment<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Environment<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Reads a single environment variable from the guest operating system. 
    ///
    ///  If the authentication uses *Vcenter.Vm.Guest.Credentials.interactive_session*, then the environment being read will be that of the user logged into the desktop. Otherwise it's the environment of the system user. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Query`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/environment/{name}?action=get`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Environment_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### name
    /// The name of the environment variable to be read.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    ///
    /// ## Returns:
    ///
    /// The value of the name environment variable.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware tools in the guest OS.
    /// - if the operation is disabled by the VMware tools in the guest OS.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine vm is not running.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials are not valid.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine vm is not found.
    ///
    /// if the environment variable name is not not set in the guest operating system.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware tools are not running.
    pub fn get(
        &self,
        vm: &str,
        name: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/environment/{name}?action=get")
                .path(&vm)
                .path(&name)
                .field("credentials", &credentials)
                .json(),
        )
    }

    /// Reads a list of environment variables from the guest operating system. 
    ///
    ///  If the authentication uses *Vcenter.Vm.Guest.Credentials.interactive_session*, then the environment being read will be that of the user logged into the desktop. Otherwise it's the environment of the system user. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Query`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/environment?action=list`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Environment_list`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    /// ### names
    /// The names of the variables to be read. If the set is empty, then all the environment variables are returned.
    ///
    ///
    /// ## Returns:
    ///
    /// Mapping from environment variable names to environment variable values, or all environment variables if nothing is specified. If any specified environment variable contained in names is not set, then nothing is returned for that variable.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware tools in the guest OS.
    /// - if the operation is disabled by the VMware tools in the guest OS.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine vm is not running.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials are not valid.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine vm is not found.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware tools are not running.
    pub fn list(
        &self,
        vm: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
        names: &[String],
    ) -> C::Output<::std::collections::BTreeMap<String, String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/environment?action=list")
                .path(&vm)
                .field("credentials", &credentials)
                .field("names", &names)
                .json(),
        )
    }
}

/// The Vcenter.Vm.Guest.Identity resource provides operations for retrieving guest operating system identification information.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Identity<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Identity<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Return information about the guest.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/vm/{vm}/guest/identity`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Identity_get`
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
    /// guest identification information.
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
    ///
    /// if VMware Tools has not provided any data.
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::guest::identity::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/guest/identity")
                .path(&vm)
                .json(),
        )
    }
}

/// The Vcenter.Vm.Guest.LocalFilesystem resource provides operations for retrieving information about the guest operating system local file systems.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LocalFilesystem<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LocalFilesystem<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns details of the local file systems in the guest operating system.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/vm/{vm}/guest/local-filesystem`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.LocalFilesystem_get`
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
    /// Information about the local file systems configured in the guest operating system.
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
    ///
    /// if VMware Tools has not provided any data.
    pub fn get(&self, vm: &str) -> C::Output<::std::collections::BTreeMap<String, crate::api::vcenter::vm::guest::local_filesystem::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/guest/local-filesystem")
                .path(&vm)
                .json(),
        )
    }
}

/// The Vcenter.Vm.Guest.Networking resource provides operations for retrieving guest operating system network information.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Networking<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Networking<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about the network configuration in the guest operating system.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `GET /api/vcenter/vm/{vm}/guest/networking`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Networking_get`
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
    /// Information about the networking configuration in the guest operating system.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if VMware Tools is not running.
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::guest::networking::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/guest/networking")
                .path(&vm)
                .json(),
        )
    }
}

/// Status of operations in the guest OS.
///
/// This resource was added in __vSphere API 7.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Operations<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Operations<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get information about the guest operation status.
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `System.Read`.
    ///
    /// `GET /api/vcenter/vm/{vm}/guest/operations`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Operations_get`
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
    /// guest operations readiness.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the state of VMware Tools is unknown.
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::guest::operations::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/guest/operations")
                .path(&vm)
                .json(),
        )
    }
}

/// The Vcenter.Vm.Guest.Power resource provides operations for managing the guest operating system power state of a virtual machine.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Power<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Power<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about the guest operating system power state.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/vm/{vm}/guest/power`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Power_get`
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
    /// Guest OS powerstate information.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, vm: &str) -> C::Output<crate::api::vcenter::vm::guest::power::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/guest/power")
                .path(&vm)
                .json(),
        )
    }

    /// Issues a request to the guest operating system asking it to perform a reboot. This request returns immediately and does not wait for the guest operating system to complete the operation.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/power?action=reboot`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Power_reboot`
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
    /// ***Vapi.Std.Errors.Unsupported*** if the virtual machine does not support being powered on (e.g. marked as a template, serving as a fault-tolerance secondary virtual machine).
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is performing another operation.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if VMware Tools is not running.
    pub fn reboot(&self, vm: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/power?action=reboot")
                .path(&vm)
                .empty(),
        )
    }

    /// Issues a request to the guest operating system asking it to perform a clean shutdown of all services. This request returns immediately and does not wait for the guest operating system to complete the operation.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/power?action=shutdown`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Power_shutdown`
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
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual machine is not powered on.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is suspended.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the virtual machine does not support being powered on (e.g. marked as a template, serving as a fault-tolerance secondary virtual machine).
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is performing another operation.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if VMware Tools is not running.
    pub fn shutdown(&self, vm: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/power?action=shutdown")
                .path(&vm)
                .empty(),
        )
    }

    /// Issues a request to the guest operating system asking it to perform a suspend operation.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/power?action=standby`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Power_standby`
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
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the virtual machine is suspended.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is not powered on.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the virtual machine does not support being powered on (e.g. marked as a template, serving as a fault-tolerance secondary virtual machine).
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is performing another operation.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if VMware Tools is not running.
    pub fn standby(&self, vm: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/power?action=standby")
                .path(&vm)
                .empty(),
        )
    }
}

/// The Vcenter.Vm.Guest.Processes resource provides operations to manage processes in the guest operating system.
///
/// This resource was added in __vSphere API 7.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Processes<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Processes<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Starts a program in the guest operating system. 
    ///
    ///  A process started this way can have its status queried with *POST /vcenter/vm/{vm}/guest/processes?action=list* or *POST /vcenter/vm/{vm}/guest/processes/{pid}?action=get*. When the process completes, its exit code and end time will be available for 5 minutes after completion. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Execute`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/processes?action=create`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Processes_create`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    /// ### spec
    /// The Vcenter.Vm.Guest.Processes.CreateSpec schema describes the arguments to *POST /vcenter/vm/{vm}/guest/processes?action=create*.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    ///
    /// ## Returns:
    ///
    /// The process id of the program started.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// - if the *Vcenter.Vm.Guest.Processes.CreateSpec.start_minimized* property is set and the guest is not a Windows operating system.
    /// - if the program path is not a valid path. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    /// - if the working directory is not a valid directory. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine vm is not running.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware tools in the guest OS.
    /// - if the operation is disabled by the VMware tools in the guest OS.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials was not valid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the path property of spec cannot be accessed.
    ///
    /// if the path property of spec cannot be run because credentials will not allow the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine vm is not found.
    ///
    /// if the program path does not exist. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Filesystem.FileErrorDetails* providing additional information about the failure.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceBusy*** if the virtual machine is busy.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the program fails to start.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware tools are not running.
    pub fn create(
        &self,
        vm: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
        spec: &crate::api::vcenter::vm::guest::processes::CreateSpec,
    ) -> C::Output<i64> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/processes?action=create")
                .path(&vm)
                .field("credentials", &credentials)
                .field("spec", &spec)
                .json(),
        )
    }

    /// Terminates a process in the guest OS. 
    ///
    ///  On Posix guests, the process is sent a SIGTERM signal. If that doesn't terminate the process, a SIGKILL signal is sent. A process may still be running if it's stuck. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Execute`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/processes/{pid}?action=delete`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Processes_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### pid
    /// Process ID of the process to be terminated
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine vm is not running.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware tools in the guest OS.
    /// - if the operation is disabled by the VMware tools in the guest OS.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if credentials is not valid.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if credentials does not have permission to terminate the process.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine vm is not found.
    ///
    /// if the pid is not found. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Processes.ProcessErrorDetails* providing additional information about the failure.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware tools are not running.
    pub fn delete(
        &self,
        vm: &str,
        pid: i64,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/processes/{pid}?action=delete")
                .path(&vm)
                .path(&pid)
                .field("credentials", &credentials)
                .empty(),
        )
    }

    /// Returns the status of a process running in the guest operating system, including those started by *POST /vcenter/vm/{vm}/guest/processes?action=create* that may have recently completed. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Query`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/processes/{pid}?action=get`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Processes_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### pid
    /// Specifies the process to query.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Vcenter.Vm.Guest.Processes.Info* for the process with id pid.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine vm is not running.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware tools in the guest OS.
    /// - if the operation is disabled by the VMware tools in the guest OS.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials is not valid.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine vm is not found.
    ///
    /// if the process pid is not found. The value of *Vapi.Std.Errors.Error.data* will contain all the properties defined in the *Vcenter.Vm.Guest.Processes.ProcessErrorDetails* providing additional information about the failure.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware tools are not running.
    pub fn get(
        &self,
        vm: &str,
        pid: i64,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
    ) -> C::Output<crate::api::vcenter::vm::guest::processes::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/processes/{pid}?action=get")
                .path(&vm)
                .path(&pid)
                .field("credentials", &credentials)
                .json(),
        )
    }

    /// List the processes running in the guest operating system, plus those started by *POST /vcenter/vm/{vm}/guest/processes?action=create* that have recently completed. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.GuestOperations.Query`.
    ///
    /// `POST /api/vcenter/vm/{vm}/guest/processes?action=list`
    ///
    /// Operation ID: `Vcenter.Vm.Guest.Processes_list`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### credentials
    /// The Vcenter.Vm.Guest.Credentials schema defines the guest credentials used for guest operation authentication.
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of running processes is returned in an array of *Vcenter.Vm.Guest.Processes.Summary* schemas.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine vm is not running.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the operation is not supported by the VMware tools in the guest OS.
    /// - if the operation is disabled by the VMware tools in the guest OS.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the credentials is not valid.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine vm is not found.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the virtual machine is busy.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the VMware tools are not running.
    pub fn list(
        &self,
        vm: &str,
        credentials: &crate::api::vcenter::vm::guest::Credentials,
    ) -> C::Output<Vec<crate::api::vcenter::vm::guest::processes::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/guest/processes?action=list")
                .path(&vm)
                .field("credentials", &credentials)
                .json(),
        )
    }
}

