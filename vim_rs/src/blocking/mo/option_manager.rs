use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object type is used for managing key/value pair
/// options.
/// - You can define options on the fly only if the option is supported
///   by the concrete implementation, in a logical tree using a dot notation
///   for keys. For example, "Ethernet.Connection" describes the Connection
///   option as child of the Ethernet option.
/// - Options can be updated even if not visible in supportedOption or
///   settings or the queryMethod returned values only if supported by the
///   concrete implementation.
/// - Attempt to add random Options that are not supported by the concrete
///   implementation may result in unexpected side-effects.
/// - You can use the queryMethod to retrieve a single property or
///   a subset of properties based on the dot notation path.
#[derive(Clone)]
pub struct OptionManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl OptionManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Returns a specific node or nodes in the option hierarchy.
    /// 
    /// This method might require any of the following privileges depending
    /// on where the property fits in the inventory tree.
    /// - System.View on the root folder, if this is used to read settings
    ///   in the &quot;client&quot; subtree.
    /// - System.Read on the root folder, if this is used to read all settings
    ///   or any settings beside those in the &quot;client&quot; subtree.
    /// - System.Read on the host, if this is used to read the advanced
    ///   options for a host configuration.
    ///   
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// -
    ///
    /// ## Returns:
    ///
    /// The option with the given name. If the name ends with a
    /// dot, all options for that subtree are returned.
    ///
    /// ## Errors:
    ///
    /// ***InvalidName***: if no option or subtree exists with the
    /// given name.
    #[inline]
    pub fn query_options(&self, name: Option<&str>) -> Result<Option<Vec<Box<dyn crate::types::traits::OptionValueTrait>>>> {
        let input = crate::mo::option_manager::QueryOptionsRequestType {name, };
        let bytes_opt = self.client.invoke_optional("", "OptionManager", &self.mo_id, "QueryOptions", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Updates one or more options.
    /// 
    /// The options are changed one by one, and the operation is not atomic.
    /// This means that on failure some of the options may not be changed.
    /// 
    /// A nested option setting can be named using a dot notation; for example,
    /// system.cacheSize.
    /// 
    /// This method might require any of the following privileges depending
    /// on where the property fits in the inventory tree.
    /// - Global.Settings on the root folder, if this is used to modify the
    ///   settings in the service node.
    /// - Host.Config.AdvancedConfig on the host, if this is used to set the
    ///   advanced options in the host configuration.
    ///
    /// ## Parameters:
    ///
    /// ### changed_value
    /// -
    ///
    /// ## Errors:
    ///
    /// ***InvalidName***: if one or more OptionValue objects refers to a
    /// non-existent option.
    /// 
    /// ***InvalidArgument***: if one or more OptionValue contains an
    /// invalid value.
    #[inline]
    pub fn update_options(&self, changed_value: &[Box<dyn crate::types::traits::OptionValueTrait>]) -> Result<()> {
        let input = crate::mo::option_manager::UpdateOptionsRequestType {changed_value, };
        self.client.invoke_void("", "OptionManager", &self.mo_id, "UpdateOptions", Some(&input))
    }
    /// A list of the current settings for the key/value pair options.
    #[inline]
    pub fn setting(&self) -> Result<Option<Vec<Box<dyn crate::types::traits::OptionValueTrait>>>> {
        let pv_opt = self.client.fetch_property_raw("", "OptionManager", &self.mo_id, "setting")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// A list of supported key/value pair options including their
    /// type information.
    #[inline]
    pub fn supported_option(&self) -> Result<Option<Vec<crate::types::structs::OptionDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "OptionManager", &self.mo_id, "supportedOption")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
