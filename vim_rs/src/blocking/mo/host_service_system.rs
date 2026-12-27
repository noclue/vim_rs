use crate::blocking::Client;
use crate::core::client::Result;
/// The *HostServiceSystem* managed object describes the configuration
/// of host services.
/// 
/// This managed object operates in conjunction
/// with the *HostFirewallSystem*
/// managed object.
#[derive(Clone)]
pub struct HostServiceSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostServiceSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Refresh the service information and settings to pick up any changes
    /// made directly on the host.
    /// 
    /// ***Required privileges:*** Host.Config.NetService
    #[inline]
    pub fn refresh_services(&self) -> Result<()> {
        self.client.invoke_void("", "HostServiceSystem", &self.mo_id, "RefreshServices", None)
    }
    /// Restarts the service.
    /// 
    /// ***Required privileges:*** Host.Config.NetService
    ///
    /// ## Parameters:
    ///
    /// ### id
    /// Service identifier
    /// (*HostServiceSystem.serviceInfo*.*HostServiceInfo.service*.*HostService.key*).
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the service ID is unknown.
    /// 
    /// ***InvalidState***: if the service is not running.
    /// Only hosts with ESX/ESXi 4.1 or earlier software use this fault.
    /// Hosts running later versions of ESXi do not throw a fault in this case.
    /// 
    /// ***HostConfigFault***: for all other failures.
    #[inline]
    pub fn restart_service(&self, id: &str) -> Result<()> {
        let input = crate::mo::host_service_system::RestartServiceRequestType {id, };
        self.client.invoke_void("", "HostServiceSystem", &self.mo_id, "RestartService", Some(&input))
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
        let input = crate::mo::host_service_system::SetCustomValueRequestType {key, value, };
        self.client.invoke_void("", "HostServiceSystem", &self.mo_id, "setCustomValue", Some(&input))
    }
    /// Starts the service.
    /// 
    /// ***Required privileges:*** Host.Config.NetService
    ///
    /// ## Parameters:
    ///
    /// ### id
    /// Service identifier
    /// (*HostServiceSystem.serviceInfo*.*HostServiceInfo.service*.*HostService.key*).
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the service ID is unknown.
    /// 
    /// ***InvalidState***: if the service is already running.
    /// Only hosts with ESX/ESXi 4.1 or earlier software use this fault.
    /// Hosts running later versions of ESXi do not throw a fault in this case.
    /// 
    /// ***HostConfigFault***: for all other failures.
    #[inline]
    pub fn start_service(&self, id: &str) -> Result<()> {
        let input = crate::mo::host_service_system::StartServiceRequestType {id, };
        self.client.invoke_void("", "HostServiceSystem", &self.mo_id, "StartService", Some(&input))
    }
    /// Stops the service.
    /// 
    /// ***Required privileges:*** Host.Config.NetService
    ///
    /// ## Parameters:
    ///
    /// ### id
    /// Service identifier
    /// (*HostServiceSystem.serviceInfo*.*HostServiceInfo.service*.*HostService.key*).
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the service ID is unknown.
    /// 
    /// ***InvalidState***: if the service is not running.
    /// Only hosts with ESX/ESXi 4.1 or earlier software use this fault.
    /// Hosts running later versions of ESXi do not throw a fault in this case.
    /// 
    /// ***HostConfigFault***: for all other failures.
    #[inline]
    pub fn stop_service(&self, id: &str) -> Result<()> {
        let input = crate::mo::host_service_system::StopServiceRequestType {id, };
        self.client.invoke_void("", "HostServiceSystem", &self.mo_id, "StopService", Some(&input))
    }
    /// Uninstalls the service.
    /// 
    /// If the service is running, it is
    /// stopped before being uninstalled.
    /// 
    /// ***Required privileges:*** Host.Config.NetService
    ///
    /// ## Parameters:
    ///
    /// ### id
    /// Service identifier
    /// (*HostServiceSystem.serviceInfo*.*HostServiceInfo.service*.*HostService.key*).
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the service ID is unknown.
    /// 
    /// ***InvalidArgument***: if the service is a required service.
    /// 
    /// ***NotSupported***: if the service doesn't support uninstallation.
    /// 
    /// ***HostConfigFault***: for all other failures.
    #[inline]
    pub fn uninstall_service(&self, id: &str) -> Result<()> {
        let input = crate::mo::host_service_system::UninstallServiceRequestType {id, };
        self.client.invoke_void("", "HostServiceSystem", &self.mo_id, "UninstallService", Some(&input))
    }
    /// Updates the activation policy of the service.
    /// 
    /// ***Required privileges:*** Host.Config.NetService
    ///
    /// ## Parameters:
    ///
    /// ### id
    /// Service identifier
    /// (*HostServiceSystem.serviceInfo*.*HostServiceInfo.service*.*HostService.key*).
    ///
    /// ### policy
    /// Specifies the condition for service activation.
    /// Use one of the *HostServicePolicy_enum* values.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the service ID is unknown.
    /// 
    /// ***InvalidArgument***: if the service ID represents a required service,
    /// or if the specified policy is undefined.
    /// 
    /// ***HostConfigFault***: for all other failures.
    #[inline]
    pub fn update_service_policy(&self, id: &str, policy: &str) -> Result<()> {
        let input = crate::mo::host_service_system::UpdateServicePolicyRequestType {id, policy, };
        self.client.invoke_void("", "HostServiceSystem", &self.mo_id, "UpdateServicePolicy", Some(&input))
    }
    /// List of custom field definitions that are valid for the object's type.
    /// 
    /// The fields are sorted by *CustomFieldDef.name*.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn available_field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostServiceSystem", &self.mo_id, "availableField")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Service configuration.
    #[inline]
    pub fn service_info(&self) -> Result<crate::types::structs::HostServiceInfo> {
        let pv_opt = self.client.fetch_property_raw("", "HostServiceSystem", &self.mo_id, "serviceInfo")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property serviceInfo was empty".to_string()))?;
        let result: crate::types::structs::HostServiceInfo = crate::core::client::extract_property(pv)?;
        Ok(result)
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
        let pv_opt = self.client.fetch_property_raw("", "HostServiceSystem", &self.mo_id, "value")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
