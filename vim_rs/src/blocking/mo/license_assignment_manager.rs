use crate::blocking::Client;
use crate::core::client::Result;
#[derive(Clone)]
pub struct LicenseAssignmentManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl LicenseAssignmentManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Get information about all the licenses associated with an entity
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### entity_id
    /// ID of the entity. E.g. HostSystem.
    #[inline]
    pub fn query_assigned_licenses(&self, entity_id: Option<&str>) -> Result<Option<Vec<crate::types::structs::LicenseAssignmentManagerLicenseAssignment>>> {
        let input = crate::mo::license_assignment_manager::QueryAssignedLicensesRequestType {entity_id, };
        let bytes_opt = self.client.invoke_optional("", "LicenseAssignmentManager", &self.mo_id, "QueryAssignedLicenses", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Remove licenses associated with an entity
    /// 
    /// ***Required privileges:*** Global.Licenses
    ///
    /// ## Parameters:
    ///
    /// ### entity_id
    /// ID of the entity. E.g. HostSystem.
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn remove_assigned_license(&self, entity_id: &str) -> Result<()> {
        let input = crate::mo::license_assignment_manager::RemoveAssignedLicenseRequestType {entity_id, };
        self.client.invoke_void("", "LicenseAssignmentManager", &self.mo_id, "RemoveAssignedLicense", Some(&input))
    }
    /// Update the license associated with an entity
    /// 
    /// ***Required privileges:*** Global.Licenses
    ///
    /// ## Parameters:
    ///
    /// ### entity
    /// ID of the entity. E.g. HostSystem.
    ///
    /// ### license_key
    /// A license.
    ///
    /// ### entity_display_name
    /// Display name for the entity
    ///
    /// ## Returns:
    ///
    /// Returns information about the license specified in licenseKey
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn update_assigned_license(&self, entity: &str, license_key: &str, entity_display_name: Option<&str>) -> Result<crate::types::structs::LicenseManagerLicenseInfo> {
        let input = crate::mo::license_assignment_manager::UpdateAssignedLicenseRequestType {entity, license_key, entity_display_name, };
        let bytes = self.client.invoke("", "LicenseAssignmentManager", &self.mo_id, "UpdateAssignedLicense", Some(&input))?;
        let result: crate::types::structs::LicenseManagerLicenseInfo = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
