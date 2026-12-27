use crate::blocking::Client;
use crate::core::client::Result;
/// vSAN optimized methods for assisting VDS related operations, especially
/// migrations from VSS to VDS.
/// 
/// In every ESXi host there is a singleton instance of this class
/// with the Managed Object ID of 'ha-vsan-host-vds-system'.
#[derive(Clone)]
pub struct VsanHostVdsSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl VsanHostVdsSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Mark the jobID with "rollback" or "done" flag.
    /// 
    /// If it is "done", the migration
    /// is considered completed. But if it is marked with "rollback", all the change
    /// made by previous call of "VsanMigrateVmsToVds" to the network will be rolled
    /// back.
    /// 
    /// ***Required privileges:*** Network.Assign
    ///
    /// ## Parameters:
    ///
    /// ### job_id
    /// Unique identifier returned by VsanMigrateVmsToVds()
    ///
    /// ### new_state
    /// Indicates if the migration is considered completed or
    /// should be rolled back.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: Task not found
    /// 
    /// ***VsanFault***: Any unexpected runtime error.
    #[inline]
    pub fn vsan_complete_migrate_vms_to_vds(&self, job_id: &str, new_state: &str) -> Result<()> {
        let input = crate::mo::vsan_host_vds_system::VsanCompleteMigrateVmsToVdsRequestType {job_id, new_state, };
        self.client.invoke_void("vsan", "VsanHostVdsSystem", &self.mo_id, "VsanCompleteMigrateVmsToVds", Some(&input))
    }
    /// Make all the VMs on the host to adopt the VDS network.
    /// 
    /// ***Required privileges:*** Network.Assign
    ///
    /// ## Parameters:
    ///
    /// ### vm_config_specs
    /// VMs to be migrated via associated specs
    ///
    /// ### vds_uuid
    /// UUID of the VDS that is being migrated to.
    ///
    /// ### timeout_sec
    /// Time in seconds. See above for timeout behavior.
    ///
    /// ### revert
    /// -
    ///
    /// ## Returns:
    ///
    /// A unique identifier referring to this operation
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: Task not found
    /// 
    /// ***VsanFault***: Any unexpected runtime error.
    #[inline]
    pub fn vsan_migrate_vms_to_vds(&self, vm_config_specs: &[crate::types::structs::VsanVmVdsMigrationSpec], vds_uuid: &str, timeout_sec: i64, revert: Option<bool>) -> Result<String> {
        let input = crate::mo::vsan_host_vds_system::VsanMigrateVmsToVdsRequestType {vm_config_specs, vds_uuid, timeout_sec, revert, };
        let bytes = self.client.invoke("vsan", "VsanHostVdsSystem", &self.mo_id, "VsanMigrateVmsToVds", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
