use crate::blocking::Client;
use crate::core::client::Result;
/// Managed object responsible for getting and setting host
/// power management policies.
#[derive(Clone)]
pub struct HostPowerSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostPowerSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Configure host power policy.
    /// 
    /// ***Required privileges:*** Host.Config.Power
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// A key from one of the policies in
    /// *PowerSystemCapability.availablePolicy*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if an invalid power policy key is provided.
    /// 
    /// ***HostConfigFault***: for any other failure.
    #[inline]
    pub fn configure_power_policy(&self, key: i32) -> Result<()> {
        let input = crate::mo::host_power_system::ConfigurePowerPolicyRequestType {key, };
        self.client.invoke_void("", "HostPowerSystem", &self.mo_id, "ConfigurePowerPolicy", Some(&input))
    }
    /// Power system capabilities object.
    /// 
    /// ***Required privileges:*** System.Read
    #[inline]
    pub fn capability(&self) -> Result<crate::types::structs::PowerSystemCapability> {
        let pv_opt = self.client.fetch_property_raw("", "HostPowerSystem", &self.mo_id, "capability")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property capability was empty".to_string()))?;
        let result: crate::types::structs::PowerSystemCapability = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Power system state info object.
    /// 
    /// ***Required privileges:*** System.Read
    #[inline]
    pub fn info(&self) -> Result<crate::types::structs::PowerSystemInfo> {
        let pv_opt = self.client.fetch_property_raw("", "HostPowerSystem", &self.mo_id, "info")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property info was empty".to_string()))?;
        let result: crate::types::structs::PowerSystemInfo = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
}
