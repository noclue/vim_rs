use crate::blocking::Client;
use crate::core::client::Result;
/// *HostDirectoryStore* is a base class for
/// directory-based authentication stores.
#[derive(Clone)]
pub struct HostDirectoryStore {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostDirectoryStore {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Information about the authentication store.
    #[inline]
    pub fn info(&self) -> Result<Box<dyn crate::types::traits::HostAuthenticationStoreInfoTrait>> {
        let pv_opt = self.client.fetch_property_raw("", "HostDirectoryStore", &self.mo_id, "info")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property info was empty".to_string()))?;
        let result: Box<dyn crate::types::traits::HostAuthenticationStoreInfoTrait> = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
}
