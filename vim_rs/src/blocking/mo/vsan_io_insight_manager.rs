use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object is designed to provide service interfaces to manage
/// ioinsight(s) for VMs virtual disks I/O performance metrics monitor and
/// collection on the target hosts.
/// 
/// It can be accessed through MOID of 'vsan-cluster-ioinsight-manager' via vSAN
/// service on vCenter, or accessed through MOID of 'vsan-ioinsight-manager' on
/// ESXi host.
#[derive(Clone)]
pub struct VsanIoInsightManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl VsanIoInsightManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Delete information of a completed ioinsight instance specified by
    /// the passed-in runName.
    ///
    /// ## Parameters:
    ///
    /// ### run_name
    /// Run name of the ioinsight instance.
    ///
    /// ### cluster
    /// The target cluster where the ioinsight instance belongs to.
    /// This parameter is ignored while the API is called against
    /// host.
    /// 
    /// ***Required privileges:*** Global.Diagnostics
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: If any argument passed to the function is not
    /// specified correctly.
    /// 
    /// ***NotFound***: If the specified ioinsight instance is not found.
    /// 
    /// ***NotSupported***: If the API is not supported by the called host.
    /// 
    /// ***VsanFault***: If any other unexpected fault is encountered.
    #[inline]
    pub fn delete_io_insight_instance(&self, run_name: &str, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<()> {
        let input = crate::mo::vsan_io_insight_manager::DeleteIoInsightInstanceRequestType {run_name, cluster, };
        self.client.invoke_void("vsan", "VsanIoInsightManager", &self.mo_id, "DeleteIoInsightInstance", Some(&input))
    }
    /// Retrieve all ioinsight instances
    /// *VsanIoInsightInstance* according to the passed in
    /// parameters.
    ///
    /// ## Parameters:
    ///
    /// ### query_spec
    /// Describe specifications for the query operation.
    ///
    /// ### cluster
    /// The target cluster where the ioinsight instances belong to.
    /// This parameter is ignored while the API is called against
    /// host.
    /// 
    /// ***Required privileges:*** Global.Diagnostics
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: If any argument passed to the function is not
    /// specified correctly.
    /// 
    /// ***NotSupported***: If the API is not supported by the called host.
    /// 
    /// ***VsanFault***: If any other unexpected fault is encountered.
    /// 
    /// ***NotFound***: If the stats primary node is not found in target cluster.
    #[inline]
    pub fn query_io_insight_instances(&self, query_spec: &crate::types::structs::VsanIoInsightInstanceQuerySpec, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<Option<Vec<crate::types::structs::VsanIoInsightInstance>>> {
        let input = crate::mo::vsan_io_insight_manager::QueryIoInsightInstancesRequestType {query_spec, cluster, };
        let bytes_opt = self.client.invoke_optional("vsan", "VsanIoInsightManager", &self.mo_id, "QueryIoInsightInstances", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Rename an ioinsight instance which is completed already
    /// (see *VsanIoInsightInstanceState_enum*).
    ///
    /// ## Parameters:
    ///
    /// ### old_run_name
    /// The current run name of an completed ioinsight instance.
    ///
    /// ### new_run_name
    /// New run name for the completed ioinsight instance.
    ///
    /// ### cluster
    /// The target cluster where the ioinsight instance belongs to.
    /// This parameter is ignored while the API is called against
    /// host.
    /// 
    /// ***Required privileges:*** Global.Diagnostics
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: If any argument passed to the function is not
    /// specified correctly.
    /// 
    /// ***NotFound***: If the specified ioinsight instance is not found.
    /// 
    /// ***NotSupported***: If the API is not supported by the called host.
    /// 
    /// ***VsanFault***: If any other unexpected fault is encountered.
    #[inline]
    pub fn rename_io_insight_instance(&self, old_run_name: &str, new_run_name: &str, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<()> {
        let input = crate::mo::vsan_io_insight_manager::RenameIoInsightInstanceRequestType {old_run_name, new_run_name, cluster, };
        self.client.invoke_void("vsan", "VsanIoInsightManager", &self.mo_id, "RenameIoInsightInstance", Some(&input))
    }
    /// Start ioinsight tool(s) running on the whole vSAN cluster or on the
    /// specified ESXi host(s) for VMs virtual disks I/O performance metrics
    /// monitor.
    /// 
    /// Given the parameters passed-in, ioinsight tool(s) will be started
    /// on the ESXi host(s) to monitor and collect VMDKs I/O performance metrics of
    /// the specified VMs.
    /// Once the specified run duration has expired, ioinsight will stop running
    /// automatically. The collected performance metrics will be persisted in vSAN
    /// datastore.
    /// This API returns a task which is running background and performing actually
    /// ioinsight start operation on each host. Please wait for the task to be
    /// completed, and retrieve the final result - one or more
    /// *VsanHostIoInsightInfo* from the corresponding task
    /// information.
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster to which the ESXi host(s) belong.
    /// This parameter is ignored while the API is called against
    /// host.
    /// 
    /// ***Required privileges:*** Global.Diagnostics
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ### run_name
    /// Caller can specify a meaningful name for ioinsight one time
    /// execution, and use that name for ioinsight metrics query in
    /// the future.
    /// This parameter can be ignored while the API is called against
    /// host.
    ///
    /// ### duration_sec
    /// Duration in seconds for ioinsight execution.
    /// Once duration has expired ioinsight will stop on it's
    /// own. The valid range of duration is between from 60 second
    /// to 86400 seconds (24 hours).
    /// If this parameter is not provided, the API will try to
    /// append targetVMs to the ioinsight(s) running on
    /// targetHosts as new monitor targets.
    ///
    /// ### target_hosts
    /// One or multiple ESXi hosts on which ioinsight is
    /// installed and going to be started.
    /// If this parameter is not provided, all hosts of the
    /// cluster will be treated as targets, and this case is only
    /// supported while being invoked against vCenter.
    /// If the API is called against host, this parameter is must
    /// to have and should be exactly same as the target host.
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ### target_v_ms
    /// One or multiple target VMs will be monitored by ioinsight.
    /// If this parameter is not provided, all VMs on the host
    /// will be treated as targets.
    /// 
    /// Refers instances of *VirtualMachine*.
    ///
    /// ## Returns:
    ///
    /// Task which is performing actually ioinsight start operation in the
    /// background.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: If any argument passed to the API is not specified
    /// correctly.
    /// 
    /// ***NotFound***: if no ESXi host could be contacted to perform the operation
    /// when this method is called against vCenter, or ioinsight
    /// cannot be found on host.
    /// 
    /// ***VsanFault***: If any other unexpected failure happened during starting
    /// ioinsight.
    #[inline]
    pub fn start_io_insight(&self, cluster: Option<&crate::types::structs::ManagedObjectReference>, run_name: Option<&str>, duration_sec: Option<i64>, target_hosts: Option<&[crate::types::structs::ManagedObjectReference]>, target_v_ms: Option<&[crate::types::structs::ManagedObjectReference]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_io_insight_manager::StartIoInsightRequestType {cluster, run_name, duration_sec, target_hosts, target_v_ms, };
        let bytes = self.client.invoke("vsan", "VsanIoInsightManager", &self.mo_id, "StartIoInsight", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Stop ioinsight tool(s) running on the ESXi host(s) by given parameters
    /// passed-in.
    /// 
    /// The collected VMDKs I/O performance metrics will be persisted in vSAN
    /// datastore for further query by:
    /// *VsanPerformanceManager.VsanPerfQueryPerf*.
    /// This API returns a task which is running background and performing actually
    /// ioinsight stop operation on each host. Please wait for the task to be
    /// completed, and retrieve the final result - one or more
    /// *VsanHostIoInsightInfo* from the corresponding task
    /// information.
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster to which the target ESXi host(s) belong. This
    /// parameter is ignored while the API is called against host.
    /// 
    /// ***Required privileges:*** Global.Diagnostics
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ### run_name
    /// The name of running ioinsight to be stopped. This parameter
    /// can be ingnored while being called against host.
    ///
    /// ### hosts_io_insight_infos
    /// One or multiple host ioinsight(s) information, which
    /// indicate the target ioinsight(s) to be stopped or the
    /// VMs to be unmonitored.
    /// If *VsanIoInsightInfo.monitoredVMs*
    /// are specified by the parameter, the API will try to
    /// unmonitor the VMs from running ioinsight(s), otherwise
    /// it will entirely stop the specified ioinsight(s) if no
    /// valid runName is provided.
    /// If neither this parameter nor runName is provided,
    /// the API will try to stop ioinsight(s) on each host in
    /// the cluster, and this case is only supported while
    /// being invoked against vCenter. If the API is called
    /// against host, this parameter is must to have and
    /// *VsanHostIoInsightInfo.host* should be
    /// exactly same as the target host.
    ///
    /// ## Returns:
    ///
    /// Task which is performing actually ioinsight stop operation in the
    /// background on each host.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: If any argument passed to the function is not
    /// specified correctly.
    /// 
    /// ***NotFound***: If no ESXi host could be contacted to perform the operation
    /// when this method is called against vCenter.
    /// 
    /// ***VsanFault***: If the caller doesn't have the required privilege, or the
    /// cluster has no hosts.
    #[inline]
    pub fn stop_io_insight(&self, cluster: Option<&crate::types::structs::ManagedObjectReference>, run_name: Option<&str>, hosts_io_insight_infos: Option<&[crate::types::structs::VsanHostIoInsightInfo]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_io_insight_manager::StopIoInsightRequestType {cluster, run_name, hosts_io_insight_infos, };
        let bytes = self.client.invoke("vsan", "VsanIoInsightManager", &self.mo_id, "StopIoInsight", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
