use crate::blocking::Client;
use crate::core::client::Result;
/// A managed object that wraps the execution of a single arbitrary
/// command.
/// 
/// The specific command executed is assumed to be known from
/// the service name by the client invoking this command. This object
/// presents a generic interface for such services.
#[derive(Clone)]
pub struct SimpleCommand {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl SimpleCommand {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// The single function execution point for this simple command.
    /// 
    /// The actual effects of
    /// this command depend upon the service handler registered for this instance.
    /// 
    /// ***Required privileges:*** Global.ServiceManagers
    ///
    /// ## Parameters:
    ///
    /// ### arguments
    /// An arbitrary collection of arguments.
    #[inline]
    pub fn execute_simple_command(&self, arguments: Option<&[String]>) -> Result<String> {
        let input = crate::mo::simple_command::ExecuteSimpleCommandRequestType {arguments, };
        let bytes = self.client.invoke("", "SimpleCommand", &self.mo_id, "ExecuteSimpleCommand", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// The encoding type used in the result.
    #[inline]
    pub fn encoding_type(&self) -> Result<crate::types::enums::SimpleCommandEncodingEnum> {
        let pv_opt = self.client.fetch_property_raw("", "SimpleCommand", &self.mo_id, "encodingType")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property encodingType was empty".to_string()))?;
        let result: crate::types::enums::SimpleCommandEncodingEnum = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// A description of the service.
    #[inline]
    pub fn entity(&self) -> Result<crate::types::structs::ServiceManagerServiceInfo> {
        let pv_opt = self.client.fetch_property_raw("", "SimpleCommand", &self.mo_id, "entity")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property entity was empty".to_string()))?;
        let result: crate::types::structs::ServiceManagerServiceInfo = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
}
