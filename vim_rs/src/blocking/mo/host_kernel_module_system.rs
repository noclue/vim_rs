use crate::blocking::Client;
use crate::core::client::Result;
/// The KernelModuleSystem managed object controls the configuration
/// of kernel modules on the host.
#[derive(Clone)]
pub struct HostKernelModuleSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostKernelModuleSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Query the options configured to be passed to the kernel module when loaded.
    /// 
    /// Note that this is not necessarily the option string currently in use by
    /// the kernel module.
    /// 
    /// ***Required privileges:*** Host.Config.Settings
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// Module name.
    ///
    /// ## Returns:
    ///
    /// Option string to be passed to the kernel module at load time.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the kernel module does not exist on the host.
    #[inline]
    pub fn query_configured_module_option_string(&self, name: &str) -> Result<String> {
        let input = crate::mo::host_kernel_module_system::QueryConfiguredModuleOptionStringRequestType {name, };
        let bytes = self.client.invoke("", "HostKernelModuleSystem", &self.mo_id, "QueryConfiguredModuleOptionString", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Query the set of modules on the host.
    /// 
    /// ***Required privileges:*** Host.Config.Settings
    #[inline]
    pub fn query_modules(&self) -> Result<Option<Vec<crate::types::structs::KernelModuleInfo>>> {
        let bytes_opt = self.client.invoke_optional("", "HostKernelModuleSystem", &self.mo_id, "QueryModules", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Specifies the options to be passed to the kernel module when loaded.
    /// 
    /// ***Required privileges:*** Host.Config.Settings
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// Module name.
    ///
    /// ### options
    /// Option string to be passed to the kernel module at
    /// load time.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the kernel module does not exist on the host.
    #[inline]
    pub fn update_module_option_string(&self, name: &str, options: &str) -> Result<()> {
        let input = crate::mo::host_kernel_module_system::UpdateModuleOptionStringRequestType {name, options, };
        self.client.invoke_void("", "HostKernelModuleSystem", &self.mo_id, "UpdateModuleOptionString", Some(&input))
    }
}
