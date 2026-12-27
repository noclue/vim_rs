use crate::blocking::Client;
use crate::core::client::Result;
/// The *HostBootDeviceSystem* managed object provides methods to query and update
/// a host boot device configuration.
#[derive(Clone)]
pub struct HostBootDeviceSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostBootDeviceSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Retrieves a list of the available boot devices for the host system.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Returns:
    ///
    /// The boot device information for the host. The returned object has a
    /// list of *HostBootDevice* data objects; each boot
    /// device object defines a description and a key to identify the device.
    /// The order of devices in the list is unpredictable.
    /// The returned *HostBootDeviceInfo* data object also contains
    /// the key of the current boot device.
    #[inline]
    pub fn query_boot_devices(&self) -> Result<Option<crate::types::structs::HostBootDeviceInfo>> {
        let bytes_opt = self.client.invoke_optional("", "HostBootDeviceSystem", &self.mo_id, "QueryBootDevices", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Sets the current boot device for the host system.
    /// 
    /// ***Required privileges:*** Host.Config.Maintenance
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// The *HostBootDevice.key* of the
    /// *HostBootDevice* from which the host will boot.
    #[inline]
    pub fn update_boot_device(&self, key: &str) -> Result<()> {
        let input = crate::mo::host_boot_device_system::UpdateBootDeviceRequestType {key, };
        self.client.invoke_void("", "HostBootDeviceSystem", &self.mo_id, "UpdateBootDevice", Some(&input))
    }
}
