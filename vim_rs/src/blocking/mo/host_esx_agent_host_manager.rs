use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object type is used to configure agent virtual machine resource
/// configuration, such as what network and datastore to use for agent virtual
/// machines.
#[derive(Clone)]
pub struct HostEsxAgentHostManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostEsxAgentHostManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Update the host's ESX agent configuration.
    /// 
    /// The entire configuration must be set each time since all values are
    /// overwritten. E.g. a field set to null clears the value on the host.
    /// 
    /// ***Required privileges:*** Host.Config.Settings
    ///
    /// ## Parameters:
    ///
    /// ### config_info
    /// configuration of agent virtual machine resources
    ///
    /// ## Errors:
    ///
    /// ***HostConfigFault***: if an error occurs.
    #[inline]
    pub fn esx_agent_host_manager_update_config(&self, config_info: &crate::types::structs::HostEsxAgentHostManagerConfigInfo) -> Result<()> {
        let input = crate::mo::host_esx_agent_host_manager::EsxAgentHostManagerUpdateConfigRequestType {config_info, };
        self.client.invoke_void("", "HostEsxAgentHostManager", &self.mo_id, "EsxAgentHostManagerUpdateConfig", Some(&input))
    }
    /// Configuration of agent virtual machine resources
    /// 
    /// ***Required privileges:*** Host.Config.Settings
    #[inline]
    pub fn config_info(&self) -> Result<crate::types::structs::HostEsxAgentHostManagerConfigInfo> {
        let pv_opt = self.client.fetch_property_raw("", "HostEsxAgentHostManager", &self.mo_id, "configInfo")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property configInfo was empty".to_string()))?;
        let result: crate::types::structs::HostEsxAgentHostManagerConfigInfo = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
}
