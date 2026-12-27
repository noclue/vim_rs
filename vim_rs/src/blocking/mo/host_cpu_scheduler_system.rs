use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object provides an interface
/// through which you can gather and configure the host CPU scheduler
/// policies that affect the performance of running virtual machines.
/// 
/// **Note**: This managed object is useful only on platforms where
/// resource management controls are available to optimize the running
/// of virtual machines.
#[derive(Clone)]
pub struct HostCpuSchedulerSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostCpuSchedulerSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Don't treat hyperthreads as schedulable resources the next time the CPU
    /// scheduler starts.
    /// 
    /// If successful, this operation will change the
    /// configured setting.
    /// 
    /// ***Required privileges:*** Host.Config.HyperThreading
    #[inline]
    pub fn disable_hyper_threading(&self) -> Result<()> {
        self.client.invoke_void("", "HostCpuSchedulerSystem", &self.mo_id, "DisableHyperThreading", None)
    }
    /// Treat hyperthreads as schedulable resources the next time the CPU
    /// scheduler starts.
    /// 
    /// If successful, this operation will set the
    /// *config*
    /// property to "true".
    /// 
    /// ***Required privileges:*** Host.Config.HyperThreading
    #[inline]
    pub fn enable_hyper_threading(&self) -> Result<()> {
        self.client.invoke_void("", "HostCpuSchedulerSystem", &self.mo_id, "EnableHyperThreading", None)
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
        let input = crate::mo::host_cpu_scheduler_system::SetCustomValueRequestType {key, value, };
        self.client.invoke_void("", "HostCpuSchedulerSystem", &self.mo_id, "setCustomValue", Some(&input))
    }
    /// List of custom field definitions that are valid for the object's type.
    /// 
    /// The fields are sorted by *CustomFieldDef.name*.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn available_field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostCpuSchedulerSystem", &self.mo_id, "availableField")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Information about the current CPU scheduler of the host.
    /// 
    /// Populates *HostCpuSchedulerInfo.policy* with the active *CPU Scheduling Policy*.
    /// 
    /// ***Since:*** vSphere API Release 8.0.3.0
    #[inline]
    pub fn cpu_scheduler_info(&self) -> Result<Option<crate::types::structs::HostCpuSchedulerInfo>> {
        let pv_opt = self.client.fetch_property_raw("", "HostCpuSchedulerSystem", &self.mo_id, "cpuSchedulerInfo")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// The hyperthread configuration for the CpuSchedulerSystem.
    /// 
    /// The
    /// existence of this data object type indicates if the CPU scheduler
    /// is capable of scheduling hyperthreads as resources.
    #[inline]
    pub fn hyperthread_info(&self) -> Result<Option<crate::types::structs::HostHyperThreadScheduleInfo>> {
        let pv_opt = self.client.fetch_property_raw("", "HostCpuSchedulerSystem", &self.mo_id, "hyperthreadInfo")?;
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
        let pv_opt = self.client.fetch_property_raw("", "HostCpuSchedulerSystem", &self.mo_id, "value")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
