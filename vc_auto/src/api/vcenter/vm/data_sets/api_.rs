// Auto-generated API structs

/// The Vcenter.Vm.DataSets.Entries resource provides operations for manipulating individual entries in a data set.
///
/// This resource was added in __vSphere API 8.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Entries<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Entries<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Deletes an entry in a data set.
    ///
    /// This operation was added in __vSphere API 8.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.DataSets.DataSetEntryDelete`.
    ///
    /// `DELETE /api/vcenter/vm/{vm}/data-sets/{dataSet}/entries/{key}`
    ///
    /// Operation ID: `Vcenter.Vm.DataSets.Entries_delete`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Identifier of the virtual machine.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### data_set
    /// Identifier of the data set.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.DataSet`.
    ///
    /// ### key
    /// The key of the entry to delete.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.data_sets.Entry`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is in a state that doesn't allow modifications, for example suspended.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the virtual hardware version of the virtual machine does not support DataSets
    /// - if the ESXi host version does not support DataSets
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the data set access mode prevents the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if the data set is not found.
    ///
    /// if there is no entry associated with key in the dataSet.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn delete(
        &self,
        vm: &str,
        data_set: &str,
        key: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/vm/{vm}/data-sets/{dataSet}/entries/{key}")
                .path(&vm)
                .path(&data_set)
                .path(&key)
                .empty(),
        )
    }

    /// Retrieves the value of an entry in a data set.
    ///
    /// This operation was added in __vSphere API 8.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.DataSets.DataSetEntryGet`.
    ///
    /// `GET /api/vcenter/vm/{vm}/data-sets/{dataSet}/entries/{key}`
    ///
    /// Operation ID: `Vcenter.Vm.DataSets.Entries_get`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Identifier of the virtual machine.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### data_set
    /// Identifier of the data set.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.DataSet`.
    ///
    /// ### key
    /// The key of the entry to retrieve.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.data_sets.Entry`.
    ///
    ///
    /// ## Returns:
    ///
    /// the value of the entry.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the virtual hardware version of the virtual machine does not support DataSets
    ///
    /// if the ESXi host version does not support DataSets
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the data set access mode prevents the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if the data set is not found.
    ///
    /// if there is no entry associated with key in the dataSet.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn get(
        &self,
        vm: &str,
        data_set: &str,
        key: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/data-sets/{dataSet}/entries/{key}")
                .path(&vm)
                .path(&data_set)
                .path(&key)
                .json(),
        )
    }

    /// Lists all entry keys in a data set.
    ///
    /// This operation was added in __vSphere API 8.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.DataSets.DataSetEntryList`.
    ///
    /// `GET /api/vcenter/vm/{vm}/data-sets/{dataSet}/entries`
    ///
    /// Operation ID: `Vcenter.Vm.DataSets.Entries_list`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Identifier of the virtual machine.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### data_set
    /// Identifier of the data set.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.DataSet`.
    ///
    ///
    /// ## Returns:
    ///
    /// The keys belonging to the data set.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.vcenter.vm.data_sets.Entry`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the virtual hardware version of the virtual machine does not support DataSets
    ///
    /// if the ESXi host version does not support DataSets
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the data set access mode prevents the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if the data set is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(
        &self,
        vm: &str,
        data_set: &str,
    ) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/vm/{vm}/data-sets/{dataSet}/entries")
                .path(&vm)
                .path(&data_set)
                .json(),
        )
    }

    /// Creates or updates an entry in a data set. If an entry whose key matches key already exists, it will replace the existing value, otherwise it will create a new entry.
    ///
    /// This operation was added in __vSphere API 8.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `VirtualMachine` referenced by the parameter vm requires `VirtualMachine.DataSets.DataSetEntrySet`.
    ///
    /// `PUT /api/vcenter/vm/{vm}/data-sets/{dataSet}/entries/{key}`
    ///
    /// Operation ID: `Vcenter.Vm.DataSets.Entries_set`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Identifier of the virtual machine.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### data_set
    /// Identifier of the data set.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.DataSet`.
    ///
    /// ### key
    /// The key of the entry to set. A key can be at most 4096 bytes.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.vm.data_sets.Entry`.
    ///
    /// ### body
    /// The value of the entry to set. A value can be at most 1MB.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// - if the key is too large.
    /// - if the value is too large.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is in a state that doesn't allow modifications, for example suspended.
    ///
    /// ***Vapi.Std.Errors.Unsupported***:
    /// - if the virtual hardware version of the virtual machine does not support DataSets
    /// - if the ESXi host version does not support DataSets
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the data set access mode prevents the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// if the data set is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.UnableToAllocateResource*** if the new data set requires more resources than are available.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn set(
        &self,
        vm: &str,
        data_set: &str,
        key: &str,
        body: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/vm/{vm}/data-sets/{dataSet}/entries/{key}")
                .path(&vm)
                .path(&data_set)
                .path(&key)
                .body(&body)
                .empty(),
        )
    }
}

