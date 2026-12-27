use crate::blocking::Client;
use crate::core::client::Result;
/// This system provides interfaces to remediate inconsistency of vSAN configurations
/// at both cluster and host level.
/// 
/// It can be accessed through MOID vsan-cluster-mgmt-internal-system at vCenter side.
#[derive(Clone)]
pub struct VsanClusterMgmtInternalSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl VsanClusterMgmtInternalSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Remediate a cluster, to ensure vSAN cluster state matches vpxd cluster state,
    /// and also guarantee vSAN state of all member hosts is updated if required.
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The target vim.ClusterComputeResource to remediate.
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// vim.Task
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: when specified cluster doesn't exist.
    #[inline]
    pub fn vsan_remediate_vsan_cluster(&self, cluster: &crate::types::structs::ManagedObjectReference) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_cluster_mgmt_internal_system::VsanRemediateVsanClusterRequestType {cluster, };
        let bytes = self.client.invoke("vsan", "VsanClusterMgmtInternalSystem", &self.mo_id, "VsanRemediateVsanCluster", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Remediate a single standalone host.
    /// 
    /// Will ensure the vSAN state of the host is
    /// updated if required. If the host was removed from a cluster, the cluster needs
    /// to remediate in order for the vSAN cluster to correctly reflect that the host
    /// is no longer part of the cluster.
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// The target vim.HostSystem to remediate.
    /// 
    /// ***Required privileges:*** Host.Config.Storage
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// vim.Task
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: when specified host doesn't exist.
    #[inline]
    pub fn vsan_remediate_vsan_host(&self, host: &crate::types::structs::ManagedObjectReference) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_cluster_mgmt_internal_system::VsanRemediateVsanHostRequestType {host, };
        let bytes = self.client.invoke("vsan", "VsanClusterMgmtInternalSystem", &self.mo_id, "VsanRemediateVsanHost", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
