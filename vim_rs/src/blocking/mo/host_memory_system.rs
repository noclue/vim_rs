use crate::blocking::Client;
use crate::core::client::Result;
/// The MemoryManagerSystem managed object provides an interface through which
/// the host memory management policies that affect the performance of running
/// virtual machines can be gathered and configured.
#[derive(Clone)]
pub struct HostMemorySystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostMemorySystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Sets the configured service console memory reservation.
    /// 
    /// This change
    /// affects only the serviceConsoleReservedCfg property. The
    /// configuration change
    /// propagates to the other properties after the next boot.
    /// 
    /// ***Required privileges:*** Host.Config.Memory
    ///
    /// ## Parameters:
    ///
    /// ### cfg_bytes
    /// -
    #[inline]
    pub fn reconfigure_service_console_reservation(&self, cfg_bytes: i64) -> Result<()> {
        let input = crate::mo::host_memory_system::ReconfigureServiceConsoleReservationRequestType {cfg_bytes, };
        self.client.invoke_void("", "HostMemorySystem", &self.mo_id, "ReconfigureServiceConsoleReservation", Some(&input))
    }
    /// Updates the virtual machine reservation information.
    /// 
    /// ***Required privileges:*** Host.Config.Memory
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// -
    #[inline]
    pub fn reconfigure_virtual_machine_reservation(&self, spec: &crate::types::structs::VirtualMachineMemoryReservationSpec) -> Result<()> {
        let input = crate::mo::host_memory_system::ReconfigureVirtualMachineReservationRequestType {spec, };
        self.client.invoke_void("", "HostMemorySystem", &self.mo_id, "ReconfigureVirtualMachineReservation", Some(&input))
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
        let input = crate::mo::host_memory_system::SetCustomValueRequestType {key, value, };
        self.client.invoke_void("", "HostMemorySystem", &self.mo_id, "setCustomValue", Some(&input))
    }
    /// List of custom field definitions that are valid for the object's type.
    /// 
    /// The fields are sorted by *CustomFieldDef.name*.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn available_field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostMemorySystem", &self.mo_id, "availableField")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Service console reservation information for the memory manager.
    /// 
    /// The
    /// existence of this data object indicates if the service console memory
    /// reservation must be configured for this host.
    #[inline]
    pub fn console_reservation_info(&self) -> Result<Option<crate::types::structs::ServiceConsoleReservationInfo>> {
        let pv_opt = self.client.fetch_property_raw("", "HostMemorySystem", &self.mo_id, "consoleReservationInfo")?;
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
        let pv_opt = self.client.fetch_property_raw("", "HostMemorySystem", &self.mo_id, "value")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Virtual machine reservation information for the memory manager.
    /// 
    /// The
    /// existence of this data object indicates if the virtual machine memory
    /// reservation must be configured for this host.
    #[inline]
    pub fn virtual_machine_reservation_info(&self) -> Result<Option<crate::types::structs::VirtualMachineMemoryReservationInfo>> {
        let pv_opt = self.client.fetch_property_raw("", "HostMemorySystem", &self.mo_id, "virtualMachineReservationInfo")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
