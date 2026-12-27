use crate::blocking::Client;
use crate::core::client::Result;
/// *ExtensibleManagedObject* provides methods and properties that provide
/// access to custom fields that may be associated with a managed object.
/// 
/// Use the *CustomFieldsManager* to define custom fields.
/// The *CustomFieldsManager* handles the entire list of custom fields
/// on a server. You can can specify the object type to which a particular custom
/// field applies by setting its *CustomFieldDef.managedObjectType*.
/// (If you do not set a managed object type for a custom field definition,
/// the field applies to all managed objects.)
#[derive(Clone)]
pub struct ExtensibleManagedObject {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl ExtensibleManagedObject {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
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
        let input = crate::mo::extensible_managed_object::SetCustomValueRequestType {key, value, };
        self.client.invoke_void("", "ExtensibleManagedObject", &self.mo_id, "setCustomValue", Some(&input))
    }
    /// List of custom field definitions that are valid for the object's type.
    /// 
    /// The fields are sorted by *CustomFieldDef.name*.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn available_field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "ExtensibleManagedObject", &self.mo_id, "availableField")?;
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
        let pv_opt = self.client.fetch_property_raw("", "ExtensibleManagedObject", &self.mo_id, "value")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
