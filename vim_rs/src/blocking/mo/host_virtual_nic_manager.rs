use crate::blocking::Client;
use crate::core::client::Result;
/// The VirtualNicManager managed object describes the special Virtual NIC
/// configuration of the host.
#[derive(Clone)]
pub struct HostVirtualNicManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostVirtualNicManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Deselect the VirtualNic to be a special type.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### nic_type
    /// The type of VirtualNic that would be deselected
    ///
    /// ### device
    /// The device that uniquely identifies the VirtualNic.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if nicType is invalid, device represents
    /// a nonexistent or invalid VirtualNic, or the VirtualNic is
    /// not selected
    /// 
    /// ***HostConfigFault***: for any other failure.
    #[inline]
    pub fn deselect_vnic_for_nic_type(&self, nic_type: &str, device: &str) -> Result<()> {
        let input = crate::mo::host_virtual_nic_manager::DeselectVnicForNicTypeRequestType {nic_type, device, };
        self.client.invoke_void("", "HostVirtualNicManager", &self.mo_id, "DeselectVnicForNicType", Some(&input))
    }
    /// Get the NetConfig for the specified nicType
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Parameters:
    ///
    /// ### nic_type
    /// The *HostVirtualNicManagerNicType_enum*
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if nicType is invalid
    /// 
    /// ***HostConfigFault***: for any other failure.
    #[inline]
    pub fn query_net_config(&self, nic_type: &str) -> Result<Option<crate::types::structs::VirtualNicManagerNetConfig>> {
        let input = crate::mo::host_virtual_nic_manager::QueryNetConfigRequestType {nic_type, };
        let bytes_opt = self.client.invoke_optional("", "HostVirtualNicManager", &self.mo_id, "QueryNetConfig", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Select the NicType of the VirtualNic.
    /// 
    /// Selecting a device automatically
    /// deselects the previous selection if *VirtualNicManagerNetConfig.multiSelectAllowed*
    /// is false for the specified nicType.
    /// Else, the device is added to the list of selected nics.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### nic_type
    /// The type of VirtualNic that would be selected
    ///
    /// ### device
    /// The device that uniquely identifies the VirtualNic.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if nicType is invalid, or device represents a
    /// nonexistent or invalid VirtualNic
    /// 
    /// ***HostConfigFault***: for any other failure.
    #[inline]
    pub fn select_vnic_for_nic_type(&self, nic_type: &str, device: &str) -> Result<()> {
        let input = crate::mo::host_virtual_nic_manager::SelectVnicForNicTypeRequestType {nic_type, device, };
        self.client.invoke_void("", "HostVirtualNicManager", &self.mo_id, "SelectVnicForNicType", Some(&input))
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
        let input = crate::mo::host_virtual_nic_manager::SetCustomValueRequestType {key, value, };
        self.client.invoke_void("", "HostVirtualNicManager", &self.mo_id, "setCustomValue", Some(&input))
    }
    /// List of custom field definitions that are valid for the object's type.
    /// 
    /// The fields are sorted by *CustomFieldDef.name*.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn available_field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostVirtualNicManager", &self.mo_id, "availableField")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Network configuration.
    #[inline]
    pub fn info(&self) -> Result<crate::types::structs::HostVirtualNicManagerInfo> {
        let pv_opt = self.client.fetch_property_raw("", "HostVirtualNicManager", &self.mo_id, "info")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property info was empty".to_string()))?;
        let result: crate::types::structs::HostVirtualNicManagerInfo = crate::core::client::extract_property(pv)?;
        Ok(result)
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
        let pv_opt = self.client.fetch_property_raw("", "HostVirtualNicManager", &self.mo_id, "value")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
