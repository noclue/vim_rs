use crate::blocking::Client;
use crate::core::client::Result;
/// The *DistributedVirtualSwitchManager* provides methods
/// that support the following operations:
/// - Backup and restore operations for *VmwareDistributedVirtualSwitch*
///   and associated *DistributedVirtualPortgroup* managed objects.
/// - Query operations for information about portgroups and distributed
///   virtual switches.
/// - Distributed virtual switch configuration update operations.
#[derive(Clone)]
pub struct DistributedVirtualSwitchManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl DistributedVirtualSwitchManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// This operation returns a list of compatibility results.
    /// 
    /// Each compatibility result
    /// is an object that has a host property and optionally a fault which would
    /// be populated only if that host is not compatible with a given dvsProductSpec.
    /// All filters in hostFilerSpecs are ANDed to derive the intersection of hosts against
    /// which compatibility is checked. If caller did not have view privileges on the
    /// host entity in an element of the CompatibilityResult array, then that entire
    /// element would be removed from the CompatibilityResult array.
    /// Typical uses:
    /// - For the createDVS situation, hostFilterSpec is of type HostDvsFilterSpec and DvsProductSpec
    ///   will have newSwitchProductSpec set.
    /// - For the Add-Host-To-DVS situation, you can use either HostDvsFilterSpec or
    ///   HostDvsMembershipFilter with inclusive being false, and pass the DVS in DvsProductSpec.
    /// - For the Upgrade-DVS situation, you can use either HostDvsFilterSpec or
    ///   HostDvsMembershipFilter with inclusive being true, and pass the new desired ProductSpec
    ///   for DVS in newSwitchProductSpec.
    ///   
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### host_container
    /// The container of hosts on which we check the compatibility.
    /// This container can be a datacenter, folder, or computeResource.
    /// We can also include all the hosts in the hierarchy with container
    /// as root of the tree.
    ///
    /// ### dvs_product_spec
    /// The productSpec of a DistributedVirtualSwitch. If not
    /// set, it is assumed to be the default one used for
    /// DistributedVirtualSwitch creation for current version.
    ///
    /// ### host_filter_spec
    /// The hosts against which to check compatibility. This is a
    /// filterSpec and users can use this to specify all hosts in a
    /// container (datacenter, folder, or computeResource), an array
    /// of hosts, or hosts that might or might not be a DVS member.
    #[inline]
    pub fn query_dvs_check_compatibility(&self, host_container: &crate::types::structs::DistributedVirtualSwitchManagerHostContainer, dvs_product_spec: Option<&crate::types::structs::DistributedVirtualSwitchManagerDvsProductSpec>, host_filter_spec: Option<&[Box<dyn crate::types::traits::DistributedVirtualSwitchManagerHostDvsFilterSpecTrait>]>) -> Result<Option<Vec<crate::types::structs::DistributedVirtualSwitchManagerCompatibilityResult>>> {
        let input = crate::mo::distributed_virtual_switch_manager::QueryDvsCheckCompatibilityRequestType {host_container, dvs_product_spec, host_filter_spec, };
        let bytes_opt = self.client.invoke_optional("", "DistributedVirtualSwitchManager", &self.mo_id, "QueryDvsCheckCompatibility", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Export the configuration for entities specified in the
    /// <code>selectionSet</code> parameter.
    /// 
    /// You can use this method only
    /// for a *VmwareDistributedVirtualSwitch* and its
    /// associated *DistributedVirtualPortgroup* objects.
    /// 
    /// Use the *DistributedVirtualSwitchManager.DVSManagerImportEntity_Task* method to restore the entity
    /// to the state represented by the exported configuration.
    /// You can also use the exported configuration to create
    /// a new switch or portgroup.
    ///
    /// ## Parameters:
    ///
    /// ### selection_set
    /// The selection criteria for a set of
    /// entities to export the configuration.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which
    /// to monitor the operation. After successful completion, the
    /// *Task*.*Task.info*.*TaskInfo.result*
    /// property contains the *EntityBackupConfig* object.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If entity in selectionSet doesn't exist.
    /// 
    /// ***BackupBlobWriteFailure***: if failed to create backup config blob.
    #[inline]
    pub fn dvs_manager_export_entity_task(&self, selection_set: &[Box<dyn crate::types::traits::SelectionSetTrait>]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::distributed_virtual_switch_manager::DvsManagerExportEntityRequestType {selection_set, };
        let bytes = self.client.invoke("", "DistributedVirtualSwitchManager", &self.mo_id, "DVSManagerExportEntity_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Get all VPC network spans.
    /// 
    /// Each span is represented by a
    /// *DistributedVirtualSwitchManagerSpanInfo*. If no spans exist,
    /// the function may return an empty list.
    /// 
    /// ***Since:*** vSphere API Release 9.1.0.0
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### span_id
    /// If spanId is specified, returns the span with the given ID.
    /// If spanId is not specified, returns all spans currently configured in the
    /// system.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the span does not exist.
    #[inline]
    pub fn get_vpc_network_span(&self, span_id: Option<&str>) -> Result<Option<Vec<crate::types::structs::DistributedVirtualSwitchManagerSpanInfo>>> {
        let input = crate::mo::distributed_virtual_switch_manager::GetVpcNetworkSpanRequestType {span_id, };
        let bytes_opt = self.client.invoke_optional("", "DistributedVirtualSwitchManager", &self.mo_id, "GetVpcNetworkSpan", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Import the configuration of entities specified in
    /// *EntityBackupConfig*.
    /// 
    /// You can restore the
    /// existing configuration to the state represented by the
    /// backup configuration. You can also use the backup
    /// configuration to create a new switch or portgroup.
    /// See *EntityImportType_enum*.
    ///
    /// ## Parameters:
    ///
    /// ### entity_backup
    /// Configuration of one or more entities to be imported.
    /// The entity backup configuration is returned
    /// by the *DistributedVirtualSwitchManager.DVSManagerExportEntity_Task* method.
    ///
    /// ### import_type
    /// Specifies whether to create a new configuration
    /// or restore a previous configuration. See *EntityImportType_enum* for valid values.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which
    /// to monitor the operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If entity in *EntityBackupConfig.key* doesn't exist.
    /// 
    /// ***DvsFault***: if operation fails on any host.
    #[inline]
    pub fn dvs_manager_import_entity_task(&self, entity_backup: &[crate::types::structs::EntityBackupConfig], import_type: &str) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::distributed_virtual_switch_manager::DvsManagerImportEntityRequestType {entity_backup, import_type, };
        let bytes = self.client.invoke("", "DistributedVirtualSwitchManager", &self.mo_id, "DVSManagerImportEntity_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Returns the portgroup identified by the key within the specified VDS
    /// identified by its UUID.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### switch_uuid
    /// The UUID of the *DistributedVirtualSwitch*.
    ///
    /// ### portgroup_key
    /// The key that identifies a
    /// *DistributedVirtualPortgroup*.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *DistributedVirtualPortgroup*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If the portgroup for the specified inputs was not found.
    /// 
    /// ***NotSupported***: If the operation is not supported.
    #[inline]
    pub fn dvs_manager_lookup_dv_port_group(&self, switch_uuid: &str, portgroup_key: &str) -> Result<Option<crate::types::structs::ManagedObjectReference>> {
        let input = crate::mo::distributed_virtual_switch_manager::DvsManagerLookupDvPortGroupRequestType {switch_uuid, portgroup_key, };
        let bytes_opt = self.client.invoke_optional("", "DistributedVirtualSwitchManager", &self.mo_id, "DVSManagerLookupDvPortGroup", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// This operation returns a list of hosts that are compatible with
    /// the given DistributedVirtualSwitch product specification.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### container
    /// Where to look for hosts. Supported types of objects for
    /// this parameter are *Datacenter*,
    /// *ComputeResource* and *Folder*.
    /// 
    /// Refers instance of *ManagedEntity*.
    ///
    /// ### recursive
    /// Whether to search for hosts in the subfolders,
    /// if applicable. In the case when container is a *Datacenter*,
    /// the recursive flag is applied to its HostFolder.
    ///
    /// ### dvs
    /// Search the host based on the specification published in the
    /// *DVSCapability.compatibleHostComponentProductInfo*
    /// of a *DistributedVirtualSwitch*. If not
    /// set, it is assumed to be the specification that a
    /// DistributedVirtualSwitch would have if it is created
    /// with the default *DistributedVirtualSwitchProductSpec*.
    /// 
    /// Refers instance of *DistributedVirtualSwitch*.
    ///
    /// ## Returns:
    ///
    /// Refers instances of *HostSystem*.
    #[inline]
    pub fn query_compatible_host_for_existing_dvs(&self, container: &crate::types::structs::ManagedObjectReference, recursive: bool, dvs: &crate::types::structs::ManagedObjectReference) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let input = crate::mo::distributed_virtual_switch_manager::QueryCompatibleHostForExistingDvsRequestType {container, recursive, dvs, };
        let bytes_opt = self.client.invoke_optional("", "DistributedVirtualSwitchManager", &self.mo_id, "QueryCompatibleHostForExistingDvs", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// This operation returns a list of hosts that are compatible with
    /// the given DistributedVirtualSwitch product specification.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### container
    /// Where to look for hosts. Supported types of objects for
    /// this parameter are *Datacenter*,
    /// *ComputeResource* and *Folder*.
    /// 
    /// Refers instance of *ManagedEntity*.
    ///
    /// ### recursive
    /// Whether to search for hosts in the subfolders,
    /// if applicable. In the case when container is a *Datacenter*,
    /// the recursive flag is applied to its HostFolder.
    ///
    /// ### switch_product_spec
    /// The productSpec of a *DistributedVirtualSwitch*.
    /// If not set, it is assumed to be the default one used for
    /// DistributedVirtualSwitch creation.
    ///
    /// ## Returns:
    ///
    /// Refers instances of *HostSystem*.
    #[inline]
    pub fn query_compatible_host_for_new_dvs(&self, container: &crate::types::structs::ManagedObjectReference, recursive: bool, switch_product_spec: Option<&crate::types::structs::DistributedVirtualSwitchProductSpec>) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let input = crate::mo::distributed_virtual_switch_manager::QueryCompatibleHostForNewDvsRequestType {container, recursive, switch_product_spec, };
        let bytes_opt = self.client.invoke_optional("", "DistributedVirtualSwitchManager", &self.mo_id, "QueryCompatibleHostForNewDvs", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// This operation returns a list of host product specifications that
    /// are compatible with the given DistributedVirtualSwitch product
    /// specification.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### switch_product_spec
    /// The productSpec of a *DistributedVirtualSwitch*.
    /// If not set, it is assumed to be the default one used for
    /// DistributedVirtualSwitch creation.
    #[inline]
    pub fn query_dvs_compatible_host_spec(&self, switch_product_spec: Option<&crate::types::structs::DistributedVirtualSwitchProductSpec>) -> Result<Option<Vec<crate::types::structs::DistributedVirtualSwitchHostProductSpec>>> {
        let input = crate::mo::distributed_virtual_switch_manager::QueryDvsCompatibleHostSpecRequestType {switch_product_spec, };
        let bytes_opt = self.client.invoke_optional("", "DistributedVirtualSwitchManager", &self.mo_id, "QueryDvsCompatibleHostSpec", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// This operation returns a list of vmnics which are compatible
    /// with the given DistributedVirtualSwitch product specification.
    /// 
    /// ***Since:*** vSphere API Release 8.0.0.1
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### hosts
    /// The array of hosts on which the query is to be made to
    /// fetch valid PhysicalNics on each host.
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ### dvs
    /// The distributed virtual switch on which the query is to be
    /// made.
    /// 
    /// Refers instance of *DistributedVirtualSwitch*.
    #[inline]
    pub fn query_compatible_vmnics_from_hosts(&self, hosts: Option<&[crate::types::structs::ManagedObjectReference]>, dvs: &crate::types::structs::ManagedObjectReference) -> Result<Option<Vec<crate::types::structs::DvsManagerPhysicalNicsList>>> {
        let input = crate::mo::distributed_virtual_switch_manager::QueryCompatibleVmnicsFromHostsRequestType {hosts, dvs, };
        let bytes_opt = self.client.invoke_optional("", "DistributedVirtualSwitchManager", &self.mo_id, "QueryCompatibleVmnicsFromHosts", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// This operation returns the DistributedVirtualSwitch or
    /// DistributedVirtualPortgroup configuration target on a host.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// The host on which the query is to be made. If called
    /// directly on the host this parameter need not be specified.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ### dvs
    /// The distributed virtual switch on which the query is to be
    /// made. If unspecified the config target will encompass all the
    /// distributed virtual switches available on the host.
    /// 
    /// Refers instance of *DistributedVirtualSwitch*.
    #[inline]
    pub fn query_dvs_config_target(&self, host: Option<&crate::types::structs::ManagedObjectReference>, dvs: Option<&crate::types::structs::ManagedObjectReference>) -> Result<crate::types::structs::DvsManagerDvsConfigTarget> {
        let input = crate::mo::distributed_virtual_switch_manager::QueryDvsConfigTargetRequestType {host, dvs, };
        let bytes = self.client.invoke("", "DistributedVirtualSwitchManager", &self.mo_id, "QueryDvsConfigTarget", Some(&input))?;
        let result: crate::types::structs::DvsManagerDvsConfigTarget = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// This operation indicates which version-specific DVS features are
    /// available for the given DistributedVirtualSwitch product specification.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### switch_product_spec
    /// The productSpec of a *DistributedVirtualSwitch*.
    /// If not set, it is assumed to be the default one used for
    /// DistributedVirtualSwitch creation.
    #[inline]
    pub fn query_dvs_feature_capability(&self, switch_product_spec: Option<&crate::types::structs::DistributedVirtualSwitchProductSpec>) -> Result<Option<Box<dyn crate::types::traits::DvsFeatureCapabilityTrait>>> {
        let input = crate::mo::distributed_virtual_switch_manager::QueryDvsFeatureCapabilityRequestType {switch_product_spec, };
        let bytes_opt = self.client.invoke_optional("", "DistributedVirtualSwitchManager", &self.mo_id, "QueryDvsFeatureCapability", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// This operation returns a list of network offload specifications that are
    /// compatible with the given DistributedVirtualSwitch product specification.
    /// 
    /// ***Since:*** vSphere API Release 8.0.0.1
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### switch_product_spec
    /// The productSpec of a
    /// *DistributedVirtualSwitch*.
    #[inline]
    pub fn query_supported_network_offload_spec(&self, switch_product_spec: &crate::types::structs::DistributedVirtualSwitchProductSpec) -> Result<Option<Vec<crate::types::structs::DistributedVirtualSwitchNetworkOffloadSpec>>> {
        let input = crate::mo::distributed_virtual_switch_manager::QuerySupportedNetworkOffloadSpecRequestType {switch_product_spec, };
        let bytes_opt = self.client.invoke_optional("", "DistributedVirtualSwitchManager", &self.mo_id, "QuerySupportedNetworkOffloadSpec", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// This operation returns a list of switch product specifications that
    /// are supported by the vCenter Server.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### recommended
    /// If set to true, return only the recommended versions.
    /// If set to false, return only the not recommended versions.
    /// If unset, return all supported versions.
    #[inline]
    pub fn query_available_dvs_spec(&self, recommended: Option<bool>) -> Result<Option<Vec<crate::types::structs::DistributedVirtualSwitchProductSpec>>> {
        let input = crate::mo::distributed_virtual_switch_manager::QueryAvailableDvsSpecRequestType {recommended, };
        let bytes_opt = self.client.invoke_optional("", "DistributedVirtualSwitchManager", &self.mo_id, "QueryAvailableDvsSpec", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// This operation returns a DistributedVirtualSwitch given a UUID.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### uuid
    /// -
    ///
    /// ## Returns:
    ///
    /// Refers instance of *DistributedVirtualSwitch*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If a switch with the UUID doesn't exist.
    #[inline]
    pub fn query_dvs_by_uuid(&self, uuid: &str) -> Result<Option<crate::types::structs::ManagedObjectReference>> {
        let input = crate::mo::distributed_virtual_switch_manager::QueryDvsByUuidRequestType {uuid, };
        let bytes_opt = self.client.invoke_optional("", "DistributedVirtualSwitchManager", &self.mo_id, "QueryDvsByUuid", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Update the Distributed Switch configuration on the hosts to bring them in sync with the
    /// current configuration in vCenter Server.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Parameters:
    ///
    /// ### hosts
    /// The hosts to be rectified.
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// Returns a *Task* object with which to monitor the operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***DvsFault***: if operation fails on any host or if there are other update failures.
    #[inline]
    pub fn rectify_dvs_on_host_task(&self, hosts: &[crate::types::structs::ManagedObjectReference]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::distributed_virtual_switch_manager::RectifyDvsOnHostRequestType {hosts, };
        let bytes = self.client.invoke("", "DistributedVirtualSwitchManager", &self.mo_id, "RectifyDvsOnHost_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
