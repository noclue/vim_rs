use std::sync::Arc;
use crate::core::client::{VimClient, Result};
/// The FirewallSystem managed object describes the firewall configuration
/// of the host.
/// 
/// The firewall should be configured first by setting the default policy and
/// then by making exceptions to the policy to get the desired openness.
#[derive(Clone)]
pub struct HostFirewallSystem {
    client: Arc<dyn VimClient>,
    pub(crate) mo_id: String,
}
impl HostFirewallSystem {
    pub fn new(client: Arc<dyn VimClient>, mo_id: &str) -> Self {
        Self {
            client,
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
    pub async fn disable_ruleset(&self, id: &str) -> Result<()> {
        let input = DisableRulesetRequestType {id, };
        self.client.invoke_void("", "HostFirewallSystem", &self.mo_id, "DisableRuleset", Some(&input)).await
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
    pub async fn enable_ruleset(&self, id: &str) -> Result<()> {
        let input = EnableRulesetRequestType {id, };
        self.client.invoke_void("", "HostFirewallSystem", &self.mo_id, "EnableRuleset", Some(&input)).await
    }
    /// Refresh the firewall information and settings to pick up any changes
    /// made directly on the host.
    /// 
    /// ***Required privileges:*** Host.Config.NetService
    pub async fn refresh_firewall(&self) -> Result<()> {
        self.client.invoke_void("", "HostFirewallSystem", &self.mo_id, "RefreshFirewall", None).await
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
    pub async fn set_custom_value(&self, key: &str, value: &str) -> Result<()> {
        let input = SetCustomValueRequestType {key, value, };
        self.client.invoke_void("", "HostFirewallSystem", &self.mo_id, "setCustomValue", Some(&input)).await
    }
    /// Updates the default firewall policy; unset fields are left unchanged.
    /// 
    /// ***Required privileges:*** Host.Config.NetService
    ///
    /// ## Parameters:
    ///
    /// ### default_policy
    /// -
    pub async fn update_default_policy(&self, default_policy: &crate::types::structs::HostFirewallDefaultPolicy) -> Result<()> {
        let input = UpdateDefaultPolicyRequestType {default_policy, };
        self.client.invoke_void("", "HostFirewallSystem", &self.mo_id, "UpdateDefaultPolicy", Some(&input)).await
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
    pub async fn update_ruleset(&self, id: &str, spec: &crate::types::structs::HostFirewallRulesetRulesetSpec) -> Result<()> {
        let input = UpdateRulesetRequestType {id, spec, };
        self.client.invoke_void("", "HostFirewallSystem", &self.mo_id, "UpdateRuleset", Some(&input)).await
    }
    /// List of custom field definitions that are valid for the object's type.
    /// 
    /// The fields are sorted by *CustomFieldDef.name*.
    /// 
    /// ***Required privileges:*** System.View
    pub async fn available_field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostFirewallSystem", &self.mo_id, "availableField").await?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Firewall configuration.
    pub async fn firewall_info(&self) -> Result<Option<crate::types::structs::HostFirewallInfo>> {
        let pv_opt = self.client.fetch_property_raw("", "HostFirewallSystem", &self.mo_id, "firewallInfo").await?;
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
    pub async fn value(&self) -> Result<Option<Vec<Box<dyn crate::types::traits::CustomFieldValueTrait>>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostFirewallSystem", &self.mo_id, "value").await?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
pub(crate) struct DisableRulesetRequestType<'a> {
    pub(crate) id: &'a str,
}

impl<'a> miniserde::Serialize for DisableRulesetRequestType<'a> {
    fn begin(&self) -> miniserde::ser::Fragment<'_> {
        miniserde::ser::Fragment::Map(Box::new(DisableRulesetRequestTypeSer { data: self, seq: 0 }))
    }
}

struct DisableRulesetRequestTypeSer<'b, 'a> {
    data: &'b DisableRulesetRequestType<'a>,
    seq: usize,
}

impl<'b, 'a> miniserde::ser::Map for DisableRulesetRequestTypeSer<'b, 'a> {
    fn next(&mut self) -> Option<(std::borrow::Cow<'_, str>, &dyn miniserde::Serialize)> {
        let seq = self.seq;
        self.seq += 1;
        match seq {
            0 => return Some((std::borrow::Cow::Borrowed("_typeName"), &"DisableRulesetRequestType")),
            1 => return Some((std::borrow::Cow::Borrowed("id"), &self.data.id as &dyn miniserde::Serialize)),
            _ => return None,
        }
    }
}
pub(crate) struct EnableRulesetRequestType<'a> {
    pub(crate) id: &'a str,
}

impl<'a> miniserde::Serialize for EnableRulesetRequestType<'a> {
    fn begin(&self) -> miniserde::ser::Fragment<'_> {
        miniserde::ser::Fragment::Map(Box::new(EnableRulesetRequestTypeSer { data: self, seq: 0 }))
    }
}

struct EnableRulesetRequestTypeSer<'b, 'a> {
    data: &'b EnableRulesetRequestType<'a>,
    seq: usize,
}

impl<'b, 'a> miniserde::ser::Map for EnableRulesetRequestTypeSer<'b, 'a> {
    fn next(&mut self) -> Option<(std::borrow::Cow<'_, str>, &dyn miniserde::Serialize)> {
        let seq = self.seq;
        self.seq += 1;
        match seq {
            0 => return Some((std::borrow::Cow::Borrowed("_typeName"), &"EnableRulesetRequestType")),
            1 => return Some((std::borrow::Cow::Borrowed("id"), &self.data.id as &dyn miniserde::Serialize)),
            _ => return None,
        }
    }
}
pub(crate) struct SetCustomValueRequestType<'a> {
    pub(crate) key: &'a str,
    pub(crate) value: &'a str,
}

impl<'a> miniserde::Serialize for SetCustomValueRequestType<'a> {
    fn begin(&self) -> miniserde::ser::Fragment<'_> {
        miniserde::ser::Fragment::Map(Box::new(SetCustomValueRequestTypeSer { data: self, seq: 0 }))
    }
}

struct SetCustomValueRequestTypeSer<'b, 'a> {
    data: &'b SetCustomValueRequestType<'a>,
    seq: usize,
}

impl<'b, 'a> miniserde::ser::Map for SetCustomValueRequestTypeSer<'b, 'a> {
    fn next(&mut self) -> Option<(std::borrow::Cow<'_, str>, &dyn miniserde::Serialize)> {
        let seq = self.seq;
        self.seq += 1;
        match seq {
            0 => return Some((std::borrow::Cow::Borrowed("_typeName"), &"setCustomValueRequestType")),
            1 => return Some((std::borrow::Cow::Borrowed("key"), &self.data.key as &dyn miniserde::Serialize)),
            2 => return Some((std::borrow::Cow::Borrowed("value"), &self.data.value as &dyn miniserde::Serialize)),
            _ => return None,
        }
    }
}
pub(crate) struct UpdateDefaultPolicyRequestType<'a> {
    pub(crate) default_policy: &'a crate::types::structs::HostFirewallDefaultPolicy,
}

impl<'a> miniserde::Serialize for UpdateDefaultPolicyRequestType<'a> {
    fn begin(&self) -> miniserde::ser::Fragment<'_> {
        miniserde::ser::Fragment::Map(Box::new(UpdateDefaultPolicyRequestTypeSer { data: self, seq: 0 }))
    }
}

struct UpdateDefaultPolicyRequestTypeSer<'b, 'a> {
    data: &'b UpdateDefaultPolicyRequestType<'a>,
    seq: usize,
}

impl<'b, 'a> miniserde::ser::Map for UpdateDefaultPolicyRequestTypeSer<'b, 'a> {
    fn next(&mut self) -> Option<(std::borrow::Cow<'_, str>, &dyn miniserde::Serialize)> {
        let seq = self.seq;
        self.seq += 1;
        match seq {
            0 => return Some((std::borrow::Cow::Borrowed("_typeName"), &"UpdateDefaultPolicyRequestType")),
            1 => return Some((std::borrow::Cow::Borrowed("defaultPolicy"), &self.data.default_policy as &dyn miniserde::Serialize)),
            _ => return None,
        }
    }
}
pub(crate) struct UpdateRulesetRequestType<'a> {
    pub(crate) id: &'a str,
    pub(crate) spec: &'a crate::types::structs::HostFirewallRulesetRulesetSpec,
}

impl<'a> miniserde::Serialize for UpdateRulesetRequestType<'a> {
    fn begin(&self) -> miniserde::ser::Fragment<'_> {
        miniserde::ser::Fragment::Map(Box::new(UpdateRulesetRequestTypeSer { data: self, seq: 0 }))
    }
}

struct UpdateRulesetRequestTypeSer<'b, 'a> {
    data: &'b UpdateRulesetRequestType<'a>,
    seq: usize,
}

impl<'b, 'a> miniserde::ser::Map for UpdateRulesetRequestTypeSer<'b, 'a> {
    fn next(&mut self) -> Option<(std::borrow::Cow<'_, str>, &dyn miniserde::Serialize)> {
        let seq = self.seq;
        self.seq += 1;
        match seq {
            0 => return Some((std::borrow::Cow::Borrowed("_typeName"), &"UpdateRulesetRequestType")),
            1 => return Some((std::borrow::Cow::Borrowed("id"), &self.data.id as &dyn miniserde::Serialize)),
            2 => return Some((std::borrow::Cow::Borrowed("spec"), &self.data.spec as &dyn miniserde::Serialize)),
            _ => return None,
        }
    }
}
