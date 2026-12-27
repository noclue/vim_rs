use crate::blocking::Client;
use crate::core::client::Result;
/// The *PbmProfileProfileManager* supports operations on virtual machine storage profiles.
/// 
/// A Storage Policy API profile consists of a set of _subprofiles_.
/// A subprofile corresponds to a _rule set_ in the vSphere Web Client.
/// 
/// Virtual machine storage profiles specify the storage requirements
/// for virtual machine files. You use the vSphere Web Client to define virtual machine
/// storage profiles. The requirements
/// (*PbmCapabilityProfile*.*PbmCapabilityProfile.constraints*)
/// impose constraints on the placement of virtual machine files.
/// 
/// The Storage Policy Server also supports datastore profiles. Datastore profiles
/// define storage capabilities. Storage capabilities are resources defined by
/// storage providers. Storage requirements are based on storage capabilities.
/// When you associate a storage profile with a virtual machine or virtual disk,
/// the Server sends the profile to the storage provider. When you perform compliance
/// checking (*PbmComplianceManager*), the storage provider
/// compares the requirements with the capabilities.
/// 
/// The *PbmProfileProfileManager* supports the following operations on
/// virtual machine storage profiles.
/// - Create, update, and delete storage profiles.
/// - Retrieve profile data based on specified criteria.
/// - Retrieve storage vendor data.
///   
/// The following figure shows the set of data objects that comprise
/// a storage profile specification (*PbmCapabilityProfileCreateSpec*).
/// You pass a storage profile specification to the Storage Policy Server
/// when you call the following methods:
/// - *PbmProfileProfileManager*.*PbmProfileProfileManager.PbmCreate*
/// - *PbmPlacementSolver*.*PbmPlacementSolver.PbmCheckCompatibilityWithSpec*
/// - *PbmPlacementSolver*.*PbmPlacementSolver.PbmQueryMatchingHubWithSpec*
/// <!-- -->
///      +---------------------------------+
///      |  PbmCapabilityProfileCreateSpec |
///      |                            name |     +-------------------------+
///      |                     description |     |  PbmProfileResourceType |
///      |                    resourceType ------|    resourceType=STORAGE |
///      |                     constraints ---   +-------------------------+
///      +---------------------------------+ |
///                                          |
///                                          |
///             +------------------------------------+
///             | PbmCapabilitySubProfileConstraints |
///             |                        subprofiles ---
///             +------------------------------------+ |
///                                                    | 1..n
///                                                    |
///                               +-------------------------+
///                               | PbmCapabilitySubProfile |
///                               |                    name |
///                               |          forceProvision |
///                               |              capability ---
///                               +-------------------------+ |
///                                                           | 1..n            +-------------------------------+
///                                                           |                 | PbmCapabilityMetadataUniqueId |
///                                         +-----------------------+           |                            id |
///                                         | PbmCapabilityInstance |           |                     namespace |
///                                         |                    id ------------+-------------------------------+
///                                         |            constraint ---
///                                         +-----------------------+ |
///                                                                   | 1..n
///                                                                   |                +-------------------------------+
///                                        +---------------------------------+         | PbmCapabilityPropertyInstance |
///                                        | PbmCapabilityConstraintInstance |  1..n   |                            id |
///                                        |                propertyInstance ----------|                         value |
///                                        +---------------------------------+         +-------------------------------+
#[derive(Clone)]
pub struct PbmProfileProfileManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl PbmProfileProfileManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Assign the given profile as the default profile for the given datastores.
    /// 
    /// This is an atomic operation. Either all the datastores will be assigned
    /// the default profile or none will be.
    /// In addition to StorageProfile.Update privilege, it requires
    /// Datastore.UpdateVirtualMachineFiles privilege on the given datastores to
    /// change the default profile for the datastores. Otherwise a NoPermission
    /// fault is thrown.
    /// 
    /// ***Required privileges:*** StorageProfile.Update
    ///
    /// ## Parameters:
    ///
    /// ### profile
    /// The profile that needs to be made default profile.
    ///
    /// ### datastores
    /// The datastores for which the profile needs to be made as default profile.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: If one of the hub is not a datastore or profile cannot be
    /// used as default requirement profile for any of the hub.
    /// 
    /// ***PbmLegacyHubsNotSupported***: If any of the hub in datastores argument is legacy (VMFS
    /// or NFS) datastores.
    /// 
    /// ***PbmNonExistentHubs***: If any of the hub in datastores argument is non existent.
    /// 
    /// ***PbmFault***: Internal service error
    /// 
    /// ***PbmFaultNoPermission***: If user does not have Datastore.UpdateVirtualMachineFiles
    /// privilege on the given datastores.
    #[inline]
    pub fn pbm_assign_default_requirement_profile(&self, profile: &crate::types::structs::PbmProfileId, datastores: &[crate::types::structs::PbmPlacementHub]) -> Result<()> {
        let input = crate::mo::pbm_profile_profile_manager::PbmAssignDefaultRequirementProfileRequestType {profile, datastores, };
        self.client.invoke_void("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmAssignDefaultRequirementProfile", Some(&input))
    }
    /// Creates a capability-based storage profile.
    /// 
    /// A capability-based profile
    /// contains requirements that are derived from tag-defined capabilities
    /// or from VMware VSAN capabilities.
    /// - Use the vSphere Web Client to define tags for capabilities.
    /// - VSAN storage capabilities are system-defined.
    ///   
    /// A profile is a collection of subprofiles
    /// (*PbmCapabilitySubProfile*).
    /// A subprofile references storage capabilities and defines requirements
    /// based on those capabilities.
    /// 
    /// To define a storage requirement, you specify constraint property instance values
    /// (*PbmCapabilityPropertyInstance*) that use Storage Policy API builtin
    /// types (*PbmBuiltinType_enum*) to create expressions
    /// for compliance checking.
    /// 
    /// The profile specification contains lists of constraint property instances
    /// (*PbmCapabilityProfileCreateSpec*.*PbmCapabilityProfileCreateSpec.constraints*.*PbmCapabilitySubProfileConstraints.subProfiles*\[\].*PbmCapabilitySubProfile.capability*\[\].*PbmCapabilityInstance.constraint*\[\].*PbmCapabilityConstraintInstance.propertyInstance*\[\]).
    /// The constraints are based on storage capabilities described in metadata
    /// (*PbmCapabilityPropertyMetadata*) and in the datastore profiles.
    /// 
    /// ***Required privileges:*** StorageProfile.Update
    ///
    /// ## Parameters:
    ///
    /// ### create_spec
    /// Capability-based profile specification.
    ///
    /// ## Returns:
    ///
    /// Identifier for the new profile.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if
    /// *PbmCapabilityProfileCreateSpec* is invalid.
    /// 
    /// ***PbmFaultProfileStorageFault***: if there is an error in persisting the profile.
    /// 
    /// ***PbmDuplicateName***: if a profile with the same name or K8s compliant name already exists.
    #[inline]
    pub fn pbm_create(&self, create_spec: &crate::types::structs::PbmCapabilityProfileCreateSpec) -> Result<crate::types::structs::PbmProfileId> {
        let input = crate::mo::pbm_profile_profile_manager::PbmCreateRequestType {create_spec, };
        let bytes = self.client.invoke("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmCreate", Some(&input))?;
        let result: crate::types::structs::PbmProfileId = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Deletes one or more profiles.
    /// 
    /// If the method successfully deletes a
    /// profile, its identifier is no longer valid.
    /// 
    /// ***Required privileges:*** StorageProfile.Update
    ///
    /// ## Parameters:
    ///
    /// ### profile_id
    /// Array of profile identifiers.
    ///
    /// ## Returns:
    ///
    /// Array of result objects, one for each profile specified in the
    /// call to the <code>PbmDelete</code> method.
    /// 
    /// The result object contains the profile ID and, if an error
    /// occurred, it also describes the fault. The method can return one
    /// of the following faults if the profile cannot be deleted:
    /// - *InvalidArgument* - Profile is not
    ///   recognized by the system.
    /// - *PbmFaultProfileStorageFault* - Internal service
    ///   error.
    /// - *PbmResourceInUse* - Profile is still associated
    ///   with an entity.
    #[inline]
    pub fn pbm_delete(&self, profile_id: &[crate::types::structs::PbmProfileId]) -> Result<Option<Vec<crate::types::structs::PbmProfileOperationOutcome>>> {
        let input = crate::mo::pbm_profile_profile_manager::PbmDeleteRequestType {profile_id, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmDelete", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Retrieves capability metadata.
    /// 
    /// Each capability metadata object has a unique identifier
    /// (*PbmCapabilityMetadata*.*PbmCapabilityMetadata.id*).
    /// The identifier object (*PbmCapabilityMetadataUniqueId*)
    /// contains the unique ID and it identifies the namespace to which
    /// the capability metadata object belongs.
    /// 
    /// Each registered namespace is required to be globally unique.
    /// You can associate a capability metadata object with a unique vendor and
    /// resource type by using the namespace and the
    /// *PbmCapabilityVendorResourceTypeInfo*
    /// data returned by the *PbmProfileProfileManager.PbmFetchVendorInfo* method.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### resource_type
    /// Type of profile resource. The Server supports the "STORAGE" resource
    /// type only. If not specified, this method will return capability metadata for the storage
    /// resources. Any other <code>resourceType</code> is considered invalid.
    ///
    /// ### vendor_uuid
    /// Unique identifier for the vendor/owner of capability
    /// metadata. The specified vendor ID must match
    /// *PbmCapabilitySchemaVendorInfo*.*PbmCapabilitySchemaVendorInfo.vendorUuid*.
    /// If omitted, the Server searches all capability metadata registered with the system. If a
    /// <code>vendorUuid</code> unknown to the Server is specified, empty results will be returned.
    ///
    /// ## Returns:
    ///
    /// Array of capability metadata objects, classified by category
    /// (*PbmCapabilityMetadataPerCategory*.*PbmCapabilityMetadataPerCategory.subCategory*).
    #[inline]
    pub fn pbm_fetch_capability_metadata(&self, resource_type: Option<&crate::types::structs::PbmProfileResourceType>, vendor_uuid: Option<&str>) -> Result<Option<Vec<crate::types::structs::PbmCapabilityMetadataPerCategory>>> {
        let input = crate::mo::pbm_profile_profile_manager::PbmFetchCapabilityMetadataRequestType {resource_type, vendor_uuid, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmFetchCapabilityMetadata", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Returns the capability schema objects registered in the system.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### vendor_uuid
    /// Unique identifier for the vendor/owner of capability metadata.
    /// If omitted, the server searches all capability metadata registered
    /// with the system. The specified vendor ID must match
    /// *PbmCapabilitySchemaVendorInfo*.*PbmCapabilitySchemaVendorInfo.vendorUuid*.
    ///
    /// ### line_of_service
    /// Optional line of service that must match *PbmLineOfServiceInfoLineOfServiceEnum_enum*.
    /// If specified, the capability schema objects
    /// are returned for the given lineOfServices. If null, then all
    /// capability schema objects that may or may not have data service capabilities
    /// are returned.
    ///
    /// ## Returns:
    ///
    /// Array of *PbmCapabilitySchema*
    ///
    /// ## Errors:
    ///
    /// ***PbmFault***: If there is an internal server error.
    /// 
    /// ***InvalidArgument***: If input lineOfServices has unknown/invalid line of service.
    #[inline]
    pub fn pbm_fetch_capability_schema(&self, vendor_uuid: Option<&str>, line_of_service: Option<&[String]>) -> Result<Option<Vec<crate::types::structs::PbmCapabilitySchema>>> {
        let input = crate::mo::pbm_profile_profile_manager::PbmFetchCapabilitySchemaRequestType {vendor_uuid, line_of_service, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmFetchCapabilitySchema", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Retrieves information about various resource types registered with the system.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Returns:
    ///
    /// Array of resource types.
    #[inline]
    pub fn pbm_fetch_resource_type(&self) -> Result<Option<Vec<crate::types::structs::PbmProfileResourceType>>> {
        let bytes_opt = self.client.invoke_optional("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmFetchResourceType", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Retrieve information about various capability metadata owners/vendors
    /// registered with the system, the resource type for which they are registered,
    /// and schema namespaces to which they belong.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### resource_type
    /// Specifies the resource type. The Server supports the STORAGE resource
    /// type only. If not specified, server defaults to STORAGE resource type. Any other
    /// <code>resourceType</code> is considered invalid.
    ///
    /// ## Returns:
    ///
    /// Vendor and namespace information.
    #[inline]
    pub fn pbm_fetch_vendor_info(&self, resource_type: Option<&crate::types::structs::PbmProfileResourceType>) -> Result<Option<Vec<crate::types::structs::PbmCapabilityVendorResourceTypeInfo>>> {
        let input = crate::mo::pbm_profile_profile_manager::PbmFetchVendorInfoRequestType {resource_type, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmFetchVendorInfo", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Returns the profiles that can be made as default profile for all the given datastores.
    /// 
    /// A profile can be made as a default profile for a datastore only if it contains a ruleset
    /// from the namespace the datastore belongs to.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### datastores
    /// Datastores for which the default profile is found out. Note that
    /// the datastore pods/clusters are not supported.
    ///
    /// ## Returns:
    ///
    /// Profile\[\]
    /// Returns all the requirements profiles that can be made as default profile for the given datastores.
    /// If no profile can be made as default for all datastores, then an empty array is returned.
    /// Note that the profiles returned may or may not be compatible with the datastores.
    ///
    /// ## Errors:
    ///
    /// ***PbmLegacyHubsNotSupported***: If any of the hubs in datastores argument are legacy (VMFS or NFS) datastores.
    /// 
    /// ***PbmNonExistentHubs***: If any of the hubs in datastores argument are non existent.
    /// 
    /// ***PbmFault***: Internal service error.
    /// 
    /// ***InvalidArgument***: If the datastores argument contains a non-datastore, example storage pod.
    #[inline]
    pub fn pbm_find_applicable_default_profile(&self, datastores: &[crate::types::structs::PbmPlacementHub]) -> Result<Option<Vec<Box<dyn crate::types::traits::PbmProfileTrait>>>> {
        let input = crate::mo::pbm_profile_profile_manager::PbmFindApplicableDefaultProfileRequestType {datastores, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmFindApplicableDefaultProfile", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Returns the virtual machine and disks that are associated with the given
    /// storage policies.
    /// 
    /// If the profiles parameter is empty, then this API returns
    /// all the virtual machine and disks that are associated with some storage
    /// policy.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### profiles
    /// Storage policy array.
    ///
    /// ## Returns:
    ///
    /// Array of QueryProfileResult
    ///
    /// ## Errors:
    ///
    /// ***PbmFault***: If there is an internal service error.
    #[inline]
    pub fn pbm_query_associated_entities(&self, profiles: Option<&[crate::types::structs::PbmProfileId]>) -> Result<Option<Vec<crate::types::structs::PbmQueryProfileResult>>> {
        let input = crate::mo::pbm_profile_profile_manager::PbmQueryAssociatedEntitiesRequestType {profiles, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmQueryAssociatedEntities", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Retrieves entities associated with the specified profile.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### profile
    /// Profile identifier.
    ///
    /// ### entity_type
    /// If specified, the method returns only those entities
    /// which match the type. The <code>entityType</code> string value must match
    /// one of the *PbmObjectType_enum* values.
    /// If not specified, the method returns all entities associated with the profile.
    ///
    /// ## Returns:
    ///
    /// Array of entities associated with the profile.
    ///
    /// ## Errors:
    ///
    /// ***PbmFault***: If there is an internal server error.
    #[inline]
    pub fn pbm_query_associated_entity(&self, profile: &crate::types::structs::PbmProfileId, entity_type: Option<&str>) -> Result<Option<Vec<crate::types::structs::PbmServerObjectRef>>> {
        let input = crate::mo::pbm_profile_profile_manager::PbmQueryAssociatedEntityRequestType {profile, entity_type, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmQueryAssociatedEntity", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Returns identifiers for profiles associated with a virtual machine,
    /// virtual disk, or datastore.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### entity
    /// Reference to a virtual machine, virtual disk, or datastore.
    ///
    /// ## Returns:
    ///
    /// Array of profiles associated with the entity.
    ///
    /// ## Errors:
    ///
    /// ***PbmFault***: If there is an internal server error.
    #[inline]
    pub fn pbm_query_associated_profile(&self, entity: &crate::types::structs::PbmServerObjectRef) -> Result<Option<Vec<crate::types::structs::PbmProfileId>>> {
        let input = crate::mo::pbm_profile_profile_manager::PbmQueryAssociatedProfileRequestType {entity, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmQueryAssociatedProfile", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Returns profiles associated with the specified entities.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### entities
    /// Array of server object references.
    ///
    /// ## Returns:
    ///
    /// Array of query result objects. Each *PbmQueryProfileResult*
    /// object identifies a virtual machine, virtual disk, or datastore
    /// and it contains a list of the profiles associated with that entity.
    /// It also describes the fault, if there is an error associated
    /// with one of the profiles.
    ///
    /// ## Errors:
    ///
    /// ***PbmFault***: If there is an internal server error.
    #[inline]
    pub fn pbm_query_associated_profiles(&self, entities: &[crate::types::structs::PbmServerObjectRef]) -> Result<Option<Vec<crate::types::structs::PbmQueryProfileResult>>> {
        let input = crate::mo::pbm_profile_profile_manager::PbmQueryAssociatedProfilesRequestType {entities, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmQueryAssociatedProfiles", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Returns the default requirement profile ID for the given datastore.
    /// 
    /// For
    /// legacy hub the API returns `null`.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### hub
    /// Placement hub (i.e. datastore).
    ///
    /// ## Returns:
    ///
    /// Profile Id of the Default Requirement Profile. For legacy hub the
    /// API returns `null`.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: If hub is invalid (does not denote a datastore).
    /// 
    /// ***PbmNonExistentHubs***: If hub is non existent.
    /// 
    /// ***PbmFault***: Internal service error.
    #[inline]
    pub fn pbm_query_default_requirement_profile(&self, hub: &crate::types::structs::PbmPlacementHub) -> Result<Option<crate::types::structs::PbmProfileId>> {
        let input = crate::mo::pbm_profile_profile_manager::PbmQueryDefaultRequirementProfileRequestType {hub, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmQueryDefaultRequirementProfile", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Returns the default profiles for the given datastores.
    /// 
    /// For legacy
    /// datastores we set `DefaultProfileInfo.defaultProfile` to
    /// `null`.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### datastores
    /// The datastores for which the default profiles are requested. For
    /// legacy datastores we set
    /// `DefaultProfileInfo.defaultProfile` to `null`.
    ///
    /// ## Returns:
    ///
    /// DefaultProfileInfo Default profile information.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: If one of the datastore is invalid (does not denote a
    /// datastore).
    /// 
    /// ***PbmNonExistentHubs***: If any of the datastore in datastores argument are non
    /// existent.
    /// 
    /// ***PbmFault***: Internal service error.
    #[inline]
    pub fn pbm_query_default_requirement_profiles(&self, datastores: &[crate::types::structs::PbmPlacementHub]) -> Result<Vec<crate::types::structs::PbmDefaultProfileInfo>> {
        let input = crate::mo::pbm_profile_profile_manager::PbmQueryDefaultRequirementProfilesRequestType {datastores, };
        let bytes = self.client.invoke("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmQueryDefaultRequirementProfiles", Some(&input))?;
        let result: Vec<crate::types::structs::PbmDefaultProfileInfo> = crate::core::client::unmarshal_array(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Returns requirement profile ids or resource profile ids, or both.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### resource_type
    /// Type of resource. You can specify only STORAGE.
    ///
    /// ### profile_category
    /// Profile category. The string value must correspond
    /// to one of the *PbmProfileCategoryEnum_enum* values.
    /// If you do not specify a profile category, the method returns profiles in all
    /// categories.
    ///
    /// ## Returns:
    ///
    /// Array of storage profile identifiers.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if the Server does not recognize the specified
    /// resourceType or profileCategory.
    #[inline]
    pub fn pbm_query_profile(&self, resource_type: &crate::types::structs::PbmProfileResourceType, profile_category: Option<&str>) -> Result<Option<Vec<crate::types::structs::PbmProfileId>>> {
        let input = crate::mo::pbm_profile_profile_manager::PbmQueryProfileRequestType {resource_type, profile_category, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmQueryProfile", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Retrieves space statistics of a datastore.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### datastore
    /// Entity for which space statistics are being requested i.e datastore.
    ///
    /// ### capability_profile_id
    /// \- capability profile Ids.
    /// If omitted, the statistics for the container
    /// as a whole would be returned.
    ///
    /// ## Returns:
    ///
    /// Array of Space stats of datastore for each capabilityProfileId.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: - Thrown if the input datastore parameter is null
    /// or its type is not datastore or its key is empty.
    /// 
    /// ***PbmFault***: - Thrown if server internal error occurred or
    /// if storage container does not support the profile.
    #[inline]
    pub fn pbm_query_space_stats_for_storage_container(&self, datastore: &crate::types::structs::PbmServerObjectRef, capability_profile_id: Option<&[crate::types::structs::PbmProfileId]>) -> Result<Option<Vec<crate::types::structs::PbmDatastoreSpaceStatistics>>> {
        let input = crate::mo::pbm_profile_profile_manager::PbmQuerySpaceStatsForStorageContainerRequestType {datastore, capability_profile_id, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmQuerySpaceStatsForStorageContainer", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Deprecated since it is not supported.
    /// 
    /// Not supported in this release.
    /// 
    /// ***Required privileges:*** StorageProfile.Update
    ///
    /// ## Parameters:
    ///
    /// ### profile
    /// Profile to reset.
    #[inline]
    pub fn pbm_reset_default_requirement_profile(&self, profile: Option<&crate::types::structs::PbmProfileId>) -> Result<()> {
        let input = crate::mo::pbm_profile_profile_manager::PbmResetDefaultRequirementProfileRequestType {profile, };
        self.client.invoke_void("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmResetDefaultRequirementProfile", Some(&input))
    }
    /// Resets the system pre-created VSAN default profile to factory defaults.
    /// 
    /// ***Required privileges:*** StorageProfile.Update
    #[inline]
    pub fn pbm_reset_v_san_default_profile(&self) -> Result<()> {
        self.client.invoke_void("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmResetVSanDefaultProfile", None)
    }
    /// Returns one or more storage profiles.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### profile_ids
    /// Array of storage profile identifiers.
    ///
    /// ## Returns:
    ///
    /// Array of storage profiles.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if the Server does not recognize any of the profileIds.
    #[inline]
    pub fn pbm_retrieve_content(&self, profile_ids: &[crate::types::structs::PbmProfileId]) -> Result<Vec<Box<dyn crate::types::traits::PbmProfileTrait>>> {
        let input = crate::mo::pbm_profile_profile_manager::PbmRetrieveContentRequestType {profile_ids, };
        let bytes = self.client.invoke("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmRetrieveContent", Some(&input))?;
        let result: Vec<Box<dyn crate::types::traits::PbmProfileTrait>> = crate::core::client::unmarshal_array(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Updates a storage profile.
    /// 
    /// ***Required privileges:*** StorageProfile.Update
    ///
    /// ## Parameters:
    ///
    /// ### profile_id
    /// Profile identifier.
    ///
    /// ### update_spec
    /// Capability-based update specification.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if the Server does not recognize *PbmProfileId*.
    /// 
    /// ***PbmFaultProfileStorageFault***: in case of internal service error.
    #[inline]
    pub fn pbm_update(&self, profile_id: &crate::types::structs::PbmProfileId, update_spec: &crate::types::structs::PbmCapabilityProfileUpdateSpec) -> Result<()> {
        let input = crate::mo::pbm_profile_profile_manager::PbmUpdateRequestType {profile_id, update_spec, };
        self.client.invoke_void("pbm", "PbmProfileProfileManager", &self.mo_id, "PbmUpdate", Some(&input))
    }
}
