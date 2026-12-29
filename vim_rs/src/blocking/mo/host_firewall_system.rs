use crate::blocking::Client;
use crate::core::client::Result;
/// The FirewallSystem managed object describes the firewall configuration
/// of the host.
/// 
/// The firewall should be configured first by setting the default policy and
/// then by making exceptions to the policy to get the desired openness.
#[derive(Clone)]
pub struct HostFirewallSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostFirewallSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Blocks the firewall ports belonging to the specified ruleset.
    /// 
    /// If the ruleset has a managed service with a policy of 'auto'
    /// and all other rulesets used by the service are blocked, stops
    /// the service.
    /// 
    /// ***Required privileges:*** Host.Config.NetService
    ///
    /// ## Parameters:
    ///
    /// ### id
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the ruleset ID is unknown.
    /// 
    /// ***HostConfigFault***: if an internal error happened when reconfigure the
    /// ruleset.
    #[inline]
    pub fn disable_ruleset(&self, id: &str) -> Result<()> {
        let input = crate::mo::host_firewall_system::DisableRulesetRequestType {id, };
        self.client.invoke_void("", "HostFirewallSystem", &self.mo_id, "DisableRuleset", Some(&input))
    }
    /// Opens the firewall ports belonging to the specified ruleset.
    /// 
    /// If the ruleset has a managed service with a policy of 'auto'
    /// that is not running, starts the service.
    /// 
    /// ***Required privileges:*** Host.Config.NetService
    ///
    /// ## Parameters:
    ///
    /// ### id
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the ruleset ID is unknown.
    /// 
    /// ***HostConfigFault***: if an internal error happened when reconfigure the
    /// ruleset.
    #[inline]
    pub fn enable_ruleset(&self, id: &str) -> Result<()> {
        let input = crate::mo::host_firewall_system::EnableRulesetRequestType {id, };
        self.client.invoke_void("", "HostFirewallSystem", &self.mo_id, "EnableRuleset", Some(&input))
    }
    /// Refresh the firewall information and settings to pick up any changes
    /// made directly on the host.
    /// 
    /// ***Required privileges:*** Host.Config.NetService
    #[inline]
    pub fn refresh_firewall(&self) -> Result<()> {
        self.client.invoke_void("", "HostFirewallSystem", &self.mo_id, "RefreshFirewall", None)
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
        let input = crate::mo::host_firewall_system::SetCustomValueRequestType {key, value, };
        self.client.invoke_void("", "HostFirewallSystem", &self.mo_id, "setCustomValue", Some(&input))
    }
    /// Updates the default firewall policy; unset fields are left unchanged.
    /// 
    /// ***Required privileges:*** Host.Config.NetService
    ///
    /// ## Parameters:
    ///
    /// ### default_policy
    /// -
    #[inline]
    pub fn update_default_policy(&self, default_policy: &crate::types::structs::HostFirewallDefaultPolicy) -> Result<()> {
        let input = crate::mo::host_firewall_system::UpdateDefaultPolicyRequestType {default_policy, };
        self.client.invoke_void("", "HostFirewallSystem", &self.mo_id, "UpdateDefaultPolicy", Some(&input))
    }
    /// Update the firewall ruleset specification.
    /// 
    /// ***Required privileges:*** Host.Config.NetService
    ///
    /// ## Parameters:
    ///
    /// ### id
    /// -
    ///
    /// ### spec
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the ruleset ID is unknown
    /// 
    /// ***HostConfigFault***: if the update of the ruleset failed.
    #[inline]
    pub fn update_ruleset(&self, id: &str, spec: &crate::types::structs::HostFirewallRulesetRulesetSpec) -> Result<()> {
        let input = crate::mo::host_firewall_system::UpdateRulesetRequestType {id, spec, };
        self.client.invoke_void("", "HostFirewallSystem", &self.mo_id, "UpdateRuleset", Some(&input))
    }
    /// List of custom field definitions that are valid for the object's type.
    /// 
    /// The fields are sorted by *CustomFieldDef.name*.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn available_field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostFirewallSystem", &self.mo_id, "availableField")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Firewall configuration.
    #[inline]
    pub fn firewall_info(&self) -> Result<Option<crate::types::structs::HostFirewallInfo>> {
        let pv_opt = self.client.fetch_property_raw("", "HostFirewallSystem", &self.mo_id, "firewallInfo")?;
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
        let pv_opt = self.client.fetch_property_raw("", "HostFirewallSystem", &self.mo_id, "value")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
