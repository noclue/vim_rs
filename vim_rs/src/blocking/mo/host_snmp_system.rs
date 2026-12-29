use crate::blocking::Client;
use crate::core::client::Result;
/// Provision the SNMP Version 1,2c agent.
/// 
/// This object is accessed through the
/// *HostConfigManager* object.
#[derive(Clone)]
pub struct HostSnmpSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostSnmpSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// ***Required privileges:*** Global.Settings
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// -
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn reconfigure_snmp_agent(&self, spec: &crate::types::structs::HostSnmpConfigSpec) -> Result<()> {
        let input = crate::mo::host_snmp_system::ReconfigureSnmpAgentRequestType {spec, };
        self.client.invoke_void("", "HostSnmpSystem", &self.mo_id, "ReconfigureSnmpAgent", Some(&input))
    }
    /// ***Required privileges:*** Global.Settings
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn send_test_notification(&self) -> Result<()> {
        self.client.invoke_void("", "HostSnmpSystem", &self.mo_id, "SendTestNotification", None)
    }
    /// ***Required privileges:*** Global.Settings
    #[inline]
    pub fn configuration(&self) -> Result<crate::types::structs::HostSnmpConfigSpec> {
        let pv_opt = self.client.fetch_property_raw("", "HostSnmpSystem", &self.mo_id, "configuration")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property configuration was empty".to_string()))?;
        let result: crate::types::structs::HostSnmpConfigSpec = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// ***Required privileges:*** Global.Settings
    #[inline]
    pub fn limits(&self) -> Result<crate::types::structs::HostSnmpSystemAgentLimits> {
        let pv_opt = self.client.fetch_property_raw("", "HostSnmpSystem", &self.mo_id, "limits")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property limits was empty".to_string()))?;
        let result: crate::types::structs::HostSnmpSystemAgentLimits = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
}
