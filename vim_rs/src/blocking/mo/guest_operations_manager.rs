use crate::blocking::Client;
use crate::core::client::Result;
/// GuestOperationsManager is the managed object that provides APIs
/// to manipulate the guest operating system files and process.
/// 
/// Each class of APIs is separated into its own manager.
/// Only one guest operation is allowed at a time per virtual machine.
#[derive(Clone)]
pub struct GuestOperationsManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl GuestOperationsManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// A managed object that provides methods to support single sign-on
    /// in the guest operating system.
    /// 
    /// ***Required privileges:*** System.Anonymous
    ///
    /// ## Returns:
    ///
    /// Refers instance of *GuestAliasManager*.
    #[inline]
    pub fn alias_manager(&self) -> Result<Option<crate::types::structs::ManagedObjectReference>> {
        let pv_opt = self.client.fetch_property_raw("", "GuestOperationsManager", &self.mo_id, "aliasManager")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// A singleton managed object that provides methods for guest authentication
    /// operations.
    /// 
    /// ***Required privileges:*** System.Anonymous
    ///
    /// ## Returns:
    ///
    /// Refers instance of *GuestAuthManager*.
    #[inline]
    pub fn auth_manager(&self) -> Result<Option<crate::types::structs::ManagedObjectReference>> {
        let pv_opt = self.client.fetch_property_raw("", "GuestOperationsManager", &self.mo_id, "authManager")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// A singleton managed object that provides methods for guest file
    /// operations.
    /// 
    /// ***Required privileges:*** System.Anonymous
    ///
    /// ## Returns:
    ///
    /// Refers instance of *GuestFileManager*.
    #[inline]
    pub fn file_manager(&self) -> Result<Option<crate::types::structs::ManagedObjectReference>> {
        let pv_opt = self.client.fetch_property_raw("", "GuestOperationsManager", &self.mo_id, "fileManager")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// A singleton managed object that provides methods for guest windows registry
    /// operations.
    /// 
    /// ***Required privileges:*** System.Anonymous
    ///
    /// ## Returns:
    ///
    /// Refers instance of *GuestWindowsRegistryManager*.
    #[inline]
    pub fn guest_windows_registry_manager(&self) -> Result<Option<crate::types::structs::ManagedObjectReference>> {
        let pv_opt = self.client.fetch_property_raw("", "GuestOperationsManager", &self.mo_id, "guestWindowsRegistryManager")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// A singleton managed object that provides methods for guest process
    /// operations.
    /// 
    /// ***Required privileges:*** System.Anonymous
    ///
    /// ## Returns:
    ///
    /// Refers instance of *GuestProcessManager*.
    #[inline]
    pub fn process_manager(&self) -> Result<Option<crate::types::structs::ManagedObjectReference>> {
        let pv_opt = self.client.fetch_property_raw("", "GuestOperationsManager", &self.mo_id, "processManager")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
