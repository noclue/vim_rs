use crate::blocking::Client;
use crate::core::client::Result;
/// The alarm manager is a singleton object for managing alarms
/// within a service instance.
#[derive(Clone)]
pub struct AlarmManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl AlarmManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Acknowledge the alarm on a managed entity.
    /// 
    /// The actions associated
    /// with the alarm will not fire until the alarm's next distinct
    /// occurrence; that is, until after the alarm has entered the green
    /// or gray states at least once. Calling this method on an acknowledged
    /// or non-triggered alarm.
    ///
    /// ## Parameters:
    ///
    /// ### alarm
    /// The Alarm to acknowledge.
    /// 
    /// ***Required privileges:*** Alarm.Acknowledge
    /// 
    /// Refers instance of *Alarm*.
    ///
    /// ### entity
    /// The ManagedEntity for which to acknowledge the Alarm.
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ManagedEntity*.
    #[inline]
    pub fn acknowledge_alarm(&self, alarm: &crate::types::structs::ManagedObjectReference, entity: &crate::types::structs::ManagedObjectReference) -> Result<()> {
        let input = crate::mo::alarm_manager::AcknowledgeAlarmRequestType {alarm, entity, };
        self.client.invoke_void("", "AlarmManager", &self.mo_id, "AcknowledgeAlarm", Some(&input))
    }
    /// Resets all triggered alarms to green.
    /// 
    /// Should be used when mass alarm reset is needed.
    /// 
    /// ***Required privileges:*** Alarm.SetStatus
    ///
    /// ## Parameters:
    ///
    /// ### filter
    /// -
    #[inline]
    pub fn clear_triggered_alarms(&self, filter: &crate::types::structs::AlarmFilterSpec) -> Result<()> {
        let input = crate::mo::alarm_manager::ClearTriggeredAlarmsRequestType {filter, };
        self.client.invoke_void("", "AlarmManager", &self.mo_id, "ClearTriggeredAlarms", Some(&input))
    }
    /// Creates an alarm.
    /// 
    /// In addition to the Alarm.Create privilege, may also require the
    /// Global.ScriptAction if a RunScriptAction action is specified in
    /// the AlarmSpec.
    ///
    /// ## Parameters:
    ///
    /// ### entity
    /// The entity with which the alarm is associated.
    /// 
    /// ***Required privileges:*** Alarm.Create
    /// 
    /// Refers instance of *ManagedEntity*.
    ///
    /// ### spec
    /// The specification for the new alarm.
    ///
    /// ## Returns:
    ///
    /// A reference to the Alarm object created by the
    /// operation.
    /// 
    /// Refers instance of *Alarm*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidName***: if the alarm name is empty or too long.
    /// 
    /// ***DuplicateName***: if an alarm with the name already exists.
    /// 
    /// ***InvalidArgument***: if the specification is invalid.
    #[inline]
    pub fn create_alarm(&self, entity: &crate::types::structs::ManagedObjectReference, spec: &dyn crate::types::traits::AlarmSpecTrait) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::alarm_manager::CreateAlarmRequestType {entity, spec, };
        let bytes = self.client.invoke("", "AlarmManager", &self.mo_id, "CreateAlarm", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Disables alarm for a specific entity.
    ///
    /// ## Parameters:
    ///
    /// ### alarm
    /// The Alarm being disabled.
    /// 
    /// ***Required privileges:*** Alarm.ToggleEnableOnEntity
    /// 
    /// Refers instance of *Alarm*.
    ///
    /// ### entity
    /// The ManagedEntity on which to disable the alarm.
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ManagedEntity*.
    #[inline]
    pub fn disable_alarm(&self, alarm: &crate::types::structs::ManagedObjectReference, entity: &crate::types::structs::ManagedObjectReference) -> Result<()> {
        let input = crate::mo::alarm_manager::DisableAlarmRequestType {alarm, entity, };
        self.client.invoke_void("", "AlarmManager", &self.mo_id, "DisableAlarm", Some(&input))
    }
    /// Enables alarm for a specific entity.
    ///
    /// ## Parameters:
    ///
    /// ### alarm
    /// The Alarm being enabled.
    /// 
    /// ***Required privileges:*** Alarm.ToggleEnableOnEntity
    /// 
    /// Refers instance of *Alarm*.
    ///
    /// ### entity
    /// The ManagedEntity on which to enable the alarm.
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ManagedEntity*.
    #[inline]
    pub fn enable_alarm(&self, alarm: &crate::types::structs::ManagedObjectReference, entity: &crate::types::structs::ManagedObjectReference) -> Result<()> {
        let input = crate::mo::alarm_manager::EnableAlarmRequestType {alarm, entity, };
        self.client.invoke_void("", "AlarmManager", &self.mo_id, "EnableAlarm", Some(&input))
    }
    /// Available alarms defined on the entity.
    /// 
    /// These alarms do not include any inherited alarms; that is,
    /// alarms associated with parent entities.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### entity
    /// The entity. If not set, alarms are returned for
    /// all visible entities.
    /// 
    /// Refers instance of *ManagedEntity*.
    ///
    /// ## Returns:
    ///
    /// A reference to the Alarm objects returned by the
    /// operation.
    /// 
    /// Refers instances of *Alarm*.
    #[inline]
    pub fn get_alarm(&self, entity: Option<&crate::types::structs::ManagedObjectReference>) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let input = crate::mo::alarm_manager::GetAlarmRequestType {entity, };
        let bytes_opt = self.client.invoke_optional("", "AlarmManager", &self.mo_id, "GetAlarm", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Returns true if alarm actions are enabled on the specified managed entity.
    ///
    /// ## Parameters:
    ///
    /// ### entity
    /// The managed entity to look up.
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ManagedEntity*.
    #[inline]
    pub fn are_alarm_actions_enabled(&self, entity: &crate::types::structs::ManagedObjectReference) -> Result<bool> {
        let input = crate::mo::alarm_manager::AreAlarmActionsEnabledRequestType {entity, };
        let bytes = self.client.invoke("", "AlarmManager", &self.mo_id, "AreAlarmActionsEnabled", Some(&input))?;
        let result: bool = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// The state of instantiated alarms on the entity.
    ///
    /// ## Parameters:
    ///
    /// ### entity
    /// The entity.
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ManagedEntity*.
    ///
    /// ## Returns:
    ///
    /// The state of instantiated alarms.
    #[inline]
    pub fn get_alarm_state(&self, entity: &crate::types::structs::ManagedObjectReference) -> Result<Option<Vec<crate::types::structs::AlarmState>>> {
        let input = crate::mo::alarm_manager::GetAlarmStateRequestType {entity, };
        let bytes_opt = self.client.invoke_optional("", "AlarmManager", &self.mo_id, "GetAlarmState", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Enables or disables alarms on the specified managed entity.
    ///
    /// ## Parameters:
    ///
    /// ### entity
    /// The managed entity on which to set a schedule.
    /// 
    /// ***Required privileges:*** Alarm.DisableActions
    /// 
    /// Refers instance of *ManagedEntity*.
    ///
    /// ### enabled
    /// true, if alarms are enabled during the schedule.
    #[inline]
    pub fn enable_alarm_actions(&self, entity: &crate::types::structs::ManagedObjectReference, enabled: bool) -> Result<()> {
        let input = crate::mo::alarm_manager::EnableAlarmActionsRequestType {entity, enabled, };
        self.client.invoke_void("", "AlarmManager", &self.mo_id, "EnableAlarmActions", Some(&input))
    }
    /// The default setting for each alarm expression, used to populate the
    /// initial client wizard screen.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn default_expression(&self) -> Result<Option<Vec<Box<dyn crate::types::traits::AlarmExpressionTrait>>>> {
        let pv_opt = self.client.fetch_property_raw("", "AlarmManager", &self.mo_id, "defaultExpression")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// The static descriptive strings used in alarms.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn description(&self) -> Result<crate::types::structs::AlarmDescription> {
        let pv_opt = self.client.fetch_property_raw("", "AlarmManager", &self.mo_id, "description")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property description was empty".to_string()))?;
        let result: crate::types::structs::AlarmDescription = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
}
