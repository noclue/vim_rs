use crate::blocking::Client;
use crate::core::client::Result;
/// The AutoStartManager allows clients to invoke and set up the auto-start/auto-stop
/// order of virtual machines on a single host.
/// 
/// Virtual machines configured to use
/// auto-start are automatically started or stopped when the host is started or shut
/// down. The AutoStartManager is available when clients connect directly to a host,
/// such as an ESX Server machine or through VirtualCenter.
#[derive(Clone)]
pub struct HostAutoStartManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostAutoStartManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Powers-off virtual machines according to the current AutoStart configuration.
    /// 
    /// See the description of the (@link vim.host.AutoStartManager.AutoPowerInfo)
    /// data object type for more information on Auto power-off behavior.
    /// 
    /// ***Required privileges:*** Host.Config.AutoStart
    #[inline]
    pub fn auto_start_power_off(&self) -> Result<()> {
        self.client.invoke_void("", "HostAutoStartManager", &self.mo_id, "AutoStartPowerOff", None)
    }
    /// Powers-on virtual machines according to the current AutoStart configuration.
    /// 
    /// See the description of the (@link vim.host.AutoStartManager.AutoPowerInfo)
    /// data object type for more information on Auto power-on behavior.
    /// 
    /// ***Required privileges:*** Host.Config.AutoStart
    #[inline]
    pub fn auto_start_power_on(&self) -> Result<()> {
        self.client.invoke_void("", "HostAutoStartManager", &self.mo_id, "AutoStartPowerOn", None)
    }
    /// Changes the power-on or power-off sequence and system defaults.
    /// 
    /// The specification
    /// is an incremental change to the current configuration.
    /// 
    /// If systemDefaults are included, only values that are specified in the
    /// specification are changed.
    /// 
    /// For the spec.powerInfo array, each element is interpreted as an incremental
    /// change and the changes are processed sequentially. It is not an error to remove a
    /// non-existing virtual machine. If both startAction and stopAction are set to
    /// none, then the virtual machine is removed from the configuration.
    /// 
    /// A virtual machine's position in the order can be changed either by assigning the
    /// virtual machine a different position in the order or removing the machine from
    /// the order. When a virtual machine's position changes, all other virtual machines'
    /// positions may be affected as they move to new positions relative to each other.
    /// 
    /// ***Required privileges:*** Host.Config.AutoStart
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// List of changes to defaults and auto-start/auto-stop order.
    #[inline]
    pub fn reconfigure_autostart(&self, spec: &crate::types::structs::HostAutoStartManagerConfig) -> Result<()> {
        let input = crate::mo::host_auto_start_manager::ReconfigureAutostartRequestType {spec, };
        self.client.invoke_void("", "HostAutoStartManager", &self.mo_id, "ReconfigureAutostart", Some(&input))
    }
    #[inline]
    pub fn config(&self) -> Result<crate::types::structs::HostAutoStartManagerConfig> {
        let pv_opt = self.client.fetch_property_raw("", "HostAutoStartManager", &self.mo_id, "config")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property config was empty".to_string()))?;
        let result: crate::types::structs::HostAutoStartManagerConfig = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
}
