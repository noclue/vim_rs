use crate::blocking::Client;
use crate::core::client::Result;
/// The VFlash Manager object is used to configure vFlash resource
/// and vFlash cache on the ESX host.
#[derive(Clone)]
pub struct HostVFlashManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostVFlashManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Configure vFlash cache on the host.
    /// 
    /// ***Required privileges:*** Host.Config.AdvancedConfig
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// Specification for host cache configuration.
    ///
    /// ## Errors:
    ///
    /// ***HostConfigFault***: If the swap cache cannot be configured on the host.
    /// 
    /// ***InaccessibleVFlashSource***: vFlash resource is not accessible.
    /// 
    /// ***ResourceInUse***: The contained VFFS volume is being used.
    #[inline]
    pub fn host_config_v_flash_cache(&self, spec: &crate::types::structs::HostVFlashManagerVFlashCacheConfigSpec) -> Result<()> {
        let input = crate::mo::host_v_flash_manager::HostConfigVFlashCacheRequestType {spec, };
        self.client.invoke_void("", "HostVFlashManager", &self.mo_id, "HostConfigVFlashCache", Some(&input))
    }
    /// Configure vFlash resource on the host by attaching to a backend VFFS volume.
    /// 
    /// ***Required privileges:*** Host.Config.Storage
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// the vFlash resource specification.
    ///
    /// ## Errors:
    ///
    /// ***HostConfigFault***: If vFlash resource cannot be configured on the host
    /// 
    /// ***ResourceInUse***: The contained VFFS volume is being used.
    #[inline]
    pub fn host_configure_v_flash_resource(&self, spec: &crate::types::structs::HostVFlashManagerVFlashResourceConfigSpec) -> Result<()> {
        let input = crate::mo::host_v_flash_manager::HostConfigureVFlashResourceRequestType {spec, };
        self.client.invoke_void("", "HostVFlashManager", &self.mo_id, "HostConfigureVFlashResource", Some(&input))
    }
    /// Configure vFlash resource on a list of SSD disks.
    /// 
    /// If the host does not have
    /// a VFFS volume, host will format the volume first and then extend the volume
    /// on the rest of the SSDs; otherwise host will extend the existing VFFS volume
    /// on the passed SSDs. Finally host will configure the vFlash resource on the
    /// VFFS volume.
    /// 
    /// It will return *HostVFlashResourceConfigurationResult*
    /// describing success or failure associated with each device.
    /// 
    /// ***Required privileges:*** Host.Config.Storage
    ///
    /// ## Parameters:
    ///
    /// ### device_path
    /// An array of device path names that identify disks.
    /// See *ScsiDisk*.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor the
    /// operation. The *info.result* property in the
    /// *Task* contains *HostVFlashResourceConfigurationResult*
    /// describing success or failure associated with each device.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***HostConfigFault***: if batch operation fails on the host.
    /// Because the returned VFlashResourceConfigurationResult contains the configuration
    /// success or fault for each device, as of vSphere API 5.x, we won't throw fault when
    /// batch operation fails.
    #[inline]
    pub fn configure_v_flash_resource_ex_task(&self, device_path: Option<&[String]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_v_flash_manager::ConfigureVFlashResourceExRequestType {device_path, };
        let bytes = self.client.invoke("", "HostVFlashManager", &self.mo_id, "ConfigureVFlashResourceEx_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Retrieve the default supported configuration for a given vFlash module
    /// 
    /// ***Required privileges:*** Host.Config.AdvancedConfig
    ///
    /// ## Parameters:
    ///
    /// ### v_flash_module
    /// Name of the vFlash module
    ///
    /// ## Returns:
    ///
    /// The supported default vFlash cache configuration
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If vFlash resource is not configured or the contained VFFS volume
    /// cannot be found on the host.
    /// 
    /// ***HostConfigFault***: If the default vFlash module configuration option cannot be
    /// retrieved.
    #[inline]
    pub fn host_get_v_flash_module_default_config(&self, v_flash_module: &str) -> Result<crate::types::structs::VirtualDiskVFlashCacheConfigInfo> {
        let input = crate::mo::host_v_flash_manager::HostGetVFlashModuleDefaultConfigRequestType {v_flash_module, };
        let bytes = self.client.invoke("", "HostVFlashManager", &self.mo_id, "HostGetVFlashModuleDefaultConfig", Some(&input))?;
        let result: crate::types::structs::VirtualDiskVFlashCacheConfigInfo = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Remove vFlash resource on the host by destroying the contained VFFS volume.
    /// 
    /// ***Required privileges:*** Host.Config.Storage
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If vFlash resource is not configured or the contained VFFS volume
    /// cannot be found on the host.
    /// 
    /// ***HostConfigFault***: If vFlash resource or the contained VFFS volume cannot
    /// be removed from the host.
    /// 
    /// ***ResourceInUse***: The contained VFFS volume is being used.
    #[inline]
    pub fn host_remove_v_flash_resource(&self) -> Result<()> {
        self.client.invoke_void("", "HostVFlashManager", &self.mo_id, "HostRemoveVFlashResource", None)
    }
    /// Host vFlash configuration information.
    #[inline]
    pub fn v_flash_config_info(&self) -> Result<Option<crate::types::structs::HostVFlashManagerVFlashConfigInfo>> {
        let pv_opt = self.client.fetch_property_raw("", "HostVFlashManager", &self.mo_id, "vFlashConfigInfo")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
