use crate::blocking::Client;
use crate::core::client::Result;
#[derive(Clone)]
pub struct ClusterProfile {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl ClusterProfile {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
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
        let input = crate::mo::cluster_profile::AssociateProfileRequestType {entity, };
        self.client.invoke_void("", "ClusterProfile", &self.mo_id, "AssociateProfile", Some(&input))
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
        let input = crate::mo::cluster_profile::CheckProfileComplianceRequestType {entity, };
        let bytes = self.client.invoke("", "ClusterProfile", &self.mo_id, "CheckProfileCompliance_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Destroy the profile.
    /// 
    /// ***Required privileges:*** Profile.Delete
    #[inline]
    pub fn destroy_profile(&self) -> Result<()> {
        self.client.invoke_void("", "ClusterProfile", &self.mo_id, "DestroyProfile", None)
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
        let input = crate::mo::cluster_profile::DissociateProfileRequestType {entity, };
        self.client.invoke_void("", "ClusterProfile", &self.mo_id, "DissociateProfile", Some(&input))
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
        let bytes = self.client.invoke("", "ClusterProfile", &self.mo_id, "ExportProfile", None)?;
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
        let bytes_opt = self.client.invoke_optional("", "ClusterProfile", &self.mo_id, "RetrieveDescription", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Update the ClusterProfile with the specified config.
    /// 
    /// ***Required privileges:*** Profile.Edit
    ///
    /// ## Parameters:
    ///
    /// ### config
    /// Specification which describes the changes.
    ///
    /// ## Errors:
    ///
    /// ***DuplicateName***: If the profile with the new name already exists.
    #[inline]
    pub fn update_cluster_profile(&self, config: &dyn crate::types::traits::ClusterProfileConfigSpecTrait) -> Result<()> {
        let input = crate::mo::cluster_profile::UpdateClusterProfileRequestType {config, };
        self.client.invoke_void("", "ClusterProfile", &self.mo_id, "UpdateClusterProfile", Some(&input))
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
        let pv_opt = self.client.fetch_property_raw("", "ClusterProfile", &self.mo_id, "complianceStatus")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property complianceStatus was empty".to_string()))?;
        let result: String = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Configuration data for the profile.
    /// 
    /// ***Required privileges:*** Profile.Edit
    #[inline]
    pub fn config(&self) -> Result<Box<dyn crate::types::traits::ProfileConfigInfoTrait>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterProfile", &self.mo_id, "config")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property config was empty".to_string()))?;
        let result: Box<dyn crate::types::traits::ProfileConfigInfoTrait> = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Time at which the profile was created.
    #[inline]
    pub fn created_time(&self) -> Result<String> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterProfile", &self.mo_id, "createdTime")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property createdTime was empty".to_string()))?;
        let result: String = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Deprecated as of vSphere API 5.0. use *Profile.RetrieveDescription* instead.
    /// 
    /// Localizable description of the profile
    #[inline]
    pub fn description(&self) -> Result<Option<crate::types::structs::ProfileDescription>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterProfile", &self.mo_id, "description")?;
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
        let pv_opt = self.client.fetch_property_raw("", "ClusterProfile", &self.mo_id, "entity")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Time at which the profile was last modified.
    #[inline]
    pub fn modified_time(&self) -> Result<String> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterProfile", &self.mo_id, "modifiedTime")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property modifiedTime was empty".to_string()))?;
        let result: String = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Name of the profile.
    #[inline]
    pub fn name(&self) -> Result<String> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterProfile", &self.mo_id, "name")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property name was empty".to_string()))?;
        let result: String = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
}
