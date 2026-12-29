use crate::blocking::Client;
use crate::core::client::Result;
/// The Snapshot managed object type specifies the interface to individual snapshots
/// of a virtual machine.
/// 
/// Although these are managed objects, they are subordinate to
/// their virtual machine.
#[derive(Clone)]
pub struct VirtualMachineSnapshot {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl VirtualMachineSnapshot {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Obtains an export lease on this snapshot.
    /// 
    /// The export lease contains
    /// a list of URLs for the virtual disks for this snapshot, as well as
    /// a ticket giving access to the URLs.
    /// 
    /// See *HttpNfcLease* for information on how to use the lease.
    /// 
    /// ***Required privileges:*** VApp.Export
    ///
    /// ## Returns:
    ///
    /// The export lease on this *VirtualMachineSnapshot*. The
    /// export task continues running until the lease is completed by the
    /// caller.
    /// 
    /// Refers instance of *HttpNfcLease*.
    ///
    /// ## Errors:
    ///
    /// ***TaskInProgress***: if the virtual machine is busy.
    /// 
    /// ***InvalidState***: if the operation cannot be performed because of the
    /// virtual machine's current state. For example, if the virtual machine
    /// configuration information is not available.
    /// 
    /// ***FileFault***: if there is an error accessing the virtual machine files.
    #[inline]
    pub fn export_snapshot(&self) -> Result<crate::types::structs::ManagedObjectReference> {
        let bytes = self.client.invoke("", "VirtualMachineSnapshot", &self.mo_id, "ExportSnapshot", None)?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Removes this snapshot and deletes any associated storage.
    /// 
    /// ***Required privileges:*** VirtualMachine.State.RemoveSnapshot
    ///
    /// ## Parameters:
    ///
    /// ### remove_children
    /// Flag to specify removal of the entire snapshot subtree.
    ///
    /// ### consolidate
    /// (optional) If set to true, the virtual disk associated
    /// with this snapshot will be merged with other disk if possible. Defaults to true.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor the
    /// operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***TaskInProgress***: if the virtual machine is busy.
    #[inline]
    pub fn remove_snapshot_task(&self, remove_children: bool, consolidate: Option<bool>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::virtual_machine_snapshot::RemoveSnapshotRequestType {remove_children, consolidate, };
        let bytes = self.client.invoke("", "VirtualMachineSnapshot", &self.mo_id, "RemoveSnapshot_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Rename this snapshot with either a new name or a new description or both.
    /// 
    /// At least one of these must be specified when calling the rename method.
    /// 
    /// ***Required privileges:*** VirtualMachine.State.RenameSnapshot
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// New name for the snapshot.
    ///
    /// ### description
    /// New description for the snapshot.
    ///
    /// ## Errors:
    ///
    /// ***NotSupported***: if the host product does not support snapshot rename.
    /// 
    /// ***InvalidName***: if the specified snapshot name is not valid.
    /// 
    /// ***TaskInProgress***: if the virtual machine is busy.
    /// 
    /// ***InvalidPowerState***: if the operation cannot be performed in the current
    /// power state of the virtual machine.
    /// 
    /// ***InvalidState***: if the operation cannot be performed in the current state
    /// of the virtual machine. For example, the virtual machine's configuration
    /// is not available.
    #[inline]
    pub fn rename_snapshot(&self, name: Option<&str>, description: Option<&str>) -> Result<()> {
        let input = crate::mo::virtual_machine_snapshot::RenameSnapshotRequestType {name, description, };
        self.client.invoke_void("", "VirtualMachineSnapshot", &self.mo_id, "RenameSnapshot", Some(&input))
    }
    /// Change the execution state of the virtual machine to the state of this snapshot.
    /// 
    /// ***Required privileges:*** VirtualMachine.State.RevertToSnapshot
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// (optional) Choice of host for the virtual machine, in case this
    /// operation causes the virtual machine to power on.
    /// 
    /// If a snapshot was taken while a virtual machine was powered on, and this operation
    /// is invoked after the virtual machine was powered off, the operation causes the
    /// virtual machine to power on to reach the snapshot state. This parameter can be
    /// used to specify a choice of host where the virtual machine should power on.
    /// 
    /// If this parameter is not set and the vBalance feature is configured for automatic
    /// load balancing, a host is automatically selected. Otherwise, the virtual machine
    /// keeps its existing host affiliation.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ### suppress_power_on
    /// (optional) If set to true, the virtual
    /// machine will not be powered on regardless of the power state when
    /// the snapshot was created. Default to false.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor the
    /// operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***TaskInProgress***: if the virtual machine is busy.
    /// 
    /// ***NotSupported***: if the host product does not support snapshots.
    /// 
    /// ***InsufficientResourcesFault***: if this operation would violate a resource
    /// usage policy.
    /// 
    /// ***InvalidPowerState***: if the operation cannot be performed in the current
    /// power state of the virtual machine.
    /// 
    /// ***InvalidState***: if the operation cannot be performed in the current state
    /// of the virtual machine. For example, the virtual machine's configuration
    /// is not available.
    /// 
    /// ***VmConfigFault***: if a configuration issue prevents the power-on. Typically, a
    /// more specific fault, such as UnsupportedVmxLocation, is thrown.
    /// 
    /// ***FileFault***: if there is a problem accessing the virtual machine on the
    /// filesystem.
    #[inline]
    pub fn revert_to_snapshot_task(&self, host: Option<&crate::types::structs::ManagedObjectReference>, suppress_power_on: Option<bool>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::virtual_machine_snapshot::RevertToSnapshotRequestType {host, suppress_power_on, };
        let bytes = self.client.invoke("", "VirtualMachineSnapshot", &self.mo_id, "RevertToSnapshot_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Assigns a value to a custom field.
    /// 
    /// The setCustomValue method requires
    /// whichever updatePrivilege is defined as one of the
    /// *CustomFieldDef.fieldInstancePrivileges*
    /// for the CustomFieldDef whose value is being changed.
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// The name of the field whose value is to be updated.
    ///
    /// ### value
    /// Value to be assigned to the custom field.
    #[inline]
    pub fn set_custom_value(&self, key: &str, value: &str) -> Result<()> {
        let input = crate::mo::virtual_machine_snapshot::SetCustomValueRequestType {key, value, };
        self.client.invoke_void("", "VirtualMachineSnapshot", &self.mo_id, "setCustomValue", Some(&input))
    }
    /// List of custom field definitions that are valid for the object's type.
    /// 
    /// The fields are sorted by *CustomFieldDef.name*.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn available_field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "VirtualMachineSnapshot", &self.mo_id, "availableField")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// All snapshots for which this snapshot is the parent.
    ///
    /// ## Returns:
    ///
    /// Refers instances of *VirtualMachineSnapshot*.
    #[inline]
    pub fn child_snapshot(&self) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let pv_opt = self.client.fetch_property_raw("", "VirtualMachineSnapshot", &self.mo_id, "childSnapshot")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Information about the configuration of this virtual machine when this snapshot was
    /// taken.
    /// 
    /// The datastore paths for the virtual machine disks point to the head of the disk
    /// chain that represents the disk at this given snapshot. The fileInfo.fileLayout
    /// field is not set.
    #[inline]
    pub fn config(&self) -> Result<crate::types::structs::VirtualMachineConfigInfo> {
        let pv_opt = self.client.fetch_property_raw("", "VirtualMachineSnapshot", &self.mo_id, "config")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property config was empty".to_string()))?;
        let result: crate::types::structs::VirtualMachineConfigInfo = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// List of custom field values.
    /// 
    /// Each value uses a key to associate
    /// an instance of a *CustomFieldStringValue* with
    /// a custom field definition.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn value(&self) -> Result<Option<Vec<Box<dyn crate::types::traits::CustomFieldValueTrait>>>> {
        let pv_opt = self.client.fetch_property_raw("", "VirtualMachineSnapshot", &self.mo_id, "value")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// The virtual machine for which the snapshot was taken.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *VirtualMachine*.
    #[inline]
    pub fn vm(&self) -> Result<crate::types::structs::ManagedObjectReference> {
        let pv_opt = self.client.fetch_property_raw("", "VirtualMachineSnapshot", &self.mo_id, "vm")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property vm was empty".to_string()))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
}
