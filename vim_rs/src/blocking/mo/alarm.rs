use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object type defines an alarm that is triggered and
/// an action that occurs due to the triggered alarm when certain conditions
/// are met on a specific *ManagedEntity* object.
#[derive(Clone)]
pub struct Alarm {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl Alarm {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Reconfigures the alarm properties.
    /// 
    /// This operation requires access
    /// privileges on the entity with which the alarm is associated.
    /// 
    /// In addition to the Alarm.Edit privilege, may also require the
    /// Global.ScriptAction if a RunScriptAction action is specified in
    /// the AlarmSpec.
    /// 
    /// ***Required privileges:*** Alarm.Edit
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// The new specification for the alarm.
    ///
    /// ## Errors:
    ///
    /// ***InvalidName***: if the alarm name is empty or too long.
    /// 
    /// ***DuplicateName***: if an alarm with the name already exists.
    /// 
    /// ***InvalidArgument***: if the specification is invalid.
    #[inline]
    pub fn reconfigure_alarm(&self, spec: &dyn crate::types::traits::AlarmSpecTrait) -> Result<()> {
        let input = crate::mo::alarm::ReconfigureAlarmRequestType {spec, };
        self.client.invoke_void("", "Alarm", &self.mo_id, "ReconfigureAlarm", Some(&input))
    }
    /// Removes the alarm.
    /// 
    /// ***Required privileges:*** Alarm.Delete
    #[inline]
    pub fn remove_alarm(&self) -> Result<()> {
        self.client.invoke_void("", "Alarm", &self.mo_id, "RemoveAlarm", None)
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
        let input = crate::mo::alarm::SetCustomValueRequestType {key, value, };
        self.client.invoke_void("", "Alarm", &self.mo_id, "setCustomValue", Some(&input))
    }
    /// List of custom field definitions that are valid for the object's type.
    /// 
    /// The fields are sorted by *CustomFieldDef.name*.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn available_field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "Alarm", &self.mo_id, "availableField")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Information about this alarm.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn info(&self) -> Result<crate::types::structs::AlarmInfo> {
        let pv_opt = self.client.fetch_property_raw("", "Alarm", &self.mo_id, "info")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property info was empty".to_string()))?;
        let result: crate::types::structs::AlarmInfo = crate::core::client::extract_property(pv)?;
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
        let pv_opt = self.client.fetch_property_raw("", "Alarm", &self.mo_id, "value")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
