use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object type is used for managing external site-related
/// capabilities which are advertised by vCenter.
#[derive(Clone)]
pub struct SiteInfoManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl SiteInfoManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Returns the *SiteInfo* object associated with this vCenter.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn get_site_info(&self) -> Result<crate::types::structs::SiteInfo> {
        let bytes = self.client.invoke("", "SiteInfoManager", &self.mo_id, "GetSiteInfo", None)?;
        let result: crate::types::structs::SiteInfo = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
