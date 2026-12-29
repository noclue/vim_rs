use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object manages the PciPassthru state of the host.
#[derive(Clone)]
pub struct HostPciPassthruSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostPciPassthruSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Refresh the available PciPassthru information.
    /// 
    /// ***Required privileges:*** Host.Config.Settings
    #[inline]
    pub fn refresh(&self) -> Result<()> {
        self.client.invoke_void("", "HostPciPassthruSystem", &self.mo_id, "Refresh", None)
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
        let input = crate::mo::host_pci_passthru_system::SetCustomValueRequestType {key, value, };
        self.client.invoke_void("", "HostPciPassthruSystem", &self.mo_id, "setCustomValue", Some(&input))
    }
    /// Updates the PciPassthru configuration, this will
    /// get called for the dependent device with the enabled
    /// bool set
    /// 
    /// ***Required privileges:*** Host.Config.PciPassthru
    ///
    /// ## Parameters:
    ///
    /// ### config
    /// The new PciPassthru configuration information.
    ///
    /// ## Errors:
    ///
    /// ***HostConfigFault***: if an error occurs.
    #[inline]
    pub fn update_passthru_config(&self, config: &[Box<dyn crate::types::traits::HostPciPassthruConfigTrait>]) -> Result<()> {
        let input = crate::mo::host_pci_passthru_system::UpdatePassthruConfigRequestType {config, };
        self.client.invoke_void("", "HostPciPassthruSystem", &self.mo_id, "UpdatePassthruConfig", Some(&input))
    }
    /// List of custom field definitions that are valid for the object's type.
    /// 
    /// The fields are sorted by *CustomFieldDef.name*.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn available_field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostPciPassthruSystem", &self.mo_id, "availableField")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Array of PciPassthru information
    /// 
    /// ***Required privileges:*** System.Read
    #[inline]
    pub fn pci_passthru_info(&self) -> Result<Vec<Box<dyn crate::types::traits::HostPciPassthruInfoTrait>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostPciPassthruSystem", &self.mo_id, "pciPassthruInfo")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property pciPassthruInfo was empty".to_string()))?;
        let result: Vec<Box<dyn crate::types::traits::HostPciPassthruInfoTrait>> = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Array of Sriov Device Pool information
    /// 
    /// ***Required privileges:*** System.Read
    #[inline]
    pub fn sriov_device_pool_info(&self) -> Result<Option<Vec<Box<dyn crate::types::traits::HostSriovDevicePoolInfoTrait>>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostPciPassthruSystem", &self.mo_id, "sriovDevicePoolInfo")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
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
        let pv_opt = self.client.fetch_property_raw("", "HostPciPassthruSystem", &self.mo_id, "value")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
