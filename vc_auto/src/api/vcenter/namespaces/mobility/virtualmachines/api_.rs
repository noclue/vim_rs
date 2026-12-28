// Auto-generated API structs

/// The Vcenter.Namespaces.Mobility.Virtualmachines.Imports resource provides operations to manage importing VM into a Supervisor.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Imports<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Imports<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a new Import based on the specifications. 
    ///
    ///  This API supports importing a single VM specified in the *Vcenter.Namespaces.Mobility.Virtualmachines.Imports.CreateSpec* into the target namespace. This will result in the VM becoming a VM Service managed VM. If the VM has First Class Disks attached, those First Class Disks will be registered to the Supervisor as PersistentVolumeClaim resources attached to the VM. 
    ///
    ///  This API triggers a cancellable task and returns its identifier. Use this identifier to query basic task information by calling the Tasks.get operation, or to query import operation-specific information through the *GET /vcenter/namespaces/{namespace}/mobility/virtualmachines/imports/{task}* task. The task is retained as per the default retention rules configured in vCenter. 
    ///
    ///  This is a non-idempotent API that creates custom resources on the Supervisor as a side effect. If the API returns an error, manually address them before attempting import again. 
    ///
    ///  After the import to the Supervisor, power cycles are required to perform guest customization to update the network configuration to restore network connectivity.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `Namespaces.Edit`. 
    ///   -  The resource `VirtualMachine` referenced by the property *Vcenter.Namespaces.Mobility.Virtualmachines.Imports.CreateSpec.vm* requires `VirtualMachine.Supervisor.Transfer`.
    ///
    /// `POST /api/vcenter/namespaces/{namespace}/mobility/virtualmachines/imports`
    ///
    /// Operation ID: `Vcenter.Namespaces.Mobility.Virtualmachines.Imports_create`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier for the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    /// ### body
    /// Specification for the Import.
    ///
    ///
    /// ## Returns:
    ///
    /// The task identifier for the import operation.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.cis.task`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the arguments are invalid. For example: 
    ///    - If *Vcenter.Namespaces.Mobility.Virtualmachines.Imports.CustomizationSysprepUserData.computer_name* does not conform to requirements.
    ///    - If *Vcenter.Namespaces.Mobility.Virtualmachines.Imports.CreateSpec.storage_policy* needs to be specified.
    ///
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor does not support importing VM.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Edit privilege on the target Namespace and VirtualMachine.Supervisor.Transfer privilege on the VM.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if any of the specified resources (such as importing VM, target namespace, target storage, or target network) cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the target namespace does not have sufficient resources for the importing VM.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with the Supervisor.
    pub fn create(
        &self,
        namespace: &str,
        body: &crate::api::vcenter::namespaces::mobility::virtualmachines::imports::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespaces/{namespace}/mobility/virtualmachines/imports")
                .path(&namespace)
                .body(&body)
                .json(),
        )
    }

    /// Retrieves information about a specific import operation, including its associated task info.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `Namespaces.View`.
    ///
    /// `GET /api/vcenter/namespaces/{namespace}/mobility/virtualmachines/imports/{task}`
    ///
    /// Operation ID: `Vcenter.Namespaces.Mobility.Virtualmachines.Imports_get`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier for the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    /// ### task
    /// Task identifier for the Import.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.cis.task`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified operation.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege and Namespaces.View privilege on the target Namespace.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the operation does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with the Supervisor.
    pub fn get(
        &self,
        namespace: &str,
        task: &str,
    ) -> C::Output<crate::api::vcenter::namespaces::mobility::virtualmachines::imports::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/{namespace}/mobility/virtualmachines/imports/{task}")
                .path(&namespace)
                .path(&task)
                .json(),
        )
    }
}

