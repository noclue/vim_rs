use crate::blocking::Client;
use crate::core::client::Result;
/// The *HostLocalAuthentication* managed object represents
/// local authentication for user accounts on an ESX host.
#[derive(Clone)]
pub struct HostLocalAuthentication {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostLocalAuthentication {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Information about the authentication store.
    #[inline]
    pub fn info(&self) -> Result<Box<dyn crate::types::traits::HostAuthenticationStoreInfoTrait>> {
        let pv_opt = self.client.fetch_property_raw("", "HostLocalAuthentication", &self.mo_id, "info")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property info was empty".to_string()))?;
        let result: Box<dyn crate::types::traits::HostAuthenticationStoreInfoTrait> = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
}
