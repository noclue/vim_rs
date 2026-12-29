use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object manages the health state of the host.
/// 
/// See also *HostCapability.ipmiSupported*.
#[derive(Clone)]
pub struct HostHealthStatusSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostHealthStatusSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Hardware System Event Log (SEL) information
    /// 
    /// ***Required privileges:*** Host.Config.Settings
    #[inline]
    pub fn fetch_system_event_log(&self) -> Result<Option<Vec<crate::types::structs::SystemEventInfo>>> {
        let bytes_opt = self.client.invoke_optional("", "HostHealthStatusSystem", &self.mo_id, "FetchSystemEventLog", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Clear the the IPMI System Event Log.
    /// 
    /// ***Required privileges:*** Host.Config.Settings
    #[inline]
    pub fn clear_system_event_log(&self) -> Result<()> {
        self.client.invoke_void("", "HostHealthStatusSystem", &self.mo_id, "ClearSystemEventLog", None)
    }
    /// Refresh the available runtime hardware health information.
    /// 
    /// ***Required privileges:*** System.Read
    #[inline]
    pub fn refresh_health_status_system(&self) -> Result<()> {
        self.client.invoke_void("", "HostHealthStatusSystem", &self.mo_id, "RefreshHealthStatusSystem", None)
    }
    /// Resets the state of the sensors of the IPMI subsystem.
    /// 
    /// On certain types
    /// of hardware IPMI sensor states latch onto unhealthy states and will stay
    /// in an unhealth state until the sensor state is reset. This method will
    /// explicitly reset the sensors state.
    /// 
    /// ***Required privileges:*** Host.Config.Settings
    #[inline]
    pub fn reset_system_health_info(&self) -> Result<()> {
        self.client.invoke_void("", "HostHealthStatusSystem", &self.mo_id, "ResetSystemHealthInfo", None)
    }
    #[inline]
    pub fn runtime(&self) -> Result<crate::types::structs::HealthSystemRuntime> {
        let pv_opt = self.client.fetch_property_raw("", "HostHealthStatusSystem", &self.mo_id, "runtime")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property runtime was empty".to_string()))?;
        let result: crate::types::structs::HealthSystemRuntime = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
}
