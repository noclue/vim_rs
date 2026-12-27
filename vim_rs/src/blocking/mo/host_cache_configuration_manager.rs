use crate::blocking::Client;
use crate::core::client::Result;
/// Deprecated as of vSphere API 9.0 with no direct replacement. Still,
/// you may consider using Memory Tiering APIs
/// *NVMe*.
/// 
/// Solid state drive Cache Configuration Manager.
/// 
/// This is a managed object which provides access to ESX performance tuning
/// features using solid state drive based cache.
#[derive(Clone)]
pub struct HostCacheConfigurationManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostCacheConfigurationManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Configure host cache/swap performance enhancement.
    /// 
    /// ***Required privileges:*** Host.Config.AdvancedConfig
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// Specification for solid state drive cache configuration.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to
    /// monitor the operation.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn configure_host_cache_task(&self, spec: &crate::types::structs::HostCacheConfigurationSpec) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_cache_configuration_manager::ConfigureHostCacheRequestType {spec, };
        let bytes = self.client.invoke("", "HostCacheConfigurationManager", &self.mo_id, "ConfigureHostCache_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// The swap performance configuration for the ESX host.
    /// 
    /// This includes
    /// configuration information for each datastore enabled for this purpose.
    /// 
    /// ***Required privileges:*** Host.Config.AdvancedConfig
    #[inline]
    pub fn cache_configuration_info(&self) -> Result<Option<Vec<crate::types::structs::HostCacheConfigurationInfo>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostCacheConfigurationManager", &self.mo_id, "cacheConfigurationInfo")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
