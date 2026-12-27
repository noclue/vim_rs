use crate::blocking::Client;
use crate::core::client::Result;
/// Deprecated as of VI API 4.0, use *HostConfigManager.virtualNicManager*.
/// 
/// The VMotionSystem managed object describes the VMotion configuration
/// of the host.
#[derive(Clone)]
pub struct HostVMotionSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostVMotionSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Indicate that no VirtualNic should be used for VMotion.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Errors:
    ///
    /// ***HostConfigFault***: is a failure occurred
    #[inline]
    pub fn deselect_vnic(&self) -> Result<()> {
        self.client.invoke_void("", "HostVMotionSystem", &self.mo_id, "DeselectVnic", None)
    }
    /// Select the VirtualNic to be used for VMotion.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### device
    /// The device that uniquely identifies the VirtualNic.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if key represents a nonexistent or invalid VirtualNic.
    /// 
    /// ***HostConfigFault***: for any other failure
    #[inline]
    pub fn select_vnic(&self, device: &str) -> Result<()> {
        let input = crate::mo::host_v_motion_system::SelectVnicRequestType {device, };
        self.client.invoke_void("", "HostVMotionSystem", &self.mo_id, "SelectVnic", Some(&input))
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
        let input = crate::mo::host_v_motion_system::SetCustomValueRequestType {key, value, };
        self.client.invoke_void("", "HostVMotionSystem", &self.mo_id, "setCustomValue", Some(&input))
    }
    /// Update the IP configuration of VMotion VirtualNic.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### ip_config
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if no VirtualNic is selected for VMotion.
    /// 
    /// ***InvalidArgument***: if the IpConfig is invalid or cannot be used.
    /// 
    /// ***HostConfigFault***: for any other failure
    #[inline]
    pub fn update_ip_config(&self, ip_config: &dyn crate::types::traits::HostIpConfigTrait) -> Result<()> {
        let input = crate::mo::host_v_motion_system::UpdateIpConfigRequestType {ip_config, };
        self.client.invoke_void("", "HostVMotionSystem", &self.mo_id, "UpdateIpConfig", Some(&input))
    }
    /// List of custom field definitions that are valid for the object's type.
    /// 
    /// The fields are sorted by *CustomFieldDef.name*.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn available_field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostVMotionSystem", &self.mo_id, "availableField")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// IP configuration of the VMotion VirtualNic.
    #[inline]
    pub fn ip_config(&self) -> Result<Option<Box<dyn crate::types::traits::HostIpConfigTrait>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostVMotionSystem", &self.mo_id, "ipConfig")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// VMotion network configuration.
    #[inline]
    pub fn net_config(&self) -> Result<Option<crate::types::structs::HostVMotionNetConfig>> {
        let pv_opt = self.client.fetch_property_raw("", "HostVMotionSystem", &self.mo_id, "netConfig")?;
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
        let pv_opt = self.client.fetch_property_raw("", "HostVMotionSystem", &self.mo_id, "value")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
