use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object provides the diagnostics service that operates at cluster
/// level.
/// 
/// It runs the periodical diagnostics on the vSAN related statistics, as
/// well as the on-demand diagnostics operation, e.g., the diagnostics of the
/// IOs for a certain virtual machine.
/// The ManagedEntity can be accessed with MOID of
/// 'vsan-cluster-diagnostics-system' through vSAN service at at vCenter side.
#[derive(Clone)]
pub struct VsanDiagnosticsSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl VsanDiagnosticsSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Schedule a set of IO trip analyzer recurrences.
    /// 
    /// Currently only 1 recurrence supported for each vSAN cluster.
    /// 
    /// ***Required privileges:*** Global.Diagnostics
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster on which the IO trip analyzer scheduler is
    /// configured.
    /// 
    /// Refers instance of *ComputeResource*.
    ///
    /// ### recurrences
    /// The scheduler recurrences configurations.
    ///
    /// ## Returns:
    ///
    /// The list of recurrences that are configured successfully. If the
    /// name of the recurrence is not given, it will fill the name with
    /// automatically generated name and return it in the list.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if the recurrence(s) setting(s) are not valid.
    /// 
    /// ***AlreadyExists***: if the recurrence(s) name(s) already exists.
    /// 
    /// ***VsanFault***: if internal vSAN error hit.
    #[inline]
    pub fn create_io_trip_analyzer_recurrences(&self, cluster: &crate::types::structs::ManagedObjectReference, recurrences: &[crate::types::structs::VsanIoTripAnalyzerRecurrence]) -> Result<Vec<crate::types::structs::VsanIoTripAnalyzerRecurrence>> {
        let input = crate::mo::vsan_diagnostics_system::CreateIoTripAnalyzerRecurrencesRequestType {cluster, recurrences, };
        let bytes = self.client.invoke("vsan", "VsanDiagnosticsSystem", &self.mo_id, "CreateIOTripAnalyzerRecurrences", Some(&input))?;
        let result: Vec<crate::types::structs::VsanIoTripAnalyzerRecurrence> = crate::core::client::unmarshal_array(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Edit the IO trip analyzer recurrences with the given configuration.
    /// 
    /// The name of the recurrence is used to find the recurrence to be updated. It
    /// must be provided when editing.
    /// 
    /// ***Required privileges:*** Global.Diagnostics
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster on which the IO trip analyzer scheduler is
    /// configured.
    /// 
    /// Refers instance of *ComputeResource*.
    ///
    /// ### recurrences
    /// The updated recurrence(s) configuration.
    ///
    /// ## Returns:
    ///
    /// The list of recurrence(s) that are edited successfully.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if the recurrence(s) setting(s) are not valid.
    /// 
    /// ***NotFound***: if the recurrence(s) name(s) not found.
    /// 
    /// ***VsanFault***: if internal vSAN error hit.
    #[inline]
    pub fn edit_io_trip_analyzer_recurrences(&self, cluster: &crate::types::structs::ManagedObjectReference, recurrences: &[crate::types::structs::VsanIoTripAnalyzerRecurrence]) -> Result<Vec<crate::types::structs::VsanIoTripAnalyzerRecurrence>> {
        let input = crate::mo::vsan_diagnostics_system::EditIoTripAnalyzerRecurrencesRequestType {cluster, recurrences, };
        let bytes = self.client.invoke("vsan", "VsanDiagnosticsSystem", &self.mo_id, "EditIOTripAnalyzerRecurrences", Some(&input))?;
        let result: Vec<crate::types::structs::VsanIoTripAnalyzerRecurrence> = crate::core::client::unmarshal_array(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Get the IO trip analyzer scheduler configurations for the given cluster.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster on which the IO trip analyzer scheduler is
    /// configured.
    /// 
    /// Refers instance of *ComputeResource*.
    ///
    /// ## Returns:
    ///
    /// The IO trip analyzer scheduler configuration.
    ///
    /// ## Errors:
    ///
    /// ***VsanFault***: if internal vSAN error hit.
    #[inline]
    pub fn get_io_trip_analyzer_scheduler_config(&self, cluster: &crate::types::structs::ManagedObjectReference) -> Result<Option<crate::types::structs::VsanIoTripAnalyzerConfig>> {
        let input = crate::mo::vsan_diagnostics_system::GetIoTripAnalyzerSchedulerConfigRequestType {cluster, };
        let bytes_opt = self.client.invoke_optional("vsan", "VsanDiagnosticsSystem", &self.mo_id, "GetIOTripAnalyzerSchedulerConfig", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get the threshold.
    /// 
    /// If "entityType" is not set, all threshold settings will be returned;
    /// If "entityType" is set but "metric" is not set, threshold settings for the
    /// specified "entityType" will be returned; If threshold settings doesn't exist
    /// for "entityType", empty result (\[\]) will be returned;
    /// If both "entityType" and "metric" are set, threshold settings for the
    /// specified "entityType" and "metric" will be returned; If threshold settings
    /// doesn't exist for either "entityType" or "metric", empty result (\[\]) will be
    /// returned.
    /// If "metric" is set but "entityType" is not set, "metric" will be ignored and
    /// all threshold settings will be returned.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster where the threshold is to get from
    /// 
    /// Refers instance of *ComputeResource*.
    ///
    /// ### entity_type
    /// Get threshold only for the specified entity type.
    ///
    /// ### metric
    /// Get threshold only for the specified metric, "entityType" must
    /// also be set if "metric" is set.
    ///
    /// ## Returns:
    ///
    /// vim.cluster.VsanDiagnosticsThreshold\[\]
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn vsan_get_thresholds(&self, cluster: &crate::types::structs::ManagedObjectReference, entity_type: Option<&str>, metric: Option<&str>) -> Result<Option<Vec<crate::types::structs::VsanDiagnosticsThreshold>>> {
        let input = crate::mo::vsan_diagnostics_system::VsanGetThresholdsRequestType {cluster, entity_type, metric, };
        let bytes_opt = self.client.invoke_optional("vsan", "VsanDiagnosticsSystem", &self.mo_id, "VsanGetThresholds", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Query the completed diagnostics instances by the given query spec.
    ///
    /// ## Parameters:
    ///
    /// ### query_spec
    /// The spec for instance query.
    ///
    /// ### cluster
    /// The cluster where the diagnostics is performed, ignored when
    /// calling against ESXi hosts.
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// The list of the completed diagnostics instances.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if the query spec is not valid.
    /// 
    /// ***VsanFault***: if the caller doesn't have the required privilege or if
    /// the vSAN performance service is disabled.
    #[inline]
    pub fn query_io_diagnostics_instances(&self, query_spec: &crate::types::structs::VsanIoDiagnosticsInstanceQuerySpec, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<Option<Vec<crate::types::structs::VsanIoDiagnosticsInstance>>> {
        let input = crate::mo::vsan_diagnostics_system::QueryIoDiagnosticsInstancesRequestType {query_spec, cluster, };
        let bytes_opt = self.client.invoke_optional("vsan", "VsanDiagnosticsSystem", &self.mo_id, "QueryIODiagnosticsInstances", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Query the IO diagnostics stats according to the given diagnostics instance
    /// name.
    ///
    /// ## Parameters:
    ///
    /// ### instance_name
    /// The completed diagnostics instance name.
    ///
    /// ### cluster
    /// The cluster where the diagnostics is performed.
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// The diagnostics stats.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if the given diagnostics instance name represent a
    /// running instance.
    /// 
    /// ***VsanFault***: if the caller doesn't have the required privilege or if
    /// the vSAN performance service is disabled.
    #[inline]
    pub fn query_io_diagnostics_stats(&self, instance_name: &str, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<Option<Vec<crate::types::structs::VsanIoDiagnosticsTargetStats>>> {
        let input = crate::mo::vsan_diagnostics_system::QueryIoDiagnosticsStatsRequestType {instance_name, cluster, };
        let bytes_opt = self.client.invoke_optional("vsan", "VsanDiagnosticsSystem", &self.mo_id, "QueryIODiagnosticsStats", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get the latest network events that triggered network alarms.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster where the network diagnostics is performed.
    /// 
    /// Refers instance of *ComputeResource*.
    ///
    /// ### host
    /// Get only for the specified host.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// vim.cluster.VsanNetworkDiagnostics\[\]
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn vsan_query_network_diagnostics(&self, cluster: &crate::types::structs::ManagedObjectReference, host: Option<&crate::types::structs::ManagedObjectReference>) -> Result<Option<Vec<crate::types::structs::VsanNetworkDiagnostics>>> {
        let input = crate::mo::vsan_diagnostics_system::VsanQueryNetworkDiagnosticsRequestType {cluster, host, };
        let bytes_opt = self.client.invoke_optional("vsan", "VsanDiagnosticsSystem", &self.mo_id, "VsanQueryNetworkDiagnostics", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Remove the IO trip analyzer recurrence(s) with the given name(s).
    /// 
    /// ***Required privileges:*** Global.Diagnostics
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster on which the IO trip analyzer scheduler is
    /// configured.
    /// 
    /// Refers instance of *ComputeResource*.
    ///
    /// ### names
    /// The name(s) of the IO trip analyzer recurrence(s) to be
    /// removed.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the recurrence(s) name(s) not found.
    /// 
    /// ***VsanFault***: if internal vSAN error hit.
    #[inline]
    pub fn remove_io_trip_analyzer_recurrences(&self, cluster: &crate::types::structs::ManagedObjectReference, names: &[String]) -> Result<()> {
        let input = crate::mo::vsan_diagnostics_system::RemoveIoTripAnalyzerRecurrencesRequestType {cluster, names, };
        self.client.invoke_void("vsan", "VsanDiagnosticsSystem", &self.mo_id, "RemoveIOTripAnalyzerRecurrences", Some(&input))
    }
    /// Set the threshold.
    /// 
    /// The "entityType" and "metric" of the new threshold must be in current
    /// supported list (see *VsanDiagnosticsThreshold.entityType*),
    /// or fault "vmodl.fault.InvalidArgument" will be raised.
    /// If "yellow" or "red" value is "0" or not set in the new threshold, the
    /// existing "yellow" or "red" value of current threshold setting will keep
    /// unchanged.
    /// 
    /// ***Required privileges:*** Global.Diagnostics
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster where the threshold is to set to
    /// 
    /// Refers instance of *ComputeResource*.
    ///
    /// ### thresholds
    /// The new threshold value to set
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn vsan_set_thresholds(&self, cluster: &crate::types::structs::ManagedObjectReference, thresholds: Option<&[crate::types::structs::VsanDiagnosticsThreshold]>) -> Result<()> {
        let input = crate::mo::vsan_diagnostics_system::VsanSetThresholdsRequestType {cluster, thresholds, };
        self.client.invoke_void("vsan", "VsanDiagnosticsSystem", &self.mo_id, "VsanSetThresholds", Some(&input))
    }
    /// Set the policy of the vSAN namespace object that hold the vSAN trace files.
    /// 
    /// The cluster parameter is ignored if called on ESXi.
    /// Profile can be:
    /// - VirtualMachineDefinedProfileSpec where profileId is an empty string and
    ///   instead the profileData is set for extensionKey 'com.vmware.vim.sps'. In this
    ///   case the objectData field can be either the vSAN expression format, or a SPBM
    ///   XML string.
    ///   
    ///   
    /// If no profile is supplied, a default profile with hostFailuresToTolerate
    /// setting will be used.
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// vSAN cluster. Ignored if called against host.
    /// 
    /// ***Required privileges:*** Global.Settings
    /// 
    /// Refers instance of *ComputeResource*.
    ///
    /// ### trace_object_uuid
    /// -
    ///
    /// ### profile
    /// See above description for all possible options.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if no ESXi host could be contacted to perform the operation
    /// when called against vCenter.
    /// 
    /// ***VsanFault***: if the caller doesn't have the required privilege
    #[inline]
    pub fn vsan_set_trace_object_policy(&self, cluster: Option<&crate::types::structs::ManagedObjectReference>, trace_object_uuid: &str, profile: Option<&dyn crate::types::traits::VirtualMachineProfileSpecTrait>) -> Result<bool> {
        let input = crate::mo::vsan_diagnostics_system::VsanSetTraceObjectPolicyRequestType {cluster, trace_object_uuid, profile, };
        let bytes = self.client.invoke("vsan", "VsanDiagnosticsSystem", &self.mo_id, "VsanSetTraceObjectPolicy", Some(&input))?;
        let result: bool = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Start IO diagnostics task against the given targets running on vSAN datastore.
    /// 
    /// It's not supported to run multiple diagnostics tasks at the same time. You
    /// need either cancel the running task or wait until it completes before
    /// starting a new diagnostics task.
    ///
    /// ## Parameters:
    ///
    /// ### targets
    /// The targets to run the diagnostics.
    ///
    /// ### cluster
    /// The cluster where the targets belong to, ignored when calling
    /// against ESXi hosts.
    /// 
    /// ***Required privileges:*** Global.Diagnostics
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ### duration
    /// The duration time in seconds to run diagnostics. The valid range
    /// is \[300, 3600\], default is 300.
    ///
    /// ## Returns:
    ///
    /// The task that runs the diagnostics.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if the targets are not valid.
    /// 
    /// ***NotSupported***: if there's already a running diagnostics task.
    /// 
    /// ***VsanFault***: if the caller doesn't have the required privilege or
    /// if the pre-check tests failed.
    #[inline]
    pub fn start_io_diagnostics_task(&self, targets: &[crate::types::structs::VsanIoDiagnosticsTarget], cluster: Option<&crate::types::structs::ManagedObjectReference>, duration: Option<i64>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_diagnostics_system::StartIoDiagnosticsTaskRequestType {targets, cluster, duration, };
        let bytes = self.client.invoke("vsan", "VsanDiagnosticsSystem", &self.mo_id, "StartIODiagnosticsTask", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
