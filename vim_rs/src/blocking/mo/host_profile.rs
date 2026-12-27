use crate::blocking::Client;
use crate::core::client::Result;
/// A host profile describes ESX Server configuration.
/// 
/// The *HostProfile* managed object provides access to profile data and
/// it defines methods to manipulate the profile.
/// A host profile is a combination of subprofiles, each of which contains
/// configuration data for a specific capability. Some examples of host capabilities are
/// authentication, memory, networking, and security. For access to individual subprofiles,
/// see the *HostApplyProfile* data object
/// (*HostProfile*.*Profile.config*.*HostProfileConfigInfo.applyProfile*).
/// 
/// Host profiles are part of the stateless configuration architecture.
/// In the stateless environment, a Profile Engine runs on each ESX host,
/// but an ESX host does not store its own configuration state. Instead,
/// host configuration data is stored on vCenter Servers. Every time a host
/// boots or reboots, it obtains its profile from the vCenter Server.
/// - To create a base host profile use the
///   *HostProfileManager*.*ProfileManager.CreateProfile*
///   method. To create a profile from an ESX host, specify a
///   *HostProfileHostBasedConfigSpec*. To create a profile from a file,
///   specify a *HostProfileSerializedHostProfileSpec*.
/// - To create a subprofile for a particular host capability, use the
///   *HostProfileManager*.*HostProfileManager.CreateDefaultProfile*
///   method. After you create the default profile you can modify it and save it in the base profile.
/// - To update an existing profile, use the
///   *HostProfile*.*HostProfile.UpdateHostProfile* method.
/// - To apply a host profile to an ESX host, use the *HostProfile.ExecuteHostProfile* method
///   to generate configuration changes, then call the
///   *HostProfileManager*.*HostProfileManager.ApplyHostConfig_Task*
///   method to apply them.
///   
/// <u>Host-Specific Configuration</u>
/// 
/// An individual host or a set of hosts may have some configuration settings
/// that are different from the settings specified in the host profile.
/// For example, the IP configuration for the host's virtual network adapters
/// must be unique.
/// - To verify host-specific data, use the <code>deferredParam</code> parameter
///   to the *HostProfile.ExecuteHostProfile* method.
///   The Profile Engine will determine if you have specified all of the required
///   parameters for the host configuration. If additional data is required,
///   call the *HostProfile.ExecuteHostProfile* method again as many times as necessary
///   to verify a complete set of parameters.
/// - To apply host-specific data, use the <code>userInput</code> parameter to the
///   *HostProfileManager*.*HostProfileManager.ApplyHostConfig_Task*
///   method.
///   
///   
/// The Profile Engine saves host-specific data in an *AnswerFile*
/// that is stored on the vCenter Server.
/// The *HostProfileManager* provides several methods to manipulate
/// answer files.
/// 
/// <u>Profile Compliance</u>
/// 
/// You can create associations between hosts and profiles to support compliance checking.
/// When you perform compliance checking, you can determine if a host configuration
/// conforms to a host profile.
/// - To create an association between a host and a profile, use the
///   *Profile.AssociateProfile* method.
///   The method adds the host to the
///   *HostProfile*.*Profile.entity*\[\] list.
/// - To retrieve the list of profiles associated with a host, use the
///   *HostProfileManager*.*ProfileManager.FindAssociatedProfile*
///   method.
/// - To check host compliance, use the
///   *Profile.CheckProfileCompliance_Task* method.
///   If you do not specify any hosts, the method will check the compliance of all hosts
///   that are associated with the profile.
///   
///   
/// You can also use the Profile Compliance Manager to check compliance by specifying
/// profiles, entities (hosts), or both. See
/// *ProfileComplianceManager*.*ProfileComplianceManager.CheckCompliance_Task*.
/// 
/// <u>Profile Plug-Ins</u>
/// 
/// The vSphere architecture uses VMware profile plug-ins to define profile extensions.
/// For information about using a plug-in to extend a host profile, see the VMware Technical Note
/// _Developing a Host Profile Extension Plug-in_.
/// 
/// For access to host configuration data that is defined by plug-ins, use the
/// *ApplyProfile*.*ApplyProfile.policy*\[\] and
/// *ApplyProfile*.*ApplyProfile.property*\[\] lists.
/// The *HostApplyProfile* and its subprofiles, which collectively
/// define host configuration data, are derived from the *ApplyProfile*.
/// - Policies store ESX configuration data in *PolicyOption* objects.
/// - Profile property lists contain subprofiles defined by plug-ins. Subprofiles can be nested.
///   - Subprofile lists are available as an extension to the base host profile
///     (*HostProfile*.*Profile.config*.*HostProfileConfigInfo.applyProfile*.*ApplyProfile.property*\[\]).
///   - Subprofile lists are available as extensions to the host subprofiles - for example,
///     the network subprofile
///     (*HostApplyProfile*.*HostApplyProfile.network*.*ApplyProfile.property*\[\]).
///     
///   
/// If you make changes to host profile data, later versions of profile plug-ins may not support
/// the host configuration implied by the changes that you make. When a subsequent vSphere
/// version becomes available, you must verify that the new version supports any previous
/// configuration changes that you have made.
#[derive(Clone)]
pub struct HostProfile {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostProfile {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// This API will update the validationState to Ready
    /// from Failed, invalidate the validationFailureInfo
    /// and reset the validationStateUpdateTime.
    /// 
    /// This API will return error if the validationState
    /// is Running.
    /// 
    /// ***Required privileges:*** Profile.Edit
    #[inline]
    pub fn host_profile_reset_validation_state(&self) -> Result<()> {
        self.client.invoke_void("", "HostProfile", &self.mo_id, "HostProfileResetValidationState", None)
    }
    /// Associate a profile with a managed entity.
    /// 
    /// You can check the compliance of
    /// entities associated with a profile by calling the
    /// *Profile.CheckProfileCompliance_Task* method.
    /// 
    /// ***Required privileges:*** Profile.Edit
    ///
    /// ## Parameters:
    ///
    /// ### entity
    /// The entity(s) to associate with the profile.
    /// If an entity is already associated with the profile, the association is
    /// maintained and the vCenter Server does not perform any action.
    /// 
    /// Refers instances of *ManagedEntity*.
    #[inline]
    pub fn associate_profile(&self, entity: &[crate::types::structs::ManagedObjectReference]) -> Result<()> {
        let input = crate::mo::host_profile::AssociateProfileRequestType {entity, };
        self.client.invoke_void("", "HostProfile", &self.mo_id, "AssociateProfile", Some(&input))
    }
    /// Check compliance of an entity against a Profile.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### entity
    /// If specified, the compliance check is performed on this entity.
    /// If the entity is not specified, the vCenter Server runs a compliance check on all the
    /// entities associated with the profile. The entity does not have to be associated with the
    /// profile.
    /// 
    /// Refers instances of *ManagedEntity*.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor the
    /// operation.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn check_profile_compliance_task(&self, entity: Option<&[crate::types::structs::ManagedObjectReference]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_profile::CheckProfileComplianceRequestType {entity, };
        let bytes = self.client.invoke("", "HostProfile", &self.mo_id, "CheckProfileCompliance_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Destroy the profile.
    /// 
    /// ***Required privileges:*** Profile.Delete
    #[inline]
    pub fn destroy_profile(&self) -> Result<()> {
        self.client.invoke_void("", "HostProfile", &self.mo_id, "DestroyProfile", None)
    }
    /// Remove the association between a profile and a managed entity.
    /// 
    /// ***Required privileges:*** Profile.Edit
    ///
    /// ## Parameters:
    ///
    /// ### entity
    /// List of entities. The vCenter Server will remove the associations
    /// that the profile has with the entities in the list. If unset,
    /// the Server removes all the associations that the profile has with any
    /// managed entities in the inventory.
    /// If the specified entity is not associated with the profile,
    /// the Server does not perform any action.
    /// 
    /// Refers instances of *ManagedEntity*.
    #[inline]
    pub fn dissociate_profile(&self, entity: Option<&[crate::types::structs::ManagedObjectReference]>) -> Result<()> {
        let input = crate::mo::host_profile::DissociateProfileRequestType {entity, };
        self.client.invoke_void("", "HostProfile", &self.mo_id, "DissociateProfile", Some(&input))
    }
    /// Run the Profile Engine to determine the list of configuration changes
    /// needed for the specified host.
    /// 
    /// The method generates configuration changes
    /// based on the host profile.
    /// 
    /// You can also specify deferred parameters to verify additional host-specific data.
    /// The Profile Engine uses the policy options
    /// (*HostProfile*.*Profile.config*.*HostProfileConfigInfo.applyProfile*.*ApplyProfile.policy*\[\])
    /// to determine the required parameters
    /// (*PolicyOption*.*PolicyOption.parameter*\[\])
    /// for host configuration. If you do not provide all of the required parameters,
    /// you must call the method again to provide the complete list to the Profile Engine.
    /// After successful profile execution, when you apply the profile,
    /// the Profile Engine will save the host-specific data in an *AnswerFile*.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Host on which to execute the profile.
    /// The host does not have to be associated with the profile.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ### deferred_param
    /// Additional configuration data to be applied to the host.
    /// This should contain all of the host-specific data, including data from from
    /// previous calls to the method.
    ///
    /// ## Returns:
    ///
    /// Result of the execution. If the operation is successful
    /// (*ProfileExecuteResult*.*ProfileExecuteResult.status*<code>=success</code>),
    /// the result object includes a valid host configuration specification that you can pass to the
    /// *HostProfileManager*.*HostProfileManager.ApplyHostConfig_Task*
    /// method.
    /// 
    /// If the operation is not successful, the object contains error information
    /// or information about additional data required for the host configuration.
    /// If additional data is required, the required input list
    /// (*ProfileExecuteResult*.*ProfileExecuteResult.requireInput*\[\])
    /// contains both the <code>deferredParam</code> data and paths to missing parameters.
    /// After you fill in the missing parameters, pass the complete required input
    /// list via the <code>deferredParam</code> parameter in another call to the execute method
    /// to finish input verification. After successful profile execution, you can pass
    /// the verified required input list to the *HostProfileManager.ApplyHostConfig_Task*
    /// method.
    #[inline]
    pub fn execute_host_profile(&self, host: &crate::types::structs::ManagedObjectReference, deferred_param: Option<&[crate::types::structs::ProfileDeferredPolicyOptionParameter]>) -> Result<Box<dyn crate::types::traits::ProfileExecuteResultTrait>> {
        let input = crate::mo::host_profile::ExecuteHostProfileRequestType {host, deferred_param, };
        let bytes = self.client.invoke("", "HostProfile", &self.mo_id, "ExecuteHostProfile", Some(&input))?;
        let result: Box<dyn crate::types::traits::ProfileExecuteResultTrait> = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Export the profile in a serialized form.
    /// 
    /// To use the serialized string to create a profile,
    /// specify a *ProfileSerializedCreateSpec* when you call the
    /// *HostProfileManager*.*ProfileManager.CreateProfile*
    /// method.
    /// 
    /// ***Required privileges:*** Profile.Export
    ///
    /// ## Returns:
    ///
    /// Serialized form of the profile.
    #[inline]
    pub fn export_profile(&self) -> Result<String> {
        let bytes = self.client.invoke("", "HostProfile", &self.mo_id, "ExportProfile", None)?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Returns the localizable description for the profile.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Returns:
    ///
    /// Profile divided into sections containing element descriptions and messages.
    #[inline]
    pub fn retrieve_description(&self) -> Result<Option<crate::types::structs::ProfileDescription>> {
        let bytes_opt = self.client.invoke_optional("", "HostProfile", &self.mo_id, "RetrieveDescription", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Update the <code>HostProfile</code> with the specified configuration data.
    /// 
    /// ***Required privileges:*** Profile.Edit
    ///
    /// ## Parameters:
    ///
    /// ### config
    /// Specification containing the new data.
    ///
    /// ## Errors:
    ///
    /// ***DuplicateName***: If the profile with the new name already exists.
    /// 
    /// ***ProfileUpdateFailed***: if errors were encountered when updating
    /// the profile.
    #[inline]
    pub fn update_host_profile(&self, config: &dyn crate::types::traits::HostProfileConfigSpecTrait) -> Result<()> {
        let input = crate::mo::host_profile::UpdateHostProfileRequestType {config, };
        self.client.invoke_void("", "HostProfile", &self.mo_id, "UpdateHostProfile", Some(&input))
    }
    /// Sets the *HostProfile*.*HostProfile.referenceHost* property.
    /// 
    /// ***Required privileges:*** Profile.Edit
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Reference host to use. If unset, the *HostProfile.referenceHost*
    /// property is cleared.
    /// 
    /// Refers instance of *HostSystem*.
    #[inline]
    pub fn update_reference_host(&self, host: Option<&crate::types::structs::ManagedObjectReference>) -> Result<()> {
        let input = crate::mo::host_profile::UpdateReferenceHostRequestType {host, };
        self.client.invoke_void("", "HostProfile", &self.mo_id, "UpdateReferenceHost", Some(&input))
    }
    /// The latest compliance check time.
    /// 
    /// ***Since:*** vSphere API Release 8.0.1.0
    #[inline]
    pub fn compliance_check_time(&self) -> Result<Option<String>> {
        let pv_opt = self.client.fetch_property_raw("", "HostProfile", &self.mo_id, "complianceCheckTime")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Overall compliance of entities associated with this profile.
    /// 
    /// If one of the entities is out of compliance, the profile is <code>nonCompliant</code>.
    /// If all entities are in compliance, the profile is <code>compliant</code>.
    /// If the compliance status of one of the entities is not known, compliance status
    /// of the profile is <code>unknown</code>.
    /// See *ComplianceResultStatus_enum*.
    #[inline]
    pub fn compliance_status(&self) -> Result<String> {
        let pv_opt = self.client.fetch_property_raw("", "HostProfile", &self.mo_id, "complianceStatus")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property complianceStatus was empty".to_string()))?;
        let result: String = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Configuration data for the profile.
    /// 
    /// ***Required privileges:*** Profile.Edit
    #[inline]
    pub fn config(&self) -> Result<Box<dyn crate::types::traits::ProfileConfigInfoTrait>> {
        let pv_opt = self.client.fetch_property_raw("", "HostProfile", &self.mo_id, "config")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property config was empty".to_string()))?;
        let result: Box<dyn crate::types::traits::ProfileConfigInfoTrait> = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Time at which the profile was created.
    #[inline]
    pub fn created_time(&self) -> Result<String> {
        let pv_opt = self.client.fetch_property_raw("", "HostProfile", &self.mo_id, "createdTime")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property createdTime was empty".to_string()))?;
        let result: String = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Deprecated as of vSphere API 5.0. use *Profile.RetrieveDescription* instead.
    /// 
    /// Localizable description of the profile
    #[inline]
    pub fn description(&self) -> Result<Option<crate::types::structs::ProfileDescription>> {
        let pv_opt = self.client.fetch_property_raw("", "HostProfile", &self.mo_id, "description")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// List of managed entities associated with the profile.
    ///
    /// ## Returns:
    ///
    /// Refers instances of *ManagedEntity*.
    #[inline]
    pub fn entity(&self) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostProfile", &self.mo_id, "entity")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Time at which the profile was last modified.
    #[inline]
    pub fn modified_time(&self) -> Result<String> {
        let pv_opt = self.client.fetch_property_raw("", "HostProfile", &self.mo_id, "modifiedTime")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property modifiedTime was empty".to_string()))?;
        let result: String = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Name of the profile.
    #[inline]
    pub fn name(&self) -> Result<String> {
        let pv_opt = self.client.fetch_property_raw("", "HostProfile", &self.mo_id, "name")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property name was empty".to_string()))?;
        let result: String = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Reference host in use for this host profile.
    /// 
    /// To set this property,
    /// use the *HostProfile.UpdateReferenceHost*
    /// method. If you do not specify a host for validation
    /// (*HostProfileCompleteConfigSpec*.*HostProfileCompleteConfigSpec.validatorHost*),
    /// the Profile Engine uses the reference host to validate the profile.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *HostSystem*.
    #[inline]
    pub fn reference_host(&self) -> Result<Option<crate::types::structs::ManagedObjectReference>> {
        let pv_opt = self.client.fetch_property_raw("", "HostProfile", &self.mo_id, "referenceHost")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// This object is created or updated if the *HostProfileValidationState_enum*
    /// is Failed.
    /// 
    /// This object captures the most recent validation
    /// result for the host profile object in case of failure.
    #[inline]
    pub fn validation_failure_info(&self) -> Result<Option<crate::types::structs::HostProfileValidationFailureInfo>> {
        let pv_opt = self.client.fetch_property_raw("", "HostProfile", &self.mo_id, "validationFailureInfo")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// State of the host profile validation operation.
    /// 
    /// The values
    /// of the state will be one of *HostProfileValidationState_enum* enumerations.
    #[inline]
    pub fn validation_state(&self) -> Result<Option<String>> {
        let pv_opt = self.client.fetch_property_raw("", "HostProfile", &self.mo_id, "validationState")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Update time of the validation operation.
    #[inline]
    pub fn validation_state_update_time(&self) -> Result<Option<String>> {
        let pv_opt = self.client.fetch_property_raw("", "HostProfile", &self.mo_id, "validationStateUpdateTime")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
