use crate::blocking::Client;
use crate::core::client::Result;
/// Provider interface for Storage Monitoring Service (SMS).
#[derive(Clone)]
pub struct SmsProvider {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl SmsProvider {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Get provider information.
    /// 
    /// ***Required privileges:*** StorageViews.View
    #[inline]
    pub fn query_provider_info(&self) -> Result<Box<dyn crate::types::traits::SmsProviderInfoTrait>> {
        let bytes = self.client.invoke("sms", "SmsProvider", &self.mo_id, "QueryProviderInfo", None)?;
        let result: Box<dyn crate::types::traits::SmsProviderInfoTrait> = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
