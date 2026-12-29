use crate::blocking::Client;
use crate::core::client::Result;
/// The *HostProfileManager* provides access to a list of
/// *HostProfile*s and it defines methods to manipulate
/// profiles and *AnswerFile*s.
#[derive(Clone)]
pub struct HostProfileManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostProfileManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// The task for applying host configuration on a list of hosts.
    /// 
    /// This is the
    /// batch version of <code>applyHostConfiguration</code>. The implementation
    /// of this method will:
    /// When a host is in a DRS cluster but doesn't satisfy the state requirement
    /// such as that the host is not in the required maintenance mode, this
    /// method uses DRS feature to put the host into maintenance mode.
    /// This method will apply a host profile to a stateful host or stateless
    /// host; or apply a host profile to a stateless host by reboot.
    /// After a host is reboot, a check compliance is done to update the latest
    /// compliance status.
    ///
    /// ## Parameters:
    ///
    /// ### apply_config_specs
    /// An array of
    /// *ApplyHostProfileConfigurationSpec*
    /// objects. Each applyConfigSpecs object contains the data objects
    /// required to remediate a host. The API caller should expand
    /// a cluster to all its hosts for the purpose of providing the
    /// required data object for configuration apply of each host.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor
    /// the operation. If the task is successful, the
    /// *Task*.*Task.info*.*TaskInfo.result*
    /// property is an array of
    /// *ApplyHostProfileConfigurationResult*
    /// objects. Each
    /// *ApplyHostProfileConfigurationResult*
    /// is for each host in the provided host list.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn apply_entities_config_task(&self, apply_config_specs: Option<&[crate::types::structs::ApplyHostProfileConfigurationSpec]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_profile_manager::ApplyEntitiesConfigRequestType {apply_config_specs, };
        let bytes = self.client.invoke("", "HostProfileManager", &self.mo_id, "ApplyEntitiesConfig_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Apply the configuration to the host.
    /// 
    /// If you specify any user input,
    /// the configuration will be saved in the *AnswerFile*
    /// associated with the host. If there is no answer file, the Profile Engine
    /// will create one.
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Host to be updated. User must have sufficient credentials and privileges
    /// to satisfy the contents of the <code>configSpec</code>.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ### config_spec
    /// Set of configuration changes to be applied to the host.
    /// The changes are returned by the
    /// *HostProfile*.*HostProfile.ExecuteHostProfile*
    /// method in the
    /// *ProfileExecuteResult*.*ProfileExecuteResult.configSpec*
    /// property.
    ///
    /// ### user_input
    /// Additional host-specific data to be applied to the host.
    /// This data is the complete list of deferred parameters verified by the
    /// *HostProfile*.*HostProfile.ExecuteHostProfile*
    /// method, contained in the *ProfileExecuteResult* object
    /// returned by the method.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor
    /// the operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: if the host is not in maintenance mode and the
    /// configuration specification requires it.
    /// 
    /// ***HostConfigFailed***: if the ESX Server cannot apply the configuration changes.
    #[inline]
    pub fn apply_host_config_task(&self, host: &crate::types::structs::ManagedObjectReference, config_spec: &crate::types::structs::HostConfigSpec, user_input: Option<&[crate::types::structs::ProfileDeferredPolicyOptionParameter]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_profile_manager::ApplyHostConfigRequestType {host, config_spec, user_input, };
        let bytes = self.client.invoke("", "HostProfileManager", &self.mo_id, "ApplyHostConfig_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Check the validity of the answer files for the specified hosts.
    /// 
    /// The Profile Engine uses the profile associated with a host to check
    /// the answer file.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Set of hosts for which the answer file status will be checked.
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor
    /// the operation. If the task is successful, the
    /// *Task*.*Task.info*.*TaskInfo.result*
    /// property contains a list of *AnswerFileStatusResult* objects.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn check_answer_file_status_task(&self, host: &[crate::types::structs::ManagedObjectReference]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_profile_manager::CheckAnswerFileStatusRequestType {host, };
        let bytes = self.client.invoke("", "HostProfileManager", &self.mo_id, "CheckAnswerFileStatus_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Composes (merge, replace, delete, disable)
    /// the selected configurations into the target host profiles.
    /// 
    /// ***Required privileges:*** Profile.Edit
    ///
    /// ## Parameters:
    ///
    /// ### source
    /// Refers instance of *Profile*.
    ///
    /// ### targets
    /// Refers instances of *Profile*.
    ///
    /// ### to_be_merged
    /// -
    ///
    /// ### to_be_replaced_with
    /// -
    ///
    /// ### to_be_deleted
    /// -
    ///
    /// ### enable_status_to_be_copied
    /// -
    ///
    /// ## Returns:
    ///
    /// This method will returns a *Task* object with which to
    /// monitor the operation. The
    /// *Task*.*Task.info*.*TaskInfo.result*
    /// will contain a
    /// *HostProfileManagerCompositionResult*
    /// object containing the status of the operation, and details about
    /// any composition errors.
    /// The definitions of all the parameters are same as those in
    /// *HostProfileManager.ValidateHostProfileComposition_Task*.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn composite_host_profile_task(&self, source: &crate::types::structs::ManagedObjectReference, targets: Option<&[crate::types::structs::ManagedObjectReference]>, to_be_merged: Option<&crate::types::structs::HostApplyProfile>, to_be_replaced_with: Option<&crate::types::structs::HostApplyProfile>, to_be_deleted: Option<&crate::types::structs::HostApplyProfile>, enable_status_to_be_copied: Option<&crate::types::structs::HostApplyProfile>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_profile_manager::CompositeHostProfileRequestType {source, targets, to_be_merged, to_be_replaced_with, to_be_deleted, enable_status_to_be_copied, };
        let bytes = self.client.invoke("", "HostProfileManager", &self.mo_id, "CompositeHostProfile_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Create a default subprofile of a given type (for example, a
    /// *VirtualSwitchProfile*).
    /// 
    /// After you create
    /// the subprofile, you can add it to a configuration specification
    /// and update the host profile:
    /// - Call the <code>CreateDefaultProfile</code> method.
    /// - Create a *HostProfileCompleteConfigSpec* object.
    /// - Copy the existing profile from the host configuration information
    ///   (*HostProfile*.*Profile.config*.*HostProfileConfigInfo.applyProfile*) to the configuration specification.
    /// - Add the new subprofile to the configuration specification. For example,
    ///   if you create a <code>VirtualSwitchProfile</code>, you would add it to the list
    ///   of virtual switches in the network profile for the configuration specification
    ///   (*NetworkProfile*.*NetworkProfile.vswitch*\[\]).
    /// - Call *HostProfile*.*HostProfile.UpdateHostProfile*
    ///   to save the new subprofile.  
    ///   
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### profile_type
    /// Type of profile to create. The profile types
    /// are system-defined
    /// (*ApplyProfile*.*ApplyProfile.profileTypeName*).
    ///
    /// ### profile_type_name
    /// If specified, the method returns a profile object
    /// containing data for the named profile. The type name does not have
    /// to be system-defined. A user-defined profile can include various
    /// dynamically-defined profiles.
    ///
    /// ### profile
    /// Base profile used during the operation.
    /// 
    /// Refers instance of *Profile*.
    ///
    /// ## Returns:
    ///
    /// Derived subprofile of type <code>profileType</code>.
    #[inline]
    pub fn create_default_profile(&self, profile_type: &str, profile_type_name: Option<&str>, profile: Option<&crate::types::structs::ManagedObjectReference>) -> Result<Box<dyn crate::types::traits::ApplyProfileTrait>> {
        let input = crate::mo::host_profile_manager::CreateDefaultProfileRequestType {profile_type, profile_type_name, profile, };
        let bytes = self.client.invoke("", "HostProfileManager", &self.mo_id, "CreateDefaultProfile", Some(&input))?;
        let result: Box<dyn crate::types::traits::ApplyProfileTrait> = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Create a profile from the specified CreateSpec.
    /// 
    /// ***Required privileges:*** Profile.Create
    ///
    /// ## Parameters:
    ///
    /// ### create_spec
    /// Specification for the profile being created.
    /// Usually a derived class CreateSpec can be used to create the Profile.
    ///
    /// ## Returns:
    ///
    /// Profile created from the specified createSpec.
    /// 
    /// Refers instance of *Profile*.
    ///
    /// ## Errors:
    ///
    /// ***DuplicateName***: If a profile with the specified name already
    /// exists.
    /// 
    /// ***InvalidProfileReferenceHost***: if the specified reference host is
    /// incompatible or no reference host has been specified.
    #[inline]
    pub fn create_profile(&self, create_spec: &dyn crate::types::traits::ProfileCreateSpecTrait) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_profile_manager::CreateProfileRequestType {create_spec, };
        let bytes = self.client.invoke("", "HostProfileManager", &self.mo_id, "CreateProfile", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Export a host's answer file into a serialized form.
    /// 
    /// The method returns a string
    /// that contains only the list of user input options.
    /// See *AnswerFile*.*AnswerFile.userInput*.
    /// 
    /// ***Required privileges:*** Profile.Export
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Host with which the answer file is associated.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor
    /// the operation. If the task is successful, the
    /// *Task*.*Task.info*.*TaskInfo.result*
    /// property is a string that contains a serialized form of the answer file.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn export_answer_file_task(&self, host: &crate::types::structs::ManagedObjectReference) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_profile_manager::ExportAnswerFileRequestType {host, };
        let bytes = self.client.invoke("", "HostProfileManager", &self.mo_id, "ExportAnswerFile_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Get the profile(s) to which this entity is associated.
    /// 
    /// The list of profiles will only include profiles known to this
    /// profileManager.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### entity
    /// Entity for which profile is being looked up.
    /// 
    /// Refers instance of *ManagedEntity*.
    ///
    /// ## Returns:
    ///
    /// Refers instances of *Profile*.
    #[inline]
    pub fn find_associated_profile(&self, entity: &crate::types::structs::ManagedObjectReference) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let input = crate::mo::host_profile_manager::FindAssociatedProfileRequestType {entity, };
        let bytes_opt = self.client.invoke_optional("", "HostProfileManager", &self.mo_id, "FindAssociatedProfile", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Deprecated as of vSphere API 6.0 use
    /// *HostProfileManager.GenerateHostProfileTaskList_Task*.
    /// 
    /// Generate a list of configuration tasks that will be performed on the
    /// host during HostProfile application.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### config_spec
    /// ConfigSpec which was proposed by
    /// *HostProfile.ExecuteHostProfile* method.
    ///
    /// ### host
    /// Host on which the HostProfile application needs to be
    /// carried out.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// List of Configuration tasks.
    #[inline]
    pub fn generate_config_task_list(&self, config_spec: &crate::types::structs::HostConfigSpec, host: &crate::types::structs::ManagedObjectReference) -> Result<crate::types::structs::HostProfileManagerConfigTaskList> {
        let input = crate::mo::host_profile_manager::GenerateConfigTaskListRequestType {config_spec, host, };
        let bytes = self.client.invoke("", "HostProfileManager", &self.mo_id, "GenerateConfigTaskList", Some(&input))?;
        let result: crate::types::structs::HostProfileManagerConfigTaskList = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// This method generates *ApplyHostProfileConfigurationSpec* data object
    /// for each host which can be passed as input to
    /// *HostProfileManager.ApplyEntitiesConfig_Task*
    /// to configure that host.
    /// 
    /// For each host, this method goes through two stages,
    /// *HostProfile.ExecuteHostProfile* stage
    /// *HostProfileManager.GenerateHostProfileTaskList_Task* stage. If the
    /// *HostProfile.ExecuteHostProfile* stage completes
    /// successfully then the method invokes the
    /// *HostProfileManager.GenerateHostProfileTaskList_Task*
    /// stage to generate the list of configuration tasks that are needed
    /// to configure the host.
    /// This method will return a task to monitor the progress of the operation.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### hosts_info
    /// List of host data for which configuration task list
    /// needs to be generated. The
    /// *StructuredCustomizations.customizations* value should be
    /// provided only if the host customization data for that host is
    /// invalid. If this property is not provided, the API will use the
    /// host customization data stored in VC and generate task list.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor
    /// the operation. If the task is successful, the
    /// *Task*.*Task.info*.*TaskInfo.result*
    /// property is a
    /// *ApplyHostProfileConfigurationSpec* object.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn generate_host_config_task_spec_task(&self, hosts_info: Option<&[crate::types::structs::StructuredCustomizations]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_profile_manager::GenerateHostConfigTaskSpecRequestType {hosts_info, };
        let bytes = self.client.invoke("", "HostProfileManager", &self.mo_id, "GenerateHostConfigTaskSpec_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Generate a list of configuration tasks that will be performed on the
    /// host during HostProfile application.
    /// 
    /// This differs from the
    /// *HostProfileManager.GenerateConfigTaskList* method in
    /// that it returns a task to monitor the progress of the operation.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### config_spec
    /// ConfigSpec which was proposed by
    /// *HostProfile.ExecuteHostProfile* method.
    ///
    /// ### host
    /// Host on which the HostProfile application needs to be
    /// carried out.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor
    /// the operation. If the task is successful, the
    /// *Task*.*Task.info*.*TaskInfo.result*
    /// property is a *HostProfileManagerConfigTaskList*
    /// object.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn generate_host_profile_task_list_task(&self, config_spec: &crate::types::structs::HostConfigSpec, host: &crate::types::structs::ManagedObjectReference) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_profile_manager::GenerateHostProfileTaskListRequestType {config_spec, host, };
        let bytes = self.client.invoke("", "HostProfileManager", &self.mo_id, "GenerateHostProfileTaskList_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Returns the status of the answer files associated with specified hosts.
    /// 
    /// This method returns the most recent status determined by
    /// *HostProfileManager.CheckAnswerFileStatus_Task*.
    /// See *HostProfileManagerAnswerFileStatus_enum* for valid values.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// The hosts the answer file is associated with.
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// List of answer file status objects.
    #[inline]
    pub fn query_answer_file_status(&self, host: &[crate::types::structs::ManagedObjectReference]) -> Result<Option<Vec<crate::types::structs::AnswerFileStatusResult>>> {
        let input = crate::mo::host_profile_manager::QueryAnswerFileStatusRequestType {host, };
        let bytes_opt = self.client.invoke_optional("", "HostProfileManager", &self.mo_id, "QueryAnswerFileStatus", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get the Metadata information for the policyNames.
    /// 
    /// PolicyNames are available with the defaultProfile obtained by invoking the
    /// method createDefaultProfile.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### policy_name
    /// Retrieve metadata for the specified policyNames.
    /// If policyName is not specified, metadata for all policies will be returned.
    ///
    /// ### profile
    /// Base profile whose context needs to be used during the operation
    /// 
    /// Refers instance of *Profile*.
    ///
    /// ## Returns:
    ///
    /// The metadata information for the policy.
    #[inline]
    pub fn query_policy_metadata(&self, policy_name: Option<&[String]>, profile: Option<&crate::types::structs::ManagedObjectReference>) -> Result<Option<Vec<crate::types::structs::ProfilePolicyMetadata>>> {
        let input = crate::mo::host_profile_manager::QueryPolicyMetadataRequestType {policy_name, profile, };
        let bytes_opt = self.client.invoke_optional("", "HostProfileManager", &self.mo_id, "QueryPolicyMetadata", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Retrieve the metadata for a set of profiles.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### profile_name
    /// Names of the profiles for which metadata is requested.
    /// If not set, the method returns metadata for all the profiles.
    ///
    /// ### profile
    /// Base profile whose context needs to be used during the operation
    /// 
    /// Refers instance of *Profile*.
    ///
    /// ## Returns:
    ///
    /// List of profile metadata objects.
    #[inline]
    pub fn query_host_profile_metadata(&self, profile_name: Option<&[String]>, profile: Option<&crate::types::structs::ManagedObjectReference>) -> Result<Option<Vec<crate::types::structs::ProfileMetadata>>> {
        let input = crate::mo::host_profile_manager::QueryHostProfileMetadataRequestType {profile_name, profile, };
        let bytes_opt = self.client.invoke_optional("", "HostProfileManager", &self.mo_id, "QueryHostProfileMetadata", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get information about the structure of the profile.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### profile
    /// Base profile whose context needs to be used during the operation
    /// 
    /// Refers instance of *Profile*.
    ///
    /// ## Returns:
    ///
    /// The profile structure.
    #[inline]
    pub fn query_profile_structure(&self, profile: Option<&crate::types::structs::ManagedObjectReference>) -> Result<crate::types::structs::ProfileProfileStructure> {
        let input = crate::mo::host_profile_manager::QueryProfileStructureRequestType {profile, };
        let bytes = self.client.invoke("", "HostProfileManager", &self.mo_id, "QueryProfileStructure", Some(&input))?;
        let result: crate::types::structs::ProfileProfileStructure = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Returns the answer file associated with a particular host.
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Host with which the answer file is associated.
    /// 
    /// ***Required privileges:*** Profile.Edit
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// Answer file object will be returned if it exists.
    #[inline]
    pub fn retrieve_answer_file(&self, host: &crate::types::structs::ManagedObjectReference) -> Result<Option<crate::types::structs::AnswerFile>> {
        let input = crate::mo::host_profile_manager::RetrieveAnswerFileRequestType {host, };
        let bytes_opt = self.client.invoke_optional("", "HostProfileManager", &self.mo_id, "RetrieveAnswerFile", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Returns the answer file associated with a particular host, augmented
    /// with whatever answer file values are required for the supplied host
    /// profile.
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Host with which the answer file is associated.
    /// 
    /// ***Required privileges:*** Profile.Edit
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ### apply_profile
    /// Profile configuration used to generate answer file
    ///
    /// ## Returns:
    ///
    /// Answer file object will be returned.
    #[inline]
    pub fn retrieve_answer_file_for_profile(&self, host: &crate::types::structs::ManagedObjectReference, apply_profile: &crate::types::structs::HostApplyProfile) -> Result<Option<crate::types::structs::AnswerFile>> {
        let input = crate::mo::host_profile_manager::RetrieveAnswerFileForProfileRequestType {host, apply_profile, };
        let bytes_opt = self.client.invoke_optional("", "HostProfileManager", &self.mo_id, "RetrieveAnswerFileForProfile", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// This is the batch version of
    /// vim.profile.host.ProfileManager@retrieveAnswerFile.
    /// 
    /// Returns a map that contains the hosts and their answer file data
    /// objects.
    ///
    /// ## Parameters:
    ///
    /// ### hosts
    /// Hosts with which the answer files are associated.
    /// 
    /// ***Required privileges:*** Profile.Edit
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// A map that contains the hosts and their answer files.
    #[inline]
    pub fn retrieve_host_customizations(&self, hosts: Option<&[crate::types::structs::ManagedObjectReference]>) -> Result<Option<Vec<crate::types::structs::StructuredCustomizations>>> {
        let input = crate::mo::host_profile_manager::RetrieveHostCustomizationsRequestType {hosts, };
        let bytes_opt = self.client.invoke_optional("", "HostProfileManager", &self.mo_id, "RetrieveHostCustomizations", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// This is the batch version of
    /// vim.profile.host.ProfileManager@retrieveAnswerFileForProfile.
    /// 
    /// Returns a map that contains the hosts and their answer files associated
    /// with these hosts, augmented with whatever answer file values are
    /// required for the supplied host profile.
    ///
    /// ## Parameters:
    ///
    /// ### hosts
    /// Hosts with which the answer files are associated.
    /// 
    /// ***Required privileges:*** Profile.Edit
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ### apply_profile
    /// Profile configuration used to generate answer file
    ///
    /// ## Returns:
    ///
    /// A map contains the hosts and their answer files.
    #[inline]
    pub fn retrieve_host_customizations_for_profile(&self, hosts: Option<&[crate::types::structs::ManagedObjectReference]>, apply_profile: &crate::types::structs::HostApplyProfile) -> Result<Option<Vec<crate::types::structs::StructuredCustomizations>>> {
        let input = crate::mo::host_profile_manager::RetrieveHostCustomizationsForProfileRequestType {hosts, apply_profile, };
        let bytes_opt = self.client.invoke_optional("", "HostProfileManager", &self.mo_id, "RetrieveHostCustomizationsForProfile", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Update the *AnswerFile* for the specified host.
    /// 
    /// If there is no answer file associated with the host, the Profile Engine
    /// uses the answer file configuration specification to create a new one.
    /// 
    /// ***Required privileges:*** Profile.Edit
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Host with which the answer file is associated.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ### config_spec
    /// Host-specific configuration data. If the configuration
    /// specification does not contain any host-specific user input
    /// (<code>configSpec</code>.*AnswerFileOptionsCreateSpec.userInput*),
    /// the method does not perform any operation on the answer file.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor
    /// the operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***AnswerFileUpdateFailed***: If the answer file could not be updated.
    /// 
    /// ***InvalidArgument***: If the input parameters are incorrect.
    #[inline]
    pub fn update_answer_file_task(&self, host: &crate::types::structs::ManagedObjectReference, config_spec: &dyn crate::types::traits::AnswerFileCreateSpecTrait) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_profile_manager::UpdateAnswerFileRequestType {host, config_spec, };
        let bytes = self.client.invoke("", "HostProfileManager", &self.mo_id, "UpdateAnswerFile_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Validates the proposed host profile composition.
    /// 
    /// ***Required privileges:*** Profile.Edit
    ///
    /// ## Parameters:
    ///
    /// ### source
    /// The source host profile of the configurations for
    /// composition.
    /// 
    /// Refers instance of *Profile*.
    ///
    /// ### targets
    /// The array of target host profiles that the configurations
    /// composite into.
    /// 
    /// Refers instances of *Profile*.
    ///
    /// ### to_be_merged
    /// A *HostApplyProfile* object
    /// contains the sub profiles that will be merged from the source to
    /// the target host profiles, and all the ancestors of these sub
    /// profiles. For singleton sub profile, it will be added into a
    /// target host profile if it doesn't exist in the target; otherwise,
    /// it replaces the one in the target.
    /// The member variable
    /// *ApplyProfile.toBeMerged* of these sub profiles
    /// should have a value of <code>true</code>. The member variables
    /// *ApplyProfile.toBeMerged*
    /// *ApplyProfile.toReplaceWith*,
    /// *ApplyProfile.toBeDeleted*
    /// of the ancestors should have a value of <code>false</code>.
    ///
    /// ### to_replace_with
    /// A *HostApplyProfile* object
    /// contains the sub profiles that will be used to replace the array
    /// in the target host profiles, and all the ancestors of these sub
    /// profiles.
    /// Similar to above except that the member variable
    /// *ApplyProfile.toReplaceWith*
    /// is turned on.
    ///
    /// ### to_be_deleted
    /// A *HostApplyProfile* object
    /// contains the sub profiles that will be deleted from the source
    /// **and** the target host profiles, and all the ancestors of
    /// these sub profiles.
    /// Similar to above except that the member variable
    /// *ApplyProfile.toBeDeleted*
    /// is turned on.
    ///
    /// ### enable_status_to_be_copied
    /// A *HostApplyProfile*
    /// object contains the sub profiles that the member variable
    /// *ApplyProfile.enabled* will be copied from the
    /// source host profile to all the target host profiles, and all the
    /// ancestors of these sub profiles.
    /// The member variable
    /// *ApplyProfile.copyEnableStatus*
    /// of these sub profiles is turned on. The member variable
    /// *ApplyProfile.copyEnableStatus* of the
    /// *ApplyProfile.copyEnableStatus* of the
    /// ancestors should have a value of <code>false</code>.
    ///
    /// ### error_only
    /// Indicates that the validation result for each target
    /// don't contain the source-target difference.
    ///
    /// ## Returns:
    ///
    /// This method will returns a *Task* object with which to
    /// monitor the operation. The
    /// *Task*.*Task.info*.*TaskInfo.result*
    /// will contain a
    /// *HostProfileManagerCompositionValidationResult*
    /// object containing the status of the operation, any validation errors
    /// and the validation results.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn validate_host_profile_composition_task(&self, source: &crate::types::structs::ManagedObjectReference, targets: Option<&[crate::types::structs::ManagedObjectReference]>, to_be_merged: Option<&crate::types::structs::HostApplyProfile>, to_replace_with: Option<&crate::types::structs::HostApplyProfile>, to_be_deleted: Option<&crate::types::structs::HostApplyProfile>, enable_status_to_be_copied: Option<&crate::types::structs::HostApplyProfile>, error_only: Option<bool>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_profile_manager::ValidateHostProfileCompositionRequestType {source, targets, to_be_merged, to_replace_with, to_be_deleted, enable_status_to_be_copied, error_only, };
        let bytes = self.client.invoke("", "HostProfileManager", &self.mo_id, "ValidateHostProfileComposition_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// A list of profiles known to this ProfileManager.
    /// 
    /// ***Required privileges:*** Profile.View
    ///
    /// ## Returns:
    ///
    /// Refers instances of *Profile*.
    #[inline]
    pub fn profile(&self) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostProfileManager", &self.mo_id, "profile")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
