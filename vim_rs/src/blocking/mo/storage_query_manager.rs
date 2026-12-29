use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object is used to query vCenter Server's storage system
/// entities.
#[derive(Clone)]
pub struct StorageQueryManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl StorageQueryManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Query the set of all hosts which have the specified lun attached.
    /// 
    /// Requires Host.Config.Storage privilege on the hosts which have
    /// the lun in attached state.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Parameters:
    ///
    /// ### lun_uuid
    /// The UUID of the ScsiLun device.
    ///
    /// ## Returns:
    ///
    /// HostSystem The set of hosts which have the specified lun attached.
    /// No values are returned if there are no hosts with the
    /// specified lun in attached state.
    /// 
    /// Refers instances of *HostSystem*.
    #[inline]
    pub fn query_hosts_with_attached_lun(&self, lun_uuid: &str) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let input = crate::mo::storage_query_manager::QueryHostsWithAttachedLunRequestType {lun_uuid, };
        let bytes_opt = self.client.invoke_optional("", "StorageQueryManager", &self.mo_id, "QueryHostsWithAttachedLun", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
}
