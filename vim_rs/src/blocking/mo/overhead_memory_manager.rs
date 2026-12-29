use crate::blocking::Client;
use crate::core::client::Result;
/// Provide static VM overhead memory values for (vm, host) pairs in
/// Virtual Center.
#[derive(Clone)]
pub struct OverheadMemoryManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl OverheadMemoryManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Return static VM overhead memory value in bytes for a (vm, host) pair from
    /// the overhead memory module (OMM) in Virtual Center.
    /// 
    /// ***Required privileges:*** Global.VCServer
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// The Virtual Machine managed object reference.
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### host
    /// The Host managed object reference.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// Overhead memory value, if found in the OMM.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If the overhead memory value is not found in the OMM.
    /// 
    /// ***InvalidType***: If the MoRefs do not point to appropriate type of
    /// inventory objects - VM and Host respectively.
    /// 
    /// ***InvalidArgument***: If any of the MoRefs are NULL.
    /// 
    /// ***ManagedObjectNotFound***: If the inventory objects cannot be found.
    #[inline]
    pub fn lookup_vm_overhead_memory(&self, vm: &crate::types::structs::ManagedObjectReference, host: &crate::types::structs::ManagedObjectReference) -> Result<i64> {
        let input = crate::mo::overhead_memory_manager::LookupVmOverheadMemoryRequestType {vm, host, };
        let bytes = self.client.invoke("", "OverheadMemoryManager", &self.mo_id, "LookupVmOverheadMemory", Some(&input))?;
        let result: i64 = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
