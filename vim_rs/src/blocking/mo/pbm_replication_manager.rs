use crate::blocking::Client;
use crate::core::client::Result;
/// The *PbmReplicationManager* provides methods dealing with replication aspects of virtual
/// machine and virtual disk requirement profiles.
#[derive(Clone)]
pub struct PbmReplicationManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl PbmReplicationManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Returns identifiers for replication groups associated with virtual machines, virtual
    /// disks or virtual machines and all their disks.
    /// 
    /// If the query is performed for a virtual machine
    /// and all it's disks *virtualMachineAndDisks*, an entry per
    /// disk and one for the virtual machine config will be returned.
    /// 
    /// ***Required privileges:*** StorageProfile.View
    ///
    /// ## Parameters:
    ///
    /// ### entities
    /// Array of server object references. Valid types are
    /// *virtualMachine*,
    /// *virtualMachineAndDisks*,
    /// *virtualDiskId*,
    /// *virtualDiskUUID*
    ///
    /// ## Returns:
    ///
    /// Array of query result objects. Each *PbmQueryReplicationGroupResult*
    /// object identifies a virtual machine, or virtual disk and contains the replication group id
    /// associated with that entity, if any. It also describes the fault, if there is an error associated
    /// with one of the entities.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if <code>entities</code> is null or empty.
    /// 
    /// ***PbmFault***: If there is an internal service error.
    #[inline]
    pub fn pbm_query_replication_groups(&self, entities: Option<&[crate::types::structs::PbmServerObjectRef]>) -> Result<Option<Vec<crate::types::structs::PbmQueryReplicationGroupResult>>> {
        let input = crate::mo::pbm_replication_manager::PbmQueryReplicationGroupsRequestType {entities, };
        let bytes_opt = self.client.invoke_optional("pbm", "PbmReplicationManager", &self.mo_id, "PbmQueryReplicationGroups", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
}
