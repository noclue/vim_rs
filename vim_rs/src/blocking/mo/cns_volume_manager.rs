use crate::blocking::Client;
use crate::core::client::Result;
/// This is the interface for managing the lifecycle of volumes that are consumed
/// by containers or pods, in case of Kubernetes.
/// 
/// This managed interface can be
/// accessed through MOID of cns-volume-manager, through vSAN service in vCenter.
///   
/// Lifecycle of a container volume includes creation, update, query, attach,
/// detach and delete operations. This interface and its related classes are the entry
/// point for Cloud Native Storage (abbreviated to CNS) service.
///   
/// These requests could come from different container orchestrator clusters running
/// on same vSphere as associated with this VolumeManager. VolumeManager is not
/// aware of presence and topology of container orchestrator clusters, except
/// for the weak association via *CnsContainerCluster*. This is a weak
/// association because it's client's responsibility to provide unique identity
/// for this container orchestrator cluster. VolumeManager will not impose any
/// uniqueness verification on cluster identification.
///   
/// Provisioning APIs of this interface return vim.Task which is vCenter Task
/// object to track the progress of operation. In case of either partial or
/// complete success, the state of the task would be set to success. In case
/// of complete failure of the task when the individual specs couldn't be scheduled,
/// the task status would be set to error. The corresponding fault, if any, will be
/// set in the fault field. For a successfully scheduled task, result of this
/// operation will be a list of *CnsVolumeOperationResult* instances.
/// The client needs to go through the result and check the successful and failed
/// instances.
///   
/// The Task returned by provisioning APIs is a vim.Task object. Client needs to
/// connect to vim endpoint on vCenter using the latest VSAN VMODL version
/// (not latest VIM version) to monitor task status. After the task is complete,
/// clients can refer to *CnsVolumeOperationResult* set as result field in
/// task's *TaskInfo* field.
///   
/// Please refer to the required privileges in the individual API documentation and ignore
/// the **Required Privileges** section which is not used.
#[derive(Clone)]
pub struct CnsVolumeManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl CnsVolumeManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Attaches volumes(block volumes only) to specified VM instances, to make
    /// volumes ready for mount and consumption by respective containers.
    /// 
    ///   
    /// For each volume in input, this API will attach block backing for this volume
    /// to the VirtualMachine specified in input, via one of the available slots on
    /// SCSI controller. This API will transparently add new SCSI controller to the
    /// VirtualMachine, if needed.
    ///   
    /// Following privileges will be required on specified entities, to perform
    /// this operation:
    /// - Datastore.FileManagement on datastores specified in input, required for
    ///   block volume only
    /// - VirtualMachine.Config.AddExistingDisk on VM specified in the input
    /// - VirtualMachine.Config.AddRemoveDevice on VM specified in the input
    ///   
    /// Faults that can be set in individual result entry, corresponding to each
    /// VolumeAttachDetachSpec instance in input:
    /// - vmodl.fault.InvalidArgument set in case of invalid input arguments, like
    ///   empty strings, invalid formats, invalid
    ///   combination of inputs.
    /// - vmodl.fault.ManagedObjectNotFound set in case of the VM can not be
    ///   found.
    /// - vim.fault.NotFound set in case of the volume can not be
    ///   found.
    /// - vim.fault.ResourceInUse set when volume has been attached to a VM
    ///   and is in use, client needs to first detach
    ///   the volume from that VM and then retry this
    ///   operation.
    /// - vim.fault.CnsMissingControllerFault set if the virtual machine has no
    ///   available controller when controllerKey is
    ///   unset, it is inherited from
    ///   vim.fault.CnsFault.
    /// - vim.fault.CnsFault set in case of any other failure
    ///   scenario.
    ///
    /// ## Parameters:
    ///
    /// ### attach_specs
    /// Specification for attach operation
    ///
    /// ## Returns:
    ///
    /// *Task* to track the progress and overall state of this
    /// operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: This API supports input size of 1 only. If
    /// more or less than one entries are passed as
    /// input, this exception will be thrown and
    /// operation will fail. This fault will occur in
    /// cases where the volume ID is empty, VM
    /// is not present, volume type is FILE etc.
    /// 
    /// ***ManagedObjectNotFound***: if the VM can not be found.
    /// 
    /// ***NotFound***: if the volume can not be found.
    /// 
    /// ***ResourceInUse***: if the volume has been attached a VM and is in
    /// use, client needs to first detach the volume
    /// from that VM and then retry this operation.
    /// 
    /// ***CnsFault***: Thrown for all other failure scenario.
    #[inline]
    pub fn cns_attach_volume(&self, attach_specs: &[crate::types::structs::CnsVolumeAttachDetachSpec]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsAttachVolumeRequestType {attach_specs, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsAttachVolume", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Modify the ACL configurations for existing volumes.
    /// 
    /// Multiple requests
    /// configuring the same volume at the same time will be serialized in CNS.
    ///   
    /// Note that this API is currently supported for file volumes only.
    ///   
    /// Following privileges will be required on file volumes, to perform
    /// this operation:
    /// - Host.Config.Storage on vSAN file service enabled vSAN cluster,
    ///   required for file volume only
    ///   
    /// Faults that can be set in individual result entry, corresponding to each
    /// *CnsVolumeACLConfigureSpec* instance in input:
    /// - vmodl.fault.InvalidArgument Set if the input spec has invalid field.
    /// - vim.fault.NotFound Set in case of the volume can not be found.
    /// - vim.fault.CnsFault Set in case of any other failure scenarios.
    ///
    /// ## Parameters:
    ///
    /// ### acl_config_specs
    /// Specifications for volumes ACL configuration.
    ///
    /// ## Returns:
    ///
    /// *Task* to track the progress and overall state of this
    /// operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: Thrown if: 1) two or more ACLConfigSpec instances
    /// are passed; 2) the volume ID is empty; 3) file
    /// service reports the invalid inputs.
    /// 
    /// ***NotFound***: Thrown if the volume or cluster can not be found
    /// by CNS.
    /// 
    /// ***CnsFault***: Thrown for any other authorization failure scenrios.
    #[inline]
    pub fn cns_configure_volume_ac_ls(&self, acl_config_specs: &[crate::types::structs::CnsVolumeAclConfigureSpec]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsConfigureVolumeAcLsRequestType {acl_config_specs, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsConfigureVolumeACLs", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Creates container volume with given specifications.
    /// 
    ///   
    /// Following privileges will be required on specified entities, to perform
    /// this operation. For dynamic provisioning, the datastores that does not
    /// have the necessary privileges will be ignored and other datastores that
    /// have the necessary privileges will be considered for volume placement.
    /// - Datastore.FileManagement on datastores specified in input, required for
    ///   block volume only
    /// - Host.Config.Storage on vSAN file service enabled vSAN cluster,
    ///   required for file volume only
    /// - StorageProfile.View on RootFolder to access storage policy specified in input
    ///   
    /// Faults that can be set in individual result entry, corresponding to each
    /// VolumeCreateSpec instance in input:
    /// - vmodl.fault.InvalidArgument set in case of invalid input arguments,
    ///   invalid formats, invalid combination of
    ///   inputs.
    /// - vim.fault.NotFound set in case the existing disk that should
    ///   be used to back the container volume cannot be found.
    /// - vim.fault.CnsFault set in case of any other failure scenario.
    /// - vim.fault.CnsVolumeAlreadyExistsFault
    ///   set in case volume already exists on a different datastore.
    ///
    /// ## Parameters:
    ///
    /// ### create_specs
    /// Specifications for volumes to be created.
    ///
    /// ## Returns:
    ///
    /// *Task* to track the progress and overall state of this
    /// operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: For block volume, if the input spec is invalid like
    /// createSpecs size is not equal to 1, backing disk ID
    /// in backing object details is empty and datastores is
    /// empty, volume metadata in input spec is invalid,
    /// backing disk ID in backing object details is not
    /// present, datastore is invalid, entityMetadata
    /// containing duplicate entity types, profile size
    /// is not equal to 1 etc.
    ///   
    /// For file volume, if the input spec is invalid like
    /// createSpecs size is not equal to 1, volume metadata
    /// in input spec is invalid, backing disk ID in backing
    /// object details is not present, entityMetadata
    /// containing duplicate entity types, profile size
    /// is not equal to 1 etc.
    /// 
    /// ***NotFound***: if the volume can not be found.
    /// 
    /// ***CnsFault***: Thrown for all other failure scenario.
    #[inline]
    pub fn cns_create_volume(&self, create_specs: &[crate::types::structs::CnsVolumeCreateSpec]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsCreateVolumeRequestType {create_specs, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsCreateVolume", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Create snapshots of given volumes
    ///   
    /// A volume with snapshot created on it, is considered in use
    /// and cannot be deleted.
    /// 
    /// Create snapshot operation should be called by providing at least one SnapshotCreateSpec.
    /// If an array of empty spec is passed, the operation will fail.
    /// Return a task that tracks the status and result of snapshot
    /// operation.
    /// Following privileges will be required on specified entities, to perform
    /// this operation:
    /// - Datastore.FileManagement on all involved Datastores
    ///
    /// ## Parameters:
    ///
    /// ### snapshot_specs
    /// -
    ///
    /// ## Returns:
    ///
    /// *Task* to track the progress and result
    /// of this operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: This API supports input size of 1 only. If
    /// more or less than one entries are passed as
    /// input, this exception will be thrown and
    /// operation will fail.
    /// This exception will be thrown when invalid
    /// format for VolumeId *CnsVolumeId.id*
    /// is passed, or volume IDs are empty etc.
    /// 
    /// ***NotFound***: if the volume can not be found.
    /// 
    /// ***CnsSnapshotCreatedFault***: If the snapshot is created but CNS
    /// failed to persist it into DB. Clean-up using
    /// lower layer api is advised
    /// 
    /// ***CnsFault***: Thrown for all other failure scenario.
    #[inline]
    pub fn cns_create_snapshots(&self, snapshot_specs: &[crate::types::structs::CnsSnapshotCreateSpec]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsCreateSnapshotsRequestType {snapshot_specs, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsCreateSnapshots", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Deletes given container volumes.
    /// 
    ///   
    /// Multiple requests for a volume, when deletion is already in progress, will
    /// not return any fault. This operation will make the volume unavailable for
    /// any attach, update and query operation.
    ///   
    /// Following privileges will be required on specified entities, to perform
    /// this operation:
    /// - Datastore.FileManagement on all involved Datastores, required for block
    ///   volume only
    /// - Host.Config.Storage on vSAN file service enabled vSAN cluster,
    ///   required for file volume only
    ///   
    /// Faults that can be set in individual result entry, corresponding to each
    /// volume ID instance in input:
    /// - vmodl.fault.InvalidArgument set in case of empty volume ID
    /// - vim.fault.NotFound set in case of the volume can not be found.
    /// - vim.fault.ResourceInUse set when volume has been attached to a VM
    ///   and is in use, client needs to first detach
    ///   the volume from that VM and then retry this
    ///   operation.
    /// - vim.fault.CnsFault set in case of any other failure scenario.
    ///
    /// ## Parameters:
    ///
    /// ### volume_ids
    /// List of *CnsVolumeId* for the volumes to be
    /// deleted.
    ///
    /// ### delete_disk
    /// Disk is the backing object for each container volume
    /// specified in volumeIds list. If set to true, the backing
    /// objects specified in volumeIds list will be deleted. If
    /// set to false, the backing objects specified in volumeIds
    /// list will not be deleted but will no longer be a
    /// container volume.
    ///
    /// ## Returns:
    ///
    /// *Task* to track the progress and overall state of this
    /// operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: This API supports input size of 1 only. If
    /// more or less than one entries are passed as
    /// input, this exception will be thrown and
    /// operation will fail.  
    /// This exception will be thrown when invalid
    /// format for VolumeId *CnsVolumeId.id*
    /// is passed, or volume IDs are empty.
    /// 
    /// ***NotFound***: if the volume can not be found.
    /// 
    /// ***ResourceInUse***: if the volume has been attached to a VM and is in
    /// use, client needs to first detach the volume
    /// from that VM and then retry this operation.
    /// 
    /// ***CnsFault***: Thrown for all other failure scenario.
    #[inline]
    pub fn cns_delete_volume(&self, volume_ids: &[crate::types::structs::CnsVolumeId], delete_disk: bool) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsDeleteVolumeRequestType {volume_ids, delete_disk, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsDeleteVolume", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// This api allows user to delete all snapshots of a particular block volume.
    /// 
    /// It returns a task
    /// whose result type is *CnsSnapshotDeleteAllResult*
    ///
    /// ## Parameters:
    ///
    /// ### volume_id
    /// target volume where user wants to delete all its snapshots.
    ///
    /// ## Returns:
    ///
    /// *Task* to track the progress and overall state of this
    /// operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if:
    /// - The volume ID in the input spec is empty or malformed
    /// - The volume specified is not a block volume.
    ///   
    /// ***NotFound***: if the volume specified does not exist on the system.
    /// 
    /// ***CnsFault***: for all other failure scenarios.
    ///   
    /// Following privileges will be required on specified entities, to perform
    /// this operation:
    /// - Datastore.FileManagement on the volume's datastore
    #[inline]
    pub fn cns_delete_all_snapshots(&self, volume_id: &crate::types::structs::CnsVolumeId) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsDeleteAllSnapshotsRequestType {volume_id, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsDeleteAllSnapshots", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Delete snapshots with given volumeIds and snapshotIds.
    /// 
    ///   
    /// Delete snapshot operation should be called by providing at least one SnapshotDeleteSpec
    /// If an array of empty spec is passed, the operation will fail.
    /// Return a task that tracks the status and result of delete operation
    /// per given volume.
    /// Following privileges will be required on specified entities, to perform
    /// this operation:
    /// - Datastore.FileManagement on all involved Datastores
    ///
    /// ## Parameters:
    ///
    /// ### snapshot_delete_specs
    /// -
    ///
    /// ## Returns:
    ///
    /// *Task* to track the progress and result
    /// of this operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: This API supports input size of 1 only. If
    /// more or less than one entries are passed as
    /// input, this exception will be thrown and
    /// operation will fail.  
    /// This exception will be thrown when invalid
    /// format for VolumeId *CnsVolumeId.id*
    /// is passed, or volume IDs is empty etc.
    /// 
    /// ***NotFound***: if the volume or snapshot can not be found.
    /// 
    /// ***CnsFault***: Thrown for all other failure scenario.
    #[inline]
    pub fn cns_delete_snapshots(&self, snapshot_delete_specs: &[crate::types::structs::CnsSnapshotDeleteSpec]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsDeleteSnapshotsRequestType {snapshot_delete_specs, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsDeleteSnapshots", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Detaches volumes(block volumes only) and makes those volumes unavailable
    /// for consumption.
    /// 
    /// If a volume is already detached, this operation will pass,
    /// without any failure for that volume.
    ///   
    /// Following privileges will be required on specified entities, to perform
    /// this operation:
    /// - Datastore.FileManagement on datastores specified in input, required for
    ///   block volume only
    /// - VirtualMachine.Config.RemoveDisk on VM specified in the input
    ///   
    /// Faults that can be set in individual result entry, corresponding to each
    /// VolumeAttachDetachSpec instance in input:
    /// - vmodl.fault.InvalidArgument set in case of invalid input arguments, like
    ///   empty strings, invalid formats, invalid
    ///   combination of inputs, such as the volume is
    ///   not attached to any VM, or the volume is not
    ///   attached to the VM specified, volume type if
    ///   FILE etc.
    /// - vmodl.fault.ManagedObjectNotFound set in case of the VM can not be
    ///   found.
    /// - vim.fault.NotFound set in case of the volume can not be found.
    /// - vim.fault.CnsFault set in case of any other failure scenario.
    ///
    /// ## Parameters:
    ///
    /// ### detach_specs
    /// Specification for detach operation
    ///
    /// ## Returns:
    ///
    /// *Task* to track the progress and overall state of this
    /// operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: This API supports input size of 1 only. If
    /// more or less than one entries are passed as
    /// input, this exception will be thrown and
    /// operation will fail. This fault will occur
    /// when the volume is not attached to any VM or
    /// the volume is not attached to the VM specified
    /// or the volume ID is empty etc.
    /// 
    /// ***ManagedObjectNotFound***: if the VM can not be found.
    /// 
    /// ***NotFound***: if the volume can not be found.
    /// 
    /// ***CnsFault***: Thrown for all other failure scenario.
    #[inline]
    pub fn cns_detach_volume(&self, detach_specs: &[crate::types::structs::CnsVolumeAttachDetachSpec]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsDetachVolumeRequestType {detach_specs, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsDetachVolume", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Extend the capacity for the container volumes.
    /// 
    ///   
    /// Following privileges will be required on specified entities, to perform
    /// this operation:
    /// - Datastore.FileManagement on datastore where the volume is placed,
    ///   required for block volume only
    /// - Host.Config.Storage on vSAN file service enabled vSAN cluster,
    ///   required for file volume only
    ///   
    /// Faults that can be set in individual result entry, corresponding to each
    /// VolumeExtendSpec instance in input:
    /// - vmodl.fault.InvalidArgument set in case of invalid input arguments,
    ///   like empty strings, invalid formats,
    ///   invalid combination of inputs.
    /// - vim.fault.NotFound set in case of the volume can not be found.
    /// - vim.fault.CnsFault set in case of any other failure scenario.
    ///
    /// ## Parameters:
    ///
    /// ### extend_specs
    /// Specifications for volumes to be extended.
    ///
    /// ## Returns:
    ///
    /// *Task* to track the progress and overall state of this
    /// operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: This API supports input size of 1 only. If
    /// more or less than one entries are passed as
    /// input, this exception will be thrown and
    /// operation will fail.
    /// This API requires the new capacity of the
    /// volume specified in ExtendSpec is bigger
    /// than 0, this exception will be thrown and
    /// operation will fail.
    /// 
    /// ***NotFound***: if the volume can not be found.
    /// 
    /// ***CnsFault***: Thrown for all other failure scenario.
    #[inline]
    pub fn cns_extend_volume(&self, extend_specs: &[crate::types::structs::CnsVolumeExtendSpec]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsExtendVolumeRequestType {extend_specs, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsExtendVolume", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Returns container volumes matching criteria set in the filter.
    /// 
    ///   
    /// This API will return partial results even when some of the volume IDs
    /// are invalid or non-existent. Invalid inputs, like empty volume ID or
    /// unknown volume ID, will be excluded from the results. For valid inputs,
    /// if the output doesn't contain information for that volume that would
    /// mean that CNS is not aware of the existence of that volume. Note that
    /// there could be duplicate volumes or missing volumes across multiple
    /// pages returned by this API when there are parallel volume provisioning
    /// operations like create, delete are in
    /// progress.
    ///   
    /// Following privileges will be required on specified entities, to perform
    /// this operation:
    /// - Cns.Searchable on RootFolder to search over all container volumes
    ///   
    /// ***Required privileges:*** Cns.Searchable
    ///
    /// ## Parameters:
    ///
    /// ### filter
    /// All container volumes matching the criteria set in the filter
    /// will be returned. A maximum of 1000 volume ids can be provided.
    /// See *CnsQueryFilter*
    ///
    /// ### selection
    /// Selection spec for the query entities to return.
    /// This is an optional parameter. All volume fields would be returned
    /// if the parameter is not specified. See *CnsQuerySelection*
    ///
    /// ## Returns:
    ///
    /// array of *CnsVolume* matching the input criteria
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: Thrown in case of invalid input arguments, like empty
    /// strings, invalid formats, invalid combination of
    /// inputs
    /// 
    /// ***CnsFault***: Thrown for all other failure scenarios
    #[inline]
    pub fn cns_query_volume(&self, filter: &dyn crate::types::traits::CnsQueryFilterTrait, selection: Option<&crate::types::structs::CnsQuerySelection>) -> Result<crate::types::structs::CnsQueryResult> {
        let input = crate::mo::cns_volume_manager::CnsQueryVolumeRequestType {filter, selection, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsQueryVolume", Some(&input))?;
        let result: crate::types::structs::CnsQueryResult = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Returns container volumes matching criteria set in the filter.
    /// 
    ///   
    /// This API will return partial results even when some of the volume IDs
    /// are invalid or non-existent. Invalid inputs, like empty volume ID or
    /// unknown volume ID, will be excluded from the results. For valid inputs,
    /// if the output doesn't contain information for that volume that would
    /// mean that CNS is not aware of the existence of that volume. Note that
    /// there could be duplicate volumes or missing volumes across multiple
    /// pages returned by this API when there are parallel volume provisioning
    /// operations like create, delete are in progress.
    ///   
    /// Following privileges will be required on specified entities, to perform
    /// this operation:
    /// - Cns.Searchable on RootFolder to search over all container volumes
    ///   
    /// ***Required privileges:*** Cns.Searchable
    ///
    /// ## Parameters:
    ///
    /// ### filter
    /// All container volumes matching the criteria set in the filter
    /// will be returned. A maximum of 1000 volume ids can be provided.
    /// See *CnsQueryFilter*
    ///
    /// ### selection
    /// Selection spec for the query entities to return.
    /// This is an optional parameter. All volume fields would be returned
    /// if the parameter is not specified. See *CnsQuerySelection*
    ///
    /// ## Returns:
    ///
    /// *Task* to track the progress and result of this operation.
    /// For result type in task, see *CnsAsyncQueryResult*
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: Thrown in case of invalid input arguments, like empty
    /// strings, invalid formats, invalid combination of
    /// inputs
    /// 
    /// ***CnsFault***: Thrown for all other failure scenarios
    #[inline]
    pub fn cns_query_async(&self, filter: &dyn crate::types::traits::CnsQueryFilterTrait, selection: Option<&crate::types::structs::CnsQuerySelection>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsQueryAsyncRequestType {filter, selection, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsQueryAsync", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Reconfigures the volume with the storage policy.
    /// 
    /// Currently the API is supported for only block volumes and only supports applying
    /// the currently associated policy.
    ///   
    /// Following privileges will be required on specified entities, to perform
    /// this operation:
    /// - Datastore.FileManagement on datastores specified in input, required for
    ///   block volume only
    /// - StoragePolicy.View on policy in the spec
    ///
    /// ## Parameters:
    ///
    /// ### volume_policy_reconfig_specs
    /// An array of spec ,
    /// currently only array of size 1 is supported.
    ///
    /// ## Returns:
    ///
    /// *Task* vCenter Task to track the progress and overall state
    /// of this operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if:
    /// - Input size is not equal to 1
    /// - Volume id in input spec is empty.
    /// - Policy string is empty.
    ///   
    /// ***NotFound***: if the volume can not be found.
    /// 
    /// ***CnsFault***: Thrown for all other failure scenario.
    #[inline]
    pub fn cns_reconfig_volume_policy(&self, volume_policy_reconfig_specs: Option<&[crate::types::structs::CnsVolumePolicyReconfigSpec]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsReconfigVolumePolicyRequestType {volume_policy_reconfig_specs, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsReconfigVolumePolicy", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Relocate container volume from the current source datastore to another
    /// destination datastore.
    /// 
    /// Currently, it supports for a single block volume only.
    ///   
    /// This API comes with the following limitations:
    /// - Any CNS control operations like attach, detach, update, expand, etc on a
    ///   volume being relocated or any other volume attached
    ///   to the same VM as the volume being relocated will
    ///   fail with CnsFault, see *CnsFault*.
    /// - VMC is not fully supported for this API.
    /// - Please see <a href="https://kb.vmware.com/s/article/90607">guidelines and
    ///   limitations of CNS relocate on vSphere</a>.
    ///   
    ///   
    /// If an array of empty spec is passed or the size of the input spec is not
    /// equal to 1, the operation will fail.
    ///   
    /// Following privileges will be required on specified entities, to perform
    /// this operation.
    /// - Datastore.FileManagement on both the source datastore, and the
    ///   destination datastore specified in input,
    ///   which is required for block volume only
    /// - Resource.ColdMigrate on the virtual machine that volume is attached to,
    ///   which is required for attached block volume only.
    /// - Datastore.AllocateSpace on the target datastore
    /// - Resource.HotMigrate on the virtual machine that volume is attached to,
    ///   if the vm is powered on, which is required for
    ///   attached block volume only
    ///   
    /// Faults that can be set in individual result entry, corresponding to each
    /// VolumeRelocateSpec instance in input:
    /// - vmodl.fault.InvalidArgument set in case of invalid input arguments,
    ///   invalid formats.
    /// - vim.fault.NotFound set in case the volume or datastore in the spec
    ///   can not be found.
    /// - vim.fault.CnsFault set in case of any other failure scenarios.
    ///
    /// ## Parameters:
    ///
    /// ### relocate_specs
    /// Specifications for volumes to be relocated. Block volume
    /// relocation should use the child class spec, see
    /// *CnsBlockVolumeRelocateSpec*.
    ///
    /// ## Returns:
    ///
    /// *Task* to track the progress and overall state of this
    /// operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***AlreadyExists***: Thrown in case volume is already migrated to the
    /// specified destination datastore.
    /// 
    /// ***InvalidArgument***: Thrown in case of invalid input arguments, such as
    /// invalid volume or datastore format, or empty volume
    /// IDs
    /// 
    /// ***NotFound***: if the volume or datastore can not be found.
    /// 
    /// ***CnsFault***: Thrown for all other failure scenario.
    #[inline]
    pub fn cns_relocate_volume(&self, relocate_specs: &[Box<dyn crate::types::traits::CnsVolumeRelocateSpecTrait>]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsRelocateVolumeRequestType {relocate_specs, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsRelocateVolume", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Initiates a task to synchronize one or more volumes based on the provided specifications.
    /// 
    /// This method allows for syncing volume properties for a single volume only.
    /// The operation is asynchronous and returns a \`Task\` object that can be used
    /// to monitor the progress and outcome of the synchronization. This API supported only
    /// for block volume.
    ///
    /// ## Parameters:
    ///
    /// ### sync_specs
    /// Specification for volume to be synchronized.
    /// At most one specification is supported for this operation.
    ///
    /// ## Returns:
    ///
    /// \`vim.Task\` vCenter Task to track the progress and overall state
    /// of this operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if:
    /// - The volume ID in an input spec is empty or malformed
    /// - This API supports input size of 1 only. If
    ///   more or less than one entries are passed as
    ///   input, this exception will be thrown.
    ///   
    /// ***NotFound***: if a volume specified in \`syncSpecs\` does not exist on the system.
    /// 
    /// ***CnsFault***: Thrown for all other CNS-related failure scenarios, such as issues
    /// with the CNS infrastructure or backend storage.
    #[inline]
    pub fn cns_sync_volume(&self, sync_specs: Option<&[crate::types::structs::CnsSyncVolumeSpec]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsSyncVolumeRequestType {sync_specs, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsSyncVolume", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Initiates an asynchronous operation to unregister volume.
    /// 
    ///   
    /// Unregistration removes the CNS metadata associated with the specified volumes,
    /// it also optionally converts to a targer volume type as specified in the
    /// *CnsUnregisterVolumeSpec.targetVolumeType*. This API is only
    /// supported for the block volume.
    ///   
    /// This is an asynchronous operation, it returns a *Task* object
    /// which can be used to monitor the progress and completion status of the
    /// unregistration process.
    ///
    /// ## Parameters:
    ///
    /// ### unregister_spec
    /// An array of *CnsUnregisterVolumeSpec* objects,
    /// each specifying a unique volume or PVC to be unregistered
    /// along with optional parameters for its post-unregistration
    /// state. At most one specification is supported for this operation.
    ///
    /// ## Returns:
    ///
    /// *Task* to track the progress and result of this operation.
    /// The task's result will indicate the success of the unregistration
    /// for all specified volumes.
    ///   
    /// Following privileges will be required on specified entities, to perform
    /// this operation:
    /// - Datastore.FileManagement on datastores specified in input, required for
    ///   block volume only
    ///   
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: Thrown if any of the `volumeId`s specified in the
    /// `unregisterSpec` do not correspond to an
    /// existing PVC in the CNS inventory.
    /// 
    /// ***InvalidState***: Thrown if a volume specified is in a state that prevents
    /// unregistration.
    /// 
    /// ***InvalidDatastore***: Thrown if the operation cannot be performed on the datastore.
    /// 
    /// ***TaskInProgress***: Thrown if the virtual storage object is busy.
    /// 
    /// ***InvalidArgument***: if:
    /// - This API supports input size of 1 only. If
    ///   more or less than one entries are passed as
    ///   input, this exception will be thrown.
    /// - This exception will be thrown when invalid
    ///   format for VolumeId *CnsVolumeId.id*
    ///   is passed, or volume IDs are empty.
    /// - This exception will be thrown when volume Id does
    ///   not belong to block volume. 
    ///   
    /// ***CnsFault***: Thrown if a general CNS-specific error occurs during the
    /// unregistration process that is not covered by more
    /// specific faults.
    /// 
    /// ***CnsNotRegisteredFault***: if the volume exists in VC but not registered as CNS
    /// volume.
    #[inline]
    pub fn cns_unregister_volume(&self, unregister_spec: Option<&[crate::types::structs::CnsUnregisterVolumeSpec]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsUnregisterVolumeRequestType {unregister_spec, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsUnregisterVolume", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Updates volume crypto, namely encrypt, deep recrypt, shallow recrypt,
    /// and decrypt for the container block volumes and all the disks in the chain.
    /// 
    ///   
    /// Following privileges will be required on specified entities, to perform
    /// this operation:
    /// - Datastore.FileManagement on all involved datastores, required for
    ///   block volumes only
    /// - Cryptographer.Encrypt on all involved datastores and on the virtual machines volumes
    ///   are attached to, required for block volumes update encrypt
    /// - Cryptographer.Recrypt on all involved datastores and on the virtual machines volumes
    ///   are attached to, required for block volumes update deep or shallow recrypt
    /// - Cryptographer.Decrypt on all involved datastores and on the virtual machines volumes
    ///   are attached to, required for block volumes update decrypt
    ///   
    /// Faults that can be set in individual result entry, corresponding to each
    /// VolumeCryptoUpdateSpec instance in input:
    /// - vmodl.fault.InvalidArgument set in case of invalid but non-empty
    ///   volume id.
    /// - vim.fault.NotFound set in case of the volume can not be found.
    /// - vim.fault.CnsFault set in case of any other failure scenario.
    ///
    /// ## Parameters:
    ///
    /// ### update_specs
    /// Specifications for volumes to be crypted.
    ///
    /// ## Returns:
    ///
    /// *Task* vCenter Task to track the progress and overall state
    /// of this operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if:
    /// - Input size is not equal to 1
    /// - Volume id in input spec is empty.
    /// - *VolumeCryptoUpdateSpec.disksCrypto.crypto*
    ///   is unset.
    /// - *VolumeCryptoUpdateSpec.disksCrypto.parent*
    ///   is set.
    ///   
    /// ***NotFound***: if the volume can not be found.
    /// 
    /// ***CnsNotRegisteredFault***: if the volume exists in VC but not registered as CNS
    /// volume.
    /// 
    /// ***CnsFault***: Thrown for all other failure scenario.
    #[inline]
    pub fn cns_update_volume_crypto(&self, update_specs: Option<&[crate::types::structs::CnsVolumeCryptoUpdateSpec]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsUpdateVolumeCryptoRequestType {update_specs, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsUpdateVolumeCrypto", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Updates volume metadata, namely labels and container cluster information for the
    /// container volumes.
    /// 
    ///   
    /// Following privileges will be required on specified entities, to perform
    /// this operation:
    /// - Datastore.FileManagement on datastores specified in input, required for
    ///   block volume only
    /// - Host.Config.Storage on vSAN file service enabled vSAN cluster, required
    ///   for file volume only
    ///   
    /// Faults that can be set in individual result entry, corresponding to each
    /// VolumeMetadataUpdateSpec instance in input:
    /// - vmodl.fault.InvalidArgument set in case of invalid but non-empty
    ///   volume id.
    /// - vim.fault.NotFound set in case of the volume can not be found.
    /// - vim.fault.CnsFault set in case of any other failure scenario.
    ///
    /// ## Parameters:
    ///
    /// ### update_specs
    /// Specifications for volumes to be updated.
    ///
    /// ## Returns:
    ///
    /// *Task* vCenter Task to track the progress and overall state
    /// of this operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if:
    /// - Input size is not equal to 1
    /// - Volume id in input spec is empty.
    /// - Volume metadata in input spec has empty
    ///   cluster info.
    /// - Entity objects in volume metadata has empty or
    ///   invalid attributes.
    /// - EntityMetadata in volume metadata contains
    ///   duplicate entity types.
    ///   
    /// ***NotFound***: if the volume can not be found.
    /// 
    /// ***CnsNotRegisteredFault***: if the volume exists in VC but not registered as CNS
    /// volume.
    /// 
    /// ***CnsFault***: Thrown for all other failure scenario.
    #[inline]
    pub fn cns_update_volume_metadata(&self, update_specs: &[crate::types::structs::CnsVolumeMetadataUpdateSpec]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cns_volume_manager::CnsUpdateVolumeMetadataRequestType {update_specs, };
        let bytes = self.client.invoke("vsan", "CnsVolumeManager", &self.mo_id, "CnsUpdateVolumeMetadata", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
