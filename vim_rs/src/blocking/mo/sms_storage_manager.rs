use crate::blocking::Client;
use crate::core::client::Result;
/// The *SmsStorageManager* managed object (SMS) provides methods to retrieve
/// information about available storage topology, capabilities, and state.
/// 
/// SMS establishes and maintains connections with VASA providers. SMS retrieves
/// information about storage availability from the providers, and clients can use
/// the SMS API to perform the following operations.
/// - Identify VASA providers.
/// - Retrieve information about storage arrays.
/// - Identify vSphere inventory entities (hosts and datastores)
///   which are associated with external storage entities on the storage arrays.
#[derive(Clone)]
pub struct SmsStorageManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl SmsStorageManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Get the list of storage arrays managed by all the registered VASA providers.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### provider_id
    /// List of *SmsProviderInfo.uid* for the VASA
    /// provider objects.
    ///
    /// ## Returns:
    ///
    /// List of data objects containing information about
    /// StorageArray.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If the given providerId does not have any
    /// reference.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while
    /// processing the query request.
    #[inline]
    pub fn query_array(&self, provider_id: Option<&[String]>) -> Result<Option<Vec<crate::types::structs::StorageArray>>> {
        let input = crate::mo::sms_storage_manager::QueryArrayRequestType {provider_id, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryArray", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get the StorageArray object that is associated with the
    /// ScsiLun.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### canonical_name
    /// *ScsiLun.canonicalName*
    /// of ScsiLun
    ///
    /// ## Returns:
    ///
    /// StorageArray for the for the ScsiLun.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while
    /// processing the query request.
    #[inline]
    pub fn query_array_associated_with_lun(&self, canonical_name: &str) -> Result<Option<crate::types::structs::StorageArray>> {
        let input = crate::mo::sms_storage_manager::QueryArrayAssociatedWithLunRequestType {canonical_name, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryArrayAssociatedWithLun", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Query Backing Storage Pools for StorageLun or StorageFileSystem.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### entity_id
    /// Unique identifier of a StorageLun or StorageFileSystem.
    ///
    /// ### entity_type
    /// Entity type of the entity specified using entityId. This can be either
    /// StorageLun or StorageFileSystem.
    ///
    /// ## Returns:
    ///
    /// Array of BackingStoragePool*BackingStoragePool* associated with specified StorageLun or StorageFileSystem.
    /// If entityId is null then API returns all the BackingStoragePools of the specified type.
    /// If both entityId and entityType are not specified then API returns all the BackingStoragePools available.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified entityId does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while processing the query request.
    #[inline]
    pub fn query_associated_backing_storage_pool(&self, entity_id: Option<&str>, entity_type: Option<&str>) -> Result<Option<Vec<crate::types::structs::BackingStoragePool>>> {
        let input = crate::mo::sms_storage_manager::QueryAssociatedBackingStoragePoolRequestType {entity_id, entity_type, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryAssociatedBackingStoragePool", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Query BackingStoragePools for the given set of datastores.
    /// 
    /// Available information for all types of BackingStoragePools*BackingStoragePoolType_enum*
    /// for every input datastore is returned as part of the result.
    /// More than one datastore can map to same set of BackingStoragePools.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### datastore
    /// Array containing references to *Datastore* objects.
    /// 
    /// Refers instances of *Datastore*.
    ///
    /// ## Returns:
    ///
    /// *DatastoreBackingPoolMapping*
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if any *Datastore* in the specified input array does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while processing the query request.
    #[inline]
    pub fn query_datastore_backing_pool_mapping(&self, datastore: &[crate::types::structs::ManagedObjectReference]) -> Result<Vec<crate::types::structs::DatastoreBackingPoolMapping>> {
        let input = crate::mo::sms_storage_manager::QueryDatastoreBackingPoolMappingRequestType {datastore, };
        let bytes = self.client.invoke("sms", "SmsStorageManager", &self.mo_id, "QueryDatastoreBackingPoolMapping", Some(&input))?;
        let result: Vec<crate::types::structs::DatastoreBackingPoolMapping> = crate::core::client::unmarshal_array(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Get the capability for the given datastore.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### datastore
    /// reference to *Datastore*
    /// 
    /// Refers instance of *Datastore*.
    ///
    /// ## Returns:
    ///
    /// A data object containing information about StorageCapability.
    /// If the VMFS datastore have heterogeneous Luns (in case of VMFS extends),
    /// *StorageCapability.description* will be empty.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while
    /// processing the query request.
    #[inline]
    pub fn query_datastore_capability(&self, datastore: &crate::types::structs::ManagedObjectReference) -> Result<Option<crate::types::structs::StorageCapability>> {
        let input = crate::mo::sms_storage_manager::QueryDatastoreCapabilityRequestType {datastore, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryDatastoreCapability", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Deprecated as of SMS API 3.0, use *SmsStorageManager.QueryDrsMigrationCapabilityForPerformanceEx*.
    /// 
    /// Query the provider to figure out whether Storage DRS should
    /// migrate VMDKs between the two given datastores.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### src_datastore
    /// Reference to the source *Datastore*
    /// 
    /// Refers instance of *Datastore*.
    ///
    /// ### dst_datastore
    /// Reference to the destination *Datastore*
    /// 
    /// Refers instance of *Datastore*.
    ///
    /// ## Returns:
    ///
    /// true if VM migration is recommended from srcDatastore
    /// to dstDatastore.
    /// false if VM migration is not recommended from
    /// srcDatastore to dstDatastore.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while
    /// processing the query request.
    #[inline]
    pub fn query_drs_migration_capability_for_performance(&self, src_datastore: &crate::types::structs::ManagedObjectReference, dst_datastore: &crate::types::structs::ManagedObjectReference) -> Result<bool> {
        let input = crate::mo::sms_storage_manager::QueryDrsMigrationCapabilityForPerformanceRequestType {src_datastore, dst_datastore, };
        let bytes = self.client.invoke("sms", "SmsStorageManager", &self.mo_id, "QueryDrsMigrationCapabilityForPerformance", Some(&input))?;
        let result: bool = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Deprecated as of SMS API 5.0.
    /// 
    /// Query available VASA providers for I/O performance based migration recommendations
    /// for all pair combinations of the given set of datastores.
    /// 
    /// Datastore pairs for which
    /// a recommendation cannot be obtained are not included in the result.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### datastore
    /// Array containing references to *Datastore* objects.
    /// 
    /// Refers instances of *Datastore*.
    ///
    /// ## Returns:
    ///
    /// *DrsMigrationCapabilityResult*
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if any *Datastore* in the specified input array does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while processing the query request.
    #[inline]
    pub fn query_drs_migration_capability_for_performance_ex(&self, datastore: &[crate::types::structs::ManagedObjectReference]) -> Result<crate::types::structs::DrsMigrationCapabilityResult> {
        let input = crate::mo::sms_storage_manager::QueryDrsMigrationCapabilityForPerformanceExRequestType {datastore, };
        let bytes = self.client.invoke("sms", "SmsStorageManager", &self.mo_id, "QueryDrsMigrationCapabilityForPerformanceEx", Some(&input))?;
        let result: crate::types::structs::DrsMigrationCapabilityResult = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Query for fault domains based on the query spec.
    /// 
    /// If spec is null, SMS
    /// will return all the root fault domains only.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### filter
    /// spec for the query operation.
    ///
    /// ## Returns:
    ///
    /// all the fault domains based on the query spec.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if invalid input is provided.
    /// 
    /// ***NotFound***: if the specified providerId in the spec does not exist
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while processing the
    /// query request.
    #[inline]
    pub fn query_fault_domain(&self, filter: Option<&crate::types::structs::FaultDomainFilter>) -> Result<Option<Vec<Box<dyn crate::types::traits::FaultDomainIdTrait>>>> {
        let input = crate::mo::sms_storage_manager::QueryFaultDomainRequestType {filter, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryFaultDomain", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get the StorageFileSystem data objects for the Array.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### array_id
    /// *StorageArray.uuid* for the StorageArray
    /// object.
    ///
    /// ## Returns:
    ///
    /// List of data objects containing information about
    /// StorageFileSystem.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while
    /// processing the query request.
    #[inline]
    pub fn query_file_system_associated_with_array(&self, array_id: &str) -> Result<Option<Vec<crate::types::structs::StorageFileSystem>>> {
        let input = crate::mo::sms_storage_manager::QueryFileSystemAssociatedWithArrayRequestType {array_id, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryFileSystemAssociatedWithArray", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get HostSystem managed entities that share the StorageLun.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### scsi_3_id
    /// *StorageLun.uuid* for the StorageLun
    /// object.
    ///
    /// ### array_id
    /// *StorageArray.uuid* for the StorageArray
    /// object.
    ///
    /// ## Returns:
    ///
    /// List of HostSystems.
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while
    /// processing the query request.
    #[inline]
    pub fn query_host_associated_with_lun(&self, scsi_3_id: &str, array_id: &str) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let input = crate::mo::sms_storage_manager::QueryHostAssociatedWithLunRequestType {scsi_3_id, array_id, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryHostAssociatedWithLun", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get the list of StorageLun data objects that for the Array.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### array_id
    /// *StorageArray.uuid* for the StorageArray
    /// object.
    ///
    /// ## Returns:
    ///
    /// List of data object containing information about
    /// StorageLun.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while
    /// processing the query request.
    #[inline]
    pub fn query_lun_associated_with_array(&self, array_id: &str) -> Result<Option<Vec<crate::types::structs::StorageLun>>> {
        let input = crate::mo::sms_storage_manager::QueryLunAssociatedWithArrayRequestType {array_id, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryLunAssociatedWithArray", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get the StorageLun data objects that are associated with StoragePort.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### port_id
    /// *StoragePort.uuid* for the StoragePort
    /// object.
    ///
    /// ### array_id
    /// *StorageArray.uuid* for the StorageArray
    /// object.
    ///
    /// ## Returns:
    ///
    /// List of data objects containing information about
    /// StorageLun.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while
    /// processing the query request.
    #[inline]
    pub fn query_lun_associated_with_port(&self, port_id: &str, array_id: &str) -> Result<Option<Vec<crate::types::structs::StorageLun>>> {
        let input = crate::mo::sms_storage_manager::QueryLunAssociatedWithPortRequestType {port_id, array_id, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryLunAssociatedWithPort", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get NFS datastore managed entity that are associated with
    /// StorageFileSystem.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### file_system_id
    /// *StorageFileSystem.uuid* for the
    /// StorageFileSystem object
    ///
    /// ### array_id
    /// *StorageArray.uuid* for the StorageArray
    /// object.
    ///
    /// ## Returns:
    ///
    /// Nas datastore for the storage file system id.
    /// 
    /// Refers instance of *Datastore*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while
    /// processing the query request.
    #[inline]
    pub fn query_nfs_datastore_associated_with_file_system(&self, file_system_id: &str, array_id: &str) -> Result<Option<crate::types::structs::ManagedObjectReference>> {
        let input = crate::mo::sms_storage_manager::QueryNfsDatastoreAssociatedWithFileSystemRequestType {file_system_id, array_id, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryNfsDatastoreAssociatedWithFileSystem", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get the StoragePort data objects that are associated with Array.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### array_id
    /// *StorageArray.uuid* for the StorageArray
    /// object.
    ///
    /// ## Returns:
    ///
    /// List of data objects containing information about
    /// StoragePort.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while
    /// processing the query request.
    #[inline]
    pub fn query_port_associated_with_array(&self, array_id: &str) -> Result<Option<Vec<Box<dyn crate::types::traits::StoragePortTrait>>>> {
        let input = crate::mo::sms_storage_manager::QueryPortAssociatedWithArrayRequestType {array_id, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryPortAssociatedWithArray", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get the StoragePort data object that is associated with LUN.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### scsi_3_id
    /// *StorageLun.uuid* for the StorageLun
    /// object.
    ///
    /// ### array_id
    /// *StorageArray.uuid* for the StorageArray
    /// object.
    ///
    /// ## Returns:
    ///
    /// A data object containing information about StoragePort.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while
    /// processing the query request.
    #[inline]
    pub fn query_port_associated_with_lun(&self, scsi_3_id: &str, array_id: &str) -> Result<Option<Box<dyn crate::types::traits::StoragePortTrait>>> {
        let input = crate::mo::sms_storage_manager::QueryPortAssociatedWithLunRequestType {scsi_3_id, array_id, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryPortAssociatedWithLun", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get the StoragePort data objects that are associated with Processor.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### processor_id
    /// *StorageProcessor.uuid* for the
    /// StorageProcessor object.
    ///
    /// ### array_id
    /// *StorageArray.uuid* for the StorageArray
    /// object.
    ///
    /// ## Returns:
    ///
    /// List of data objects containing information about
    /// StoragePort.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while
    /// processing the query request.
    #[inline]
    pub fn query_port_associated_with_processor(&self, processor_id: &str, array_id: &str) -> Result<Option<Vec<Box<dyn crate::types::traits::StoragePortTrait>>>> {
        let input = crate::mo::sms_storage_manager::QueryPortAssociatedWithProcessorRequestType {processor_id, array_id, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryPortAssociatedWithProcessor", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get the StorageProcessor data objects that are associated with Array.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### array_id
    /// *StorageArray.uuid* for the StorageArray
    /// object.
    ///
    /// ## Returns:
    ///
    /// List of data objects containing information about
    /// StorageProcessor.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while
    /// processing the query request.
    #[inline]
    pub fn query_processor_associated_with_array(&self, array_id: &str) -> Result<Option<Vec<crate::types::structs::StorageProcessor>>> {
        let input = crate::mo::sms_storage_manager::QueryProcessorAssociatedWithArrayRequestType {array_id, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryProcessorAssociatedWithArray", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get the list of Providers that are currently registered
    /// with StorageManager.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Returns:
    ///
    /// List of Providers.
    /// 
    /// Refers instances of *SmsProvider*.
    ///
    /// ## Errors:
    ///
    /// ***QueryExecutionFault***: if an error is encountered while processing the
    /// query request.
    #[inline]
    pub fn query_provider(&self) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryProvider", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Query for replication group details based on the query filter spec.
    /// 
    /// The replication
    /// group id list in the filter spec cannot be null or empty.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### rg_filter
    /// -
    ///
    /// ## Returns:
    ///
    /// An array of *GroupOperationResult* elements.
    /// The length of the result array must be the same as the input.
    /// In the result array, each entry is either a
    /// *QueryReplicationGroupSuccessResult* (for success), or a
    /// *GroupErrorResult* (for failure).
    /// 
    /// The following fault may be set in error result entry:
    /// - *NotFound* if the replication group cannot be found.
    /// - *ProviderUnavailable* if the provider for the entity is temporarily unavailable.
    /// - *InactiveProvider* if the provider for the entity is not active.
    /// - *ProviderBusy* if the provider for the entity is busy.
    /// - *NotImplemented* if the provider does not implement this function.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if *ReplicationGroupFilter.groupId* is null or empty.
    /// 
    /// ***ServiceNotInitialized***: if SMS service is not initialized.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while processing the query request.
    #[inline]
    pub fn query_replication_group_info(&self, rg_filter: &crate::types::structs::ReplicationGroupFilter) -> Result<Option<Vec<Box<dyn crate::types::traits::GroupOperationResultTrait>>>> {
        let input = crate::mo::sms_storage_manager::QueryReplicationGroupInfoRequestType {rg_filter, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryReplicationGroupInfo", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Query storage containers that are retrieved from VASA providers.
    /// 
    /// Stretched container with
    /// UNREPORTED sync status is not included in returned result.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### container_spec
    /// *StorageContainerSpec*
    ///
    /// ## Returns:
    ///
    /// *StorageContainerResult*
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the input provided as part of *StorageContainerSpec* is not found.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while processing the query request.
    #[inline]
    pub fn query_storage_container(&self, container_spec: Option<&crate::types::structs::StorageContainerSpec>) -> Result<Option<crate::types::structs::StorageContainerResult>> {
        let input = crate::mo::sms_storage_manager::QueryStorageContainerRequestType {container_spec, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryStorageContainer", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get VMFS Datastore managed entity that are associated with
    /// StorageLun.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### scsi_3_id
    /// *StorageLun.uuid* for the StorageLun object
    ///
    /// ### array_id
    /// *StorageArray.uuid* for the StorageArray
    /// object.
    ///
    /// ## Returns:
    ///
    /// Vmfs datastore for the file system id.
    /// 
    /// Refers instance of *Datastore*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while
    /// processing the query request.
    #[inline]
    pub fn query_vmfs_datastore_associated_with_lun(&self, scsi_3_id: &str, array_id: &str) -> Result<Option<crate::types::structs::ManagedObjectReference>> {
        let input = crate::mo::sms_storage_manager::QueryVmfsDatastoreAssociatedWithLunRequestType {scsi_3_id, array_id, };
        let bytes_opt = self.client.invoke_optional("sms", "SmsStorageManager", &self.mo_id, "QueryVmfsDatastoreAssociatedWithLun", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// SMS pushes the latest CA root certificates and CRLs to all registered VASA providers.
    /// 
    /// ***Required privileges:*** StorageViews.ConfigureService
    ///
    /// ## Parameters:
    ///
    /// ### provider_id
    /// *SmsProviderInfo.uid* for providers
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if there exists no provider for a *SmsProviderInfo.uid* in providerId
    /// 
    /// ***InvalidArgument***: if a *SmsProviderInfo.uid* in providerId is invalid.
    /// 
    /// ***CertificateRefreshFailed***: if an error is encountered while refreshing
    /// root certificates and CRLs for any provider.
    #[inline]
    pub fn sms_refresh_ca_certificates_and_cr_ls_task(&self, provider_id: Option<&[String]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::sms_storage_manager::SmsRefreshCaCertificatesAndCrLsRequestType {provider_id, };
        let bytes = self.client.invoke("sms", "SmsStorageManager", &self.mo_id, "SmsRefreshCACertificatesAndCRLs_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Register the provider and issue a sync operation on it.
    /// 
    /// ***Required privileges:*** StorageViews.ConfigureService
    ///
    /// ## Parameters:
    ///
    /// ### provider_spec
    /// *SmsProviderSpec*
    /// containing parameters needed to register the
    /// provider
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if invalid input is provided.
    /// 
    /// ***AlreadyExists***: if the provider already exists.
    /// 
    /// ***ProviderRegistrationFault***: if an error is encountered during the
    /// registration operation. For instance, *IncorrectUsernamePassword*
    /// is thrown if the login credentials are incorrect. *CertificateNotTrusted*
    /// is thrown if the provider identifies itself with an untrusted certificate.
    #[inline]
    pub fn register_provider_task(&self, provider_spec: &dyn crate::types::traits::SmsProviderSpecTrait) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::sms_storage_manager::RegisterProviderRequestType {provider_spec, };
        let bytes = self.client.invoke("sms", "SmsStorageManager", &self.mo_id, "RegisterProvider_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Unregister the provider.
    /// 
    /// ***Required privileges:*** StorageViews.ConfigureService
    ///
    /// ## Parameters:
    ///
    /// ### provider_id
    /// *SmsProviderInfo.uid* for
    /// the provider
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if invalid input is provided.
    /// 
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***ProviderUnregistrationFault***: if provider service is not available or
    /// any exception is thrown by the VASA provider
    /// during unregister provider.
    #[inline]
    pub fn unregister_provider_task(&self, provider_id: &str) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::sms_storage_manager::UnregisterProviderRequestType {provider_id, };
        let bytes = self.client.invoke("sms", "SmsStorageManager", &self.mo_id, "UnregisterProvider_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Upgrade VASA Provider registered to vCenter/SMS to maximum common version supported by both
    /// VASA Provider and SMS.
    /// 
    /// ***Required privileges:*** StorageViews.ConfigureService
    ///
    /// ## Parameters:
    ///
    /// ### upgrade_spec
    /// *VASAProviderUpgradeSpec* containing parameter to upgrade the
    /// VASA Provider. If spec is for non VVOL VASA Provider, then exception is thrown.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***SmsFault***: If there is any error encountered while processing request
    #[inline]
    pub fn upgrade_vasa_provider_task(&self, upgrade_spec: &crate::types::structs::VasaProviderUpgradeSpec) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::sms_storage_manager::UpgradeVasaProviderRequestType {upgrade_spec, };
        let bytes = self.client.invoke("sms", "SmsStorageManager", &self.mo_id, "UpgradeVASAProvider_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
