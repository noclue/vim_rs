use crate::blocking::Client;
use crate::core::client::Result;
/// The *PbmPlacementSolver* data object provides methods to identify
/// placement hubs that support the capabilities to store virtual
/// machine files.
/// 
/// A placement hub is a datastore or a storage pod.
/// A vSphere API <code>StoragePod</code> corresponds to Storage DRS in the vSphere Web Client.
#[derive(Clone)]
pub struct PbmPlacementSolver {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl PbmPlacementSolver {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Deprecated as of vSphere 2016, use *PbmPlacementSolver.PbmCheckRequirements* instead in order to retrieve compatibility status on both compute and storage
    /// location.
    /// 
    /// Performs placement compatibility checking based on a storage requirement
    /// profile.
    /// 
    /// If compatibility checking for a hub does not produce any errors,
    /// the hub is considered a viable candidate for virtual machine file storage.
    /// If this method is invoked for
    /// *VVolDefaultProfile*
    /// profile, then all the VVOL containers are returned as matching.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### hubs_to_search
    /// Candidate list of hubs, either datastores or storage pods or a
    /// mix. If this parameter is not specified, the Server uses all
    /// of the datastores and storage pods for placement compatibility
    /// checking.
    ///
    /// ### profile
    /// Storage requirement profile.
    ///
    /// ## Returns:
    ///
    /// Array of compatibility result objects. The results array contains
    /// one entry for each entry in the <code>hubsToSearch</code> list. If
    /// a hubs list is not specified, the results array contains one
    /// entry for each datastore and storage pod in your vSphere
    /// environment. Any errors are described in the results array.
    /// - If there is an invalid argument error, the compatibility
    ///   results will contain <code>InvalidArgument</code> faults
    ///   indicating that the profile does not exist or that it does not
    ///   match the requirement type.
    /// - If there are errors or warnings during compatibility checking,
    ///   the compatibility results will contain faults derived from
    ///   *PbmCompatibilityCheckFault*.
    /// - If this method is invoked for
    ///   *VVolDefaultProfile*
    ///   then the compatibility results will contain faults derived from
    ///   *PbmCompatibilityCheckFault* for non-vvol datastores.
    #[inline]
    pub fn pbm_check_compatibility(&self, hubs_to_search: Option<&[crate::types::structs::PbmPlacementHub]>, profile: &crate::types::structs::PbmProfileId) -> Result<Option<Vec<crate::types::structs::PbmPlacementCompatibilityResult>>> {
        let input = crate::mo::pbm_placement_solver::PbmCheckCompatibilityRequestType {hubs_to_search, profile, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmPlacementSolver", &self.mo_id, "PbmCheckCompatibility", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Deprecated as of vSphere 2016, use *PbmPlacementSolver.PbmCheckRequirements* instead in order to retrieve compatibility status for both
    /// compute and storage location.
    /// 
    /// Performs placement compatibility checking based on a storage profile
    /// specification.
    /// 
    /// If compatibility checking for a hub does not produce
    /// any errors, the hub is considered a viable candidate for virtual
    /// machine file storage.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### hubs_to_search
    /// Candidate list of hubs, either datastores or storage pods
    /// or a mix. If this parameter is not specified, the Server uses all of the
    /// datastores and storage pods for placement compatibility checking.
    ///
    /// ### profile_spec
    /// Specification for a capability based profile.
    ///
    /// ## Returns:
    ///
    /// Array of compatibility result objects. The results array contains
    /// one entry for each entry in the <code>hubsToSearch</code> list.
    /// If a hubs list is not specified, the results array contains one entry
    /// for each datastore and storage pod in your vSphere environment.
    /// Any errors are described in the results array.
    /// - If there is an invalid argument error, the compatibility results
    ///   will contain <code>InvalidArgument</code> faults indicating that the
    ///   profile does not exist or that it does not match the requirement type.
    /// - If there are errors or warnings during compatibility checking,
    ///   the compatibility results will contain faults derived from
    ///   *PbmCompatibilityCheckFault*.
    #[inline]
    pub fn pbm_check_compatibility_with_spec(&self, hubs_to_search: Option<&[crate::types::structs::PbmPlacementHub]>, profile_spec: &crate::types::structs::PbmCapabilityProfileCreateSpec) -> Result<Option<Vec<crate::types::structs::PbmPlacementCompatibilityResult>>> {
        let input = crate::mo::pbm_placement_solver::PbmCheckCompatibilityWithSpecRequestType {hubs_to_search, profile_spec, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmPlacementSolver", &self.mo_id, "PbmCheckCompatibilityWithSpec", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Performs placement compatibility checking for the specified object to be placed based on its
    /// specified set of requirements.
    /// 
    /// If compatibility checking for a hub does not produce any
    /// errors, the hub is considered a viable candidate for virtual machine storage.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### hubs_to_search
    /// Candidate list of hubs, either datastores or storage pods
    /// or a mix. If this parameter is not specified, the Server uses all of the
    /// datastores and storage pods for placement compatibility checking.
    ///
    /// ### placement_subject_ref
    /// reference to the object being placed. Should be null when a new
    /// object is being provisioned. Should be specified when placement compatibility is being checked
    /// for an existing object. Supported objects are
    /// *virtualMachine*,
    /// *virtualMachineAndDisks*,
    /// *virtualDiskId*,
    /// *virtualDiskUUID*
    ///
    /// ### placement_subject_requirement
    /// Requirements including the policy requirements, compute
    /// requirements and capacity requirements. It is invalid to specify no requirements. It is also
    /// invalid to specify duplicate requirements or multiple conflicting requirements such as
    /// specifying both *PbmPlacementCapabilityConstraintsRequirement* and
    /// *PbmPlacementCapabilityProfileRequirement*.
    ///
    /// ## Returns:
    ///
    /// Array of compatibility result objects. The results array contains
    /// one entry for each entry in the <code>hubsToSearch</code> list.
    /// If hubs list is not specified, the results array contains one entry
    /// for each datastore and storage pod in your vSphere environment.
    /// Any errors are returned in the results array.
    /// - If there is an invalid argument error, the compatibility results
    ///   will contain <code>InvalidArgument</code> faults indicating that the
    ///   profile does not exist or that it does not match the requirement type.
    /// - If there are errors or warnings during compatibility checking,
    ///   the compatibility results will contain faults derived from
    ///   *PbmCompatibilityCheckFault*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if <code>placementSubjectRequirement</code> is null or empty or if
    /// there are duplicate or multiple conflicting requirements such as
    /// *PbmPlacementCapabilityConstraintsRequirement* and *PbmPlacementCapabilityProfileRequirement* both being
    /// specified.
    /// 
    /// ***PbmFault***: If there is an internal server error.
    #[inline]
    pub fn pbm_check_requirements(&self, hubs_to_search: Option<&[crate::types::structs::PbmPlacementHub]>, placement_subject_ref: Option<&crate::types::structs::PbmServerObjectRef>, placement_subject_requirement: Option<&[Box<dyn crate::types::traits::PbmPlacementRequirementTrait>]>) -> Result<Option<Vec<crate::types::structs::PbmPlacementCompatibilityResult>>> {
        let input = crate::mo::pbm_placement_solver::PbmCheckRequirementsRequestType {hubs_to_search, placement_subject_ref, placement_subject_requirement, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmPlacementSolver", &self.mo_id, "PbmCheckRequirements", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Deprecated as of vSphere 2016, use *PbmPlacementSolver.PbmCheckRequirements*
    /// instead in order to retrieve both compatible compute and storage location.
    /// 
    /// Finds matching placement hubs for the specified requirements profile.
    /// 
    /// This
    /// method returns only those hubs that match the profile. If this method is
    /// invoked for
    /// *VVolDefaultProfile*
    /// profile, then all the VVOL containers are returned as matching.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### hubs_to_search
    /// Candidate list of hubs, either datastores or storage pods or a
    /// mix. If this parameter is not specified, the Server uses all
    /// of the datastores and storage pods.
    ///
    /// ### profile
    /// Storage requirement profile.
    ///
    /// ## Returns:
    ///
    /// Subset of the <code>hubsToSearch</code> list that satisfies the
    /// profile requirements. A storage pod is returned if and only if all
    /// its member datastores satisfy the profile requirements, whether
    /// the hubs list contains any of the member datastores or not. If a
    /// datastore and its storage pod are in the hubs list, and both
    /// satisfy the requirements, both are returned.
    ///
    /// ## Errors:
    ///
    /// ***PbmFault***: If there is an internal server error.
    #[inline]
    pub fn pbm_query_matching_hub(&self, hubs_to_search: Option<&[crate::types::structs::PbmPlacementHub]>, profile: &crate::types::structs::PbmProfileId) -> Result<Option<Vec<crate::types::structs::PbmPlacementHub>>> {
        let input = crate::mo::pbm_placement_solver::PbmQueryMatchingHubRequestType {hubs_to_search, profile, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmPlacementSolver", &self.mo_id, "PbmQueryMatchingHub", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Deprecated as of vSphere 2016, use *PbmPlacementSolver.PbmCheckRequirements* instead in order to retrieve both compatible compute and storage location.
    /// 
    /// Finds matching placement hubs based on a profile creation specification.
    /// 
    /// This method returns only those hubs that match the specification.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### hubs_to_search
    /// Candidate list of hubs, either datastores or storage
    /// pods or a mix. If this parameter is not specified, the Server uses
    /// all of the datastores and storage pods for placement compatibility checking.
    ///
    /// ### create_spec
    /// Storage profile creation specification.
    ///
    /// ## Returns:
    ///
    /// Subset of the <code>hubsToSearch</code> list that satisfies the profile
    /// requirements. A storage pod is returned if and only if all its member datastores
    /// satisfy the profile requirements, whether the hubs list contains
    /// any of the member datastores or not. If a datastore and its storage pod
    /// are in the hubs list, and both satisfy the requirements, both are returned.
    ///
    /// ## Errors:
    ///
    /// ***PbmFault***: If there is an internal server error.
    #[inline]
    pub fn pbm_query_matching_hub_with_spec(&self, hubs_to_search: Option<&[crate::types::structs::PbmPlacementHub]>, create_spec: &crate::types::structs::PbmCapabilityProfileCreateSpec) -> Result<Option<Vec<crate::types::structs::PbmPlacementHub>>> {
        let input = crate::mo::pbm_placement_solver::PbmQueryMatchingHubWithSpecRequestType {hubs_to_search, create_spec, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmPlacementSolver", &self.mo_id, "PbmQueryMatchingHubWithSpec", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
}
