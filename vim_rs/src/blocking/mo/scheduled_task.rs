use crate::blocking::Client;
use crate::core::client::Result;
/// The scheduled task object.
#[derive(Clone)]
pub struct ScheduledTask {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl ScheduledTask {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Reconfigures the scheduled task properties.
    /// 
    /// ***Required privileges:*** ScheduledTask.Edit
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// The new specification for the scheduled task.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: if the scheduled task is running.
    /// 
    /// ***InvalidName***: if the scheduled task name is empty or too long.
    /// 
    /// ***DuplicateName***: if a scheduled task with the name already exists.
    /// 
    /// ***InvalidArgument***: if the specification is invalid.
    #[inline]
    pub fn reconfigure_scheduled_task(&self, spec: &dyn crate::types::traits::ScheduledTaskSpecTrait) -> Result<()> {
        let input = crate::mo::scheduled_task::ReconfigureScheduledTaskRequestType {spec, };
        self.client.invoke_void("", "ScheduledTask", &self.mo_id, "ReconfigureScheduledTask", Some(&input))
    }
    /// Removes the scheduled task.
    /// 
    /// ***Required privileges:*** ScheduledTask.Delete
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: if the scheduled task is running.
    #[inline]
    pub fn remove_scheduled_task(&self) -> Result<()> {
        self.client.invoke_void("", "ScheduledTask", &self.mo_id, "RemoveScheduledTask", None)
    }
    /// Runs the scheduled task immediately.
    /// 
    /// The schedule for future runs remains in effect.
    /// 
    /// ***Required privileges:*** ScheduledTask.Run
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: if the scheduled task is running already.
    #[inline]
    pub fn run_scheduled_task(&self) -> Result<()> {
        self.client.invoke_void("", "ScheduledTask", &self.mo_id, "RunScheduledTask", None)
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
        let input = crate::mo::scheduled_task::SetCustomValueRequestType {key, value, };
        self.client.invoke_void("", "ScheduledTask", &self.mo_id, "setCustomValue", Some(&input))
    }
    /// List of custom field definitions that are valid for the object's type.
    /// 
    /// The fields are sorted by *CustomFieldDef.name*.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn available_field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "ScheduledTask", &self.mo_id, "availableField")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Information about the current scheduled task.
    #[inline]
    pub fn info(&self) -> Result<crate::types::structs::ScheduledTaskInfo> {
        let pv_opt = self.client.fetch_property_raw("", "ScheduledTask", &self.mo_id, "info")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property info was empty".to_string()))?;
        let result: crate::types::structs::ScheduledTaskInfo = crate::core::client::extract_property(pv)?;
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
        let pv_opt = self.client.fetch_property_raw("", "ScheduledTask", &self.mo_id, "value")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
