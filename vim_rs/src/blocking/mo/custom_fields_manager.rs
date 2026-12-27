use crate::blocking::Client;
use crate::core::client::Result;
/// The CustomFieldsManager object is used to add and remove custom fields
/// to managed entities.
/// 
/// The custom fields values set on managed entities are available through the
/// *ManagedEntity.customValue* property and through the summary objects
/// for *VirtualMachine* and *HostSystem*. They are not available
/// directly through this managed object.
/// 
/// This functionality is only available through VirtualCenter.
#[derive(Clone)]
pub struct CustomFieldsManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl CustomFieldsManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Creates a new custom field.
    /// 
    /// If the moType is specified, the
    /// field will only be available for that type of managed object.
    /// 
    /// ***Required privileges:*** Global.ManageCustomFields
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// The name of the field.
    ///
    /// ### mo_type
    /// The managed object type to which this field
    /// will apply
    ///
    /// ### field_def_policy
    /// Privilege policy to apply to FieldDef being
    /// created
    ///
    /// ### field_policy
    /// Privilege policy to apply to instances of field
    ///
    /// ## Errors:
    ///
    /// ***DuplicateName***: if a custom field with the name already exists.
    /// 
    /// ***InvalidPrivilege***: if a specified privilege is not defined.
    #[inline]
    pub fn add_custom_field_def(&self, name: &str, mo_type: Option<&str>, field_def_policy: Option<&crate::types::structs::PrivilegePolicyDef>, field_policy: Option<&crate::types::structs::PrivilegePolicyDef>) -> Result<crate::types::structs::CustomFieldDef> {
        let input = crate::mo::custom_fields_manager::AddCustomFieldDefRequestType {name, mo_type, field_def_policy, field_policy, };
        let bytes = self.client.invoke("", "CustomFieldsManager", &self.mo_id, "AddCustomFieldDef", Some(&input))?;
        let result: crate::types::structs::CustomFieldDef = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Removes a custom field.
    /// 
    /// This also removes all values assigned
    /// to this custom field.
    /// 
    /// ***Required privileges:*** Global.ManageCustomFields
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// The unique key for the field definition.
    #[inline]
    pub fn remove_custom_field_def(&self, key: i32) -> Result<()> {
        let input = crate::mo::custom_fields_manager::RemoveCustomFieldDefRequestType {key, };
        self.client.invoke_void("", "CustomFieldsManager", &self.mo_id, "RemoveCustomFieldDef", Some(&input))
    }
    /// Renames a custom field.
    /// 
    /// ***Required privileges:*** Global.ManageCustomFields
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// The unique key for the field definition.
    ///
    /// ### name
    /// The new name for the field.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if no custom field with that key exists.
    /// 
    /// ***DuplicateName***: if a custom field with the name already exists.
    #[inline]
    pub fn rename_custom_field_def(&self, key: i32, name: &str) -> Result<()> {
        let input = crate::mo::custom_fields_manager::RenameCustomFieldDefRequestType {key, name, };
        self.client.invoke_void("", "CustomFieldsManager", &self.mo_id, "RenameCustomFieldDef", Some(&input))
    }
    /// Assigns a value to a custom field on an entity.
    ///
    /// ## Parameters:
    ///
    /// ### entity
    /// ***Required privileges:*** Global.SetCustomField
    /// 
    /// Refers instance of *ManagedEntity*.
    ///
    /// ### key
    /// -
    ///
    /// ### value
    /// -
    #[inline]
    pub fn set_field(&self, entity: &crate::types::structs::ManagedObjectReference, key: i32, value: &str) -> Result<()> {
        let input = crate::mo::custom_fields_manager::SetFieldRequestType {entity, key, value, };
        self.client.invoke_void("", "CustomFieldsManager", &self.mo_id, "SetField", Some(&input))
    }
    /// List of custom fields defined on this server.
    /// 
    /// The fields are
    /// sorted by name.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "CustomFieldsManager", &self.mo_id, "field")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
