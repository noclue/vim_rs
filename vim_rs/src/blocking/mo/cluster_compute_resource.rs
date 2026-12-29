use crate::blocking::Client;
use crate::core::client::Result;
/// The *ClusterComputeResource* data object aggregates the compute
/// resources of associated *HostSystem* objects into a single
/// compute resource for use by virtual machines.
/// 
/// The cluster services
/// such as HA (High Availability), DRS (Distributed Resource Scheduling),
/// and EVC (Enhanced vMotion Compatibility), enhance the utility of this
/// single compute resource.
/// 
/// Use the *Folder*.*Folder.CreateClusterEx* method
/// to create an instance of this object.
#[derive(Clone)]
pub struct ClusterComputeResource {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl ClusterComputeResource {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Opt out of the HCI workflow.
    /// 
    /// This operation is only allowed on a cluster
    /// that was created with the HCI workflow.
    /// When the cluster is created, but still unconfigured, the
    /// *workflowState*
    /// is "in\_progress". The AbandonHciWorkflow method may be called at any time before
    /// cluster configuration begins; it is not possible to abandon the workflow
    /// during the configuration procedure.
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn abandon_hci_workflow(&self) -> Result<()> {
        self.client.invoke_void("", "ClusterComputeResource", &self.mo_id, "AbandonHciWorkflow", None)
    }
    /// Adds a host to the cluster.
    /// 
    /// The hostname must be either an IP address, such as
    /// 192.168.0.1, or a DNS resolvable name. DNS names may be fully qualified names,
    /// such as host1.domain1.com, or a short name such as host1, providing host1 resolves
    /// to host1.domain1.com. The system uses DNS to resolve short names to fully qualified
    /// names. If the cluster supports nested resource pools and the user specifies the
    /// optional ResourcePool argument, then the host's root resource pool becomes the
    /// specified resource pool. The stand-alone host resource hierarchy is imported into
    /// the new nested resource pool.
    /// 
    /// If the cluster does not support nested resource pools, then the stand-alone host
    /// resource hierarchy is discarded and all virtual machines on the host are put
    /// under the cluster's root resource pool.
    /// 
    /// In addition to the Host.Inventory.AddHostToCluster and
    /// Resource.AssignVMToPool privileges, it requires System.View privilege on
    /// the VM folder that the VMs of the host will be placed on.
    /// 
    /// ***Required privileges:*** Host.Inventory.AddHostToCluster
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// Specifies the parameters needed to add a single host.
    ///
    /// ### as_connected
    /// Flag to specify whether or not the host should be connected
    /// immediately after it is added. The host will not be added if
    /// a connection attempt is made and fails.
    ///
    /// ### resource_pool
    /// the resource pool for the root resource pool from the host.
    /// 
    /// ***Required privileges:*** Resource.AssignVMToPool
    /// 
    /// Refers instance of *ResourcePool*.
    ///
    /// ### license
    /// Provide a licenseKey or licenseKeyType. See *LicenseManager*
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor the
    /// operation. The *info.result* property in the
    /// *Task* contains the newly added *HostSystem* upon
    /// success.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidLogin***: if "asConnected" is specified but authentication with the
    /// new host fails.
    /// 
    /// ***HostConnectFault***: if an error occurred when connecting to a host.
    /// Typically, a more specific subclass, such as AlreadyBeingManaged,
    /// is thrown.
    /// 
    /// ***AlreadyBeingManaged***: if the host is already being managed by a
    /// VirtualCenter server.
    /// 
    /// ***NotEnoughLicenses***: if no licenses are available to add this host.
    /// 
    /// ***NoHost***: if the host cannot be contacted.
    /// 
    /// ***NotSupportedHost***: if the host is running a software version that does
    /// not support clustering features. It may still be possible to add
    /// the host as a stand-alone host.
    /// 
    /// ***TooManyHosts***: if no additional hosts can be added to the cluster.
    /// 
    /// ***AgentInstallFailed***: if there is an error installing the VirtualCenter agent
    /// on the host.
    /// 
    /// ***AlreadyConnected***: if asConnected is true and the host is already
    /// connected to VirtualCenter.
    /// 
    /// ***SSLVerifyFault***: if the host certificate could not be authenticated
    /// 
    /// ***DuplicateName***: if another host in the same cluster has the name.
    /// 
    /// ***NoPermission***: if there are crypto keys to be sent to the host,
    /// but the user does not have Cryptographer.RegisterHost privilege
    /// on the Cluster.
    #[inline]
    pub fn add_host_task(&self, spec: &crate::types::structs::HostConnectSpec, as_connected: bool, resource_pool: Option<&crate::types::structs::ManagedObjectReference>, license: Option<&str>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cluster_compute_resource::AddHostRequestType {spec, as_connected, resource_pool, license, };
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "AddHost_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Applies a recommendation from the drsRecommendation or the
    /// recommendation list.
    /// 
    /// Each recommendation can be applied only
    /// once.
    /// 
    /// resource.applyRecommendation privilege is required if the recommendation
    /// is DRS migration or power management recommendations.
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// The key field of the DrsRecommendation or Recommendation.
    #[inline]
    pub fn apply_recommendation(&self, key: &str) -> Result<()> {
        let input = crate::mo::cluster_compute_resource::ApplyRecommendationRequestType {key, };
        self.client.invoke_void("", "ClusterComputeResource", &self.mo_id, "ApplyRecommendation", Some(&input))
    }
    /// Cancels a recommendation.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// The key field of the Recommendation.
    #[inline]
    pub fn cancel_recommendation(&self, key: &str) -> Result<()> {
        let input = crate::mo::cluster_compute_resource::CancelRecommendationRequestType {key, };
        self.client.invoke_void("", "ClusterComputeResource", &self.mo_id, "CancelRecommendation", Some(&input))
    }
    /// Configures the cluster.
    /// 
    /// This API requires Host.Inventory.EditCluster privilege on the cluster
    /// and the hosts; additional privileges might be required depending on the
    /// inputs.
    /// This operation is only allowed on a cluster that was created
    /// with the HCI workflow.
    /// Before calling this method, it is recommended that
    /// *ClusterComputeResource.ValidateHCIConfiguration* is
    /// invoked with the DvsProfile objects listed in
    /// *ClusterComputeResourceHCIConfigSpec.dvsProf* along with the hosts listed in
    /// *ClusterComputeResourceHostConfigurationInput* to validate that
    /// the desired network settings can be applied correctly.
    ///
    /// ## Parameters:
    ///
    /// ### cluster_spec
    /// Specification to configure the cluster,
    /// see *ClusterComputeResourceHCIConfigSpec*
    /// for details. The *DistributedVirtualSwitch* and
    /// *DistributedVirtualPortgroup* objects contained
    /// within the specification must be in the same datacenter as the
    /// cluster. Specify *ClusterComputeResourceHCIConfigSpec.vSanConfigSpec* only when
    /// vSan is enabled on the cluster.
    ///
    /// ### host_inputs
    /// Inputs to configure each host in the cluster,
    /// see *ClusterComputeResourceHostConfigurationInput*
    /// for details. Hosts in this list should be part of the cluster and
    /// should be in maintenance mode for them to be configured per
    /// specification. If this parameter is not specified, the API
    /// operates on all the hosts in the cluster. Hosts which were not
    /// configured due to not being in maintenance
    /// mode will be returned in *ClusterComputeResourceClusterConfigResult.failedHosts*.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to
    /// monitor the operation. The *TaskInfo.result* property
    /// in the *Task* contains a *ClusterComputeResourceClusterConfigResult*
    /// object, which upon completion will contain a list of hosts which
    /// were successfully configured and a list of hosts
    /// which could not be configured.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn configure_hci_task(&self, cluster_spec: &crate::types::structs::ClusterComputeResourceHciConfigSpec, host_inputs: Option<&[crate::types::structs::ClusterComputeResourceHostConfigurationInput]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cluster_compute_resource::ConfigureHciRequestType {cluster_spec, host_inputs, };
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "ConfigureHCI_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Destroys this object, deleting its contents and removing it from its parent
    /// folder (if any).
    /// 
    /// NOTE: The appropriate privilege must be held on the parent of the destroyed
    /// entity as well as the entity itself.
    /// This method can throw one of several exceptions. The exact set of exceptions
    /// depends on the kind of entity that is being removed. See comments for
    /// each entity for more information on destroy behavior.
    /// 
    /// ***Required privileges:*** Host.Inventory.DeleteCluster
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor the
    /// operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn destroy_task(&self) -> Result<crate::types::structs::ManagedObjectReference> {
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "Destroy_Task", None)?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Disable network boot support for this compute resource.
    /// 
    /// This configuration can be modified only when the compute resource is
    /// empty i.e. there are no hosts in it.
    /// 
    /// ***Since:*** vSphere API Release 9.0.0.0
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor
    /// the operation progress and result.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn disable_network_boot_task(&self) -> Result<crate::types::structs::ManagedObjectReference> {
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "DisableNetworkBoot_Task", None)?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Enable network boot in the specified mode for this compute resource.
    /// 
    /// Supported values are enumerated in
    /// *ComputeResourceNetworkBootMode_enum*. This configuration can be
    /// modified only when the compute resource is empty i.e. there are no hosts
    /// in it or during compute resource creation. In addition transition to some
    /// network boot mode(s) may be restricted depending on the current state of
    /// the compute resource.
    /// 
    /// ***Since:*** vSphere API Release 9.0.0.0
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    ///
    /// ## Parameters:
    ///
    /// ### network_boot_mode
    /// -
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor
    /// the operation progress and result.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn enable_network_boot_task(&self, network_boot_mode: &str) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cluster_compute_resource::EnableNetworkBootRequestType {network_boot_mode, };
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "EnableNetworkBoot_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// The API takes a list of hosts in the cluster as input, and
    /// returns a list of hosts in "ClusterMaintenanceResult" that the
    /// server can successfully evacuate given the existing
    /// constraints in the cluster, such as HA, FT, Vmotion
    /// compatibility, reservations, affinity rules, etc.
    /// 
    /// The client is allowed to pass all hosts in the cluster to the
    /// API, even though all of them cannot enter maintenance mode at
    /// the same time. The list returned from the API contains the
    /// largest number of hosts that the server can evacuate
    /// simultaneously. The client can then request to enter each host
    /// in the returned list into maintenance mode.
    /// The client can specify an integer "DemandCapacityRatioTarget"
    /// option in the "option" parameter. The allowed values of the
    /// option range from 40 to 200, and the default value is 100. This
    /// option controls how much resource overcommitment the server
    /// should make in consolidating the VMs onto fewer hosts. A value
    /// of 100 means the server will keep the same amount of powered-on
    /// capacity as the current VM demands. A value less than 100 means
    /// undercommitted resources. A value greater than 100 means
    /// overcommitted resources.
    /// The hosts are recommended based on the inventory at the time of
    /// the API invocation. It is not guaranteed that the actual
    /// enter-maintenance tasks on the hosts will succeed, if the
    /// inventory changes after the API returns, or if vmotions fail
    /// due to unexpected conditions. For possible exceptions thrown
    /// by the necessary relocate operations, see
    /// *VirtualMachine.MigrateVM_Task*.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// The array of hosts to put into maintenance mode.
    /// 
    /// ***Required privileges:*** Host.Config.Maintenance
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ### option
    /// An array of *OptionValue*
    /// options for this query. The specified options override the
    /// advanced options in *ClusterDrsConfigInfo*.
    ///
    /// ### info
    /// ***Since:*** vSphere API Release 8.0.3.0
    ///
    /// ## Returns:
    ///
    /// A *ClusterEnterMaintenanceResult* object,
    /// which consists of an array of recommendations for hosts that
    /// can be evacuated and an array of faults for hosts that cannot
    /// be evacuated.
    #[inline]
    pub fn cluster_enter_maintenance_mode(&self, host: &[crate::types::structs::ManagedObjectReference], option: Option<&[Box<dyn crate::types::traits::OptionValueTrait>]>, info: Option<&crate::types::structs::ClusterComputeResourceMaintenanceInfo>) -> Result<crate::types::structs::ClusterEnterMaintenanceResult> {
        let input = crate::mo::cluster_compute_resource::ClusterEnterMaintenanceModeRequestType {host, option, info, };
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "ClusterEnterMaintenanceMode", Some(&input))?;
        let result: crate::types::structs::ClusterEnterMaintenanceResult = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// A managed object that controls Enhanced vMotion Compatibility mode for
    /// this cluster.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Returns:
    ///
    /// Refers instance of *ClusterEVCManager*.
    #[inline]
    pub fn evc_manager(&self) -> Result<Option<crate::types::structs::ManagedObjectReference>> {
        let bytes_opt = self.client.invoke_optional("", "ClusterComputeResource", &self.mo_id, "EvcManager", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Extend an existing HCI cluster.
    /// 
    /// This API requires Host.Inventory.EditCluster privilege on the cluster
    /// and the hosts, additional privileges might be required depending on the
    /// inputs.
    ///
    /// ## Parameters:
    ///
    /// ### host_inputs
    /// Inputs to configure specified set of hosts in the
    /// cluster. See
    /// *ClusterComputeResourceHostConfigurationInput*
    /// for details. Hosts in this list should be part of the cluster and
    /// should be in maintenance mode for them to be configured per
    /// specification. Hosts which were not configured due to not
    /// being in maintenance mode will be returned in
    /// *ClusterComputeResourceClusterConfigResult.failedHosts*. Specify
    /// *ClusterComputeResourceHostConfigurationInput.hostVmkNics* only if *dvsSetting*
    /// is set.
    ///
    /// ### v_san_config_spec
    /// Specification to configure vSAN on specified set of
    /// hosts. See vim.vsan.ReconfigSpec for details. This parameter
    /// should be specified only when vSan is enabled on the cluster.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to
    /// monitor the operation. The *TaskInfo.result* property
    /// in the *Task* contains a *ClusterComputeResourceClusterConfigResult*
    /// object, which upon successful completion would contain the list
    /// of hosts which couldn't be configured and a list of hosts which
    /// were successfully configured. This API can be called only after
    /// the cluster is configured using *ClusterComputeResource.ConfigureHCI_Task* and requires
    /// *ClusterComputeResourceHCIConfigInfo.workflowState* to be "done".
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn extend_hci_task(&self, host_inputs: Option<&[crate::types::structs::ClusterComputeResourceHostConfigurationInput]>, v_san_config_spec: Option<&dyn crate::types::traits::SddcBaseTrait>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cluster_compute_resource::ExtendHciRequestType {host_inputs, v_san_config_spec, };
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "ExtendHCI_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Finds all enabled and disabled VM-VM Affinity and Anti-Affinity rules,
    /// involving the given Virtual Machine.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// The vm whose rules need to be looked up.
    /// 
    /// Refers instance of *VirtualMachine*.
    #[inline]
    pub fn find_rules_for_vm(&self, vm: &crate::types::structs::ManagedObjectReference) -> Result<Option<Vec<Box<dyn crate::types::traits::ClusterRuleInfoTrait>>>> {
        let input = crate::mo::cluster_compute_resource::FindRulesForVmRequestType {vm, };
        let bytes_opt = self.client.invoke_optional("", "ClusterComputeResource", &self.mo_id, "FindRulesForVm", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// This API can be invoked to get the current CPU, memory and storage usage
    /// in the cluster.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Returns:
    ///
    /// An instance of ResourceUsageSummary with following information:
    /// 1. cpuCapacityMHz: Sum of CPU capacity of all the available hosts in the
    ///    cluster in MHz.
    /// 2. cpuUsedMHz: Sum of CPU consumed in all the available hosts in the cluster
    ///    in MHz.
    /// 3. memCapacityMB: Sum of memory capacity of all the available hosts in the
    ///    cluster in MB.
    /// 4. memUsedMB: Sum of memory consumed in all the available hosts in this
    ///    cluster in MB.
    /// 5. storageCapacityMB: Total storage capacity of all the accessible datastores
    ///    in this cluster.
    /// 6. storageUsedMB: Total storage consumed in all the accessible datastores in
    ///    this cluster.
    #[inline]
    pub fn get_resource_usage(&self) -> Result<crate::types::structs::ClusterResourceUsageSummary> {
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "GetResourceUsage", None)?;
        let result: crate::types::structs::ClusterResourceUsageSummary = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Deprecated as of vSphere 9.0 with no replacement. In a future release
    /// of vSphere, the vCLS functionality will be disabled, vCLS
    /// system VMs will be deleted, and vCLS APIs will be removed.
    /// 
    /// Retrieve all the datastores that are either listed in
    /// *ClusterSystemVMsConfigInfo.notAllowedDatastores* or are
    /// tagged with a category from
    /// *ClusterSystemVMsConfigInfo.dsTagCategoriesToExclude*.
    /// 
    /// ***Since:*** vSphere API Release 7.0.3.0
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Returns:
    ///
    /// a list of restricted datastores.
    /// 
    /// Refers instances of *Datastore*.
    #[inline]
    pub fn get_system_v_ms_restricted_datastores(&self) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let bytes_opt = self.client.invoke_optional("", "ClusterComputeResource", &self.mo_id, "GetSystemVMsRestrictedDatastores", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Moves an existing host into a cluster.
    /// 
    /// The host must be part of the same
    /// datacenter, and if the host is part of a cluster, the host must be in maintenance
    /// mode.
    /// 
    /// If the host is a stand-alone host, the stand-alone ComputeResource is removed
    /// as part of this operation.
    /// 
    /// All virtual machines associated with the host, regardless of whether or not they
    /// are running, are moved with the host into the cluster. If there are virtual
    /// machines that should not be moved, then migrate those virtual machines off the
    /// host before initiating this operation.
    /// 
    /// If the host is a stand-alone host, the cluster supports nested resource pools,
    /// and the user specifies the optional resourcePool argument, then the stand-alone
    /// host's root resource pool becomes the specified resource pool and the stand-alone
    /// host resource hierarchy is imported into the new nested resource pool. If the
    /// cluster does not support nested resource pools or the resourcePool argument is not
    /// specified, then the stand-alone host resource hierarchy is ignored.
    /// 
    /// vSphere Lifecycle Manager baselines (previously called vSphere Update
    /// Manager VUM) is
    /// <a href="https://kb.vmware.com/s/article/89519">deprecated</a> in vCenter 8.0.
    /// You can instead manage the lifecycle of the hosts in your environment by using vSphere
    /// Lifecycle Manager images (vLCM). A host moved from image managed cluster to baseline
    /// managed cluster will become baseline managed.
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// The list of hosts to move into the cluster.
    /// 
    /// ***Required privileges:*** Host.Inventory.MoveHost
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ### resource_pool
    /// The resource pool to match the root resource pool of
    /// stand-alone hosts. This argument has no effect if the host is part of a
    /// cluster.
    /// 
    /// Refers instance of *ResourcePool*.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor the
    /// operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***NotSupportedHost***: if the host is running a software version that does
    /// not support clustering.
    /// 
    /// ***TooManyHosts***: if no additional hosts can be added to the cluster.
    /// 
    /// ***InvalidArgument***: if the host is not a part of the same datacenter as
    /// the cluster or if the specified resource pool is not part of the cluster
    /// or if the source and destination clusters are the same.
    /// 
    /// ***InvalidState***: if a host is already part of a cluster and is not in
    /// maintenance mode.
    #[inline]
    pub fn move_host_into_task(&self, host: &crate::types::structs::ManagedObjectReference, resource_pool: Option<&crate::types::structs::ManagedObjectReference>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cluster_compute_resource::MoveHostIntoRequestType {host, resource_pool, };
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "MoveHostInto_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Moves an existing host into a cluster.
    /// 
    /// The host must be part of the same
    /// datacenter, and if the host is part of a cluster, the host must be in maintenance
    /// mode.
    /// 
    /// If the host is part of a stand-alone ComputeResource, then the stand-alone
    /// ComputeResource is removed as part of this operation.
    /// 
    /// All virtual machines associated with a host, regardless of whether or not they
    /// are running, are moved with the host into the cluster. If there are virtual
    /// machines that should not be moved, then migrate those virtual machines off the
    /// host before initiating this operation.
    /// 
    /// For stand-alone hosts, the host resource pool hierarchy is discarded in this call.
    /// To preserve a host resource pools from a stand-alone host, call moveHostInt,
    /// specifying an optional resource pool. This operation is transactional only with
    /// respect to each individual host. Hosts in the set are moved sequentially and are
    /// committed, one at a time. If a failure is detected, then the method terminates
    /// with an exception. Since hosts are moved one at a time, if this operation fails
    /// while in the process of moving multiple hosts, some hosts are left unmoved.
    /// 
    /// vSphere Lifecycle Manager baselines (previously called vSphere Update
    /// Manager VUM) is
    /// <a href="https://kb.vmware.com/s/article/89519">deprecated</a> in vCenter 8.0.
    /// You can instead manage the lifecycle of the hosts in your environment by using vSphere
    /// Lifecycle Manager images (vLCM). A host moved from image managed cluster to baseline
    /// managed cluster will become baseline managed.
    /// 
    /// In addition to the privileges mentioned, the user must also hold
    /// Host.Inventory.EditCluster on the host's source ComputeResource object.
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// The list of hosts to move into the cluster.
    /// 
    /// ***Required privileges:*** Host.Inventory.MoveHost
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor the
    /// operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***NotSupportedHost***: if the host is running a software version that does
    /// not support clustering features.
    /// 
    /// ***TooManyHosts***: if no additional hosts can be added to the cluster.
    /// 
    /// ***InvalidArgument***: if one of the hosts is not part of the same datacenter
    /// as the cluster.
    /// 
    /// ***InvalidState***: if a host is already part of a cluster and is not in
    /// maintenance mode.
    /// 
    /// ***DuplicateName***: if the host is already in the cluster
    /// 
    /// ***DisallowedOperationOnFailoverHost***: if the host is being moved
    /// from a cluster and was configured as a failover host in that
    /// cluster. See *ClusterFailoverHostAdmissionControlPolicy*.
    #[inline]
    pub fn move_into_task(&self, host: &[crate::types::structs::ManagedObjectReference]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cluster_compute_resource::MoveIntoRequestType {host, };
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "MoveInto_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// This method returns a *PlacementResult* object.
    /// 
    /// This API can be invoked to ask DRS for a set of recommendations
    /// for moving a virtual machine and its virtual disks into a cluster.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### placement_spec
    /// Specification for placing a virtual machine
    /// and its virtual disks
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: if invoked on a DRS disabled cluster.
    /// 
    /// ***InvalidArgument***: in case of errors in the input "placementSpec".
    /// The API can be used for either intra-vCenter migration or
    /// cross-vCenter migration, with different requirements for the
    /// PlacementSpec.
    ///   For intra-vCenter migration, the requirements for PlacementSpec are:
    /// - PlacementSpec.vm is required.
    /// - PlacementSpec.relocateSpec can be used to optionally specify the
    ///   target host, target datastore, or target resource pool for the migration.
    /// - PlacementSpec.hosts can be used to optionally specify a list of
    ///   compatible hosts for the incoming virtual machine. If this list is empty,
    ///   all hosts in the cluster will be considered for placement.
    /// - PlacementSpec.datastores can be used to optionally specify a list of
    ///   compatible datastores for the incoming virtual machine. If this list is
    ///   empty, all datastores connected to the hosts in the cluster will be
    ///   considered for placement.
    /// - PlacementSpec.storagePods can be used to optionally specify a list of
    ///   compatible datastore clusters for the incoming virtual machine. If this
    ///   list is empty, all datastores connected to the hosts in the cluster will
    ///   be considered for placement.
    /// <!-- -->
    ///   For cross-vCenter migration, the requirements for PlacementSpec are:
    /// - PlacementSpec.configSpec is required. Within the ConfigSpec, the
    ///   following elements are required if PlacementSpec.relocateSpec.host is
    ///   empty: version, cpuAllocation, memoryAllocation, numCPUs, memoryMB;
    ///   additionally, the following elements of the ConfigSpec are required if
    ///   PlacementSpec.relocateSpec.datastore is empty: files, swapPlacement,
    ///   deviceChange.
    /// - PlacementSpec.relocateSpec can be used to optionally specify the
    ///   target host, target datastore, or target resource pool for the migration.
    /// - PlacementSpec.hosts is required, if PlacementSpec.relocateSpec.host is
    ///   empty; otherwise, the selected hosts in the PlacementResult are not
    ///   guaranteed to be compatible with the incoming virtual machine.
    /// - PlacementSpec.datastores is required, if PlacementSpec.relocateSpec.datastore
    ///   is empty; otherwise, the selected datastores in the PlacementResult are
    ///   not guaranteed to be compatible with the incoming virtual machine.
    #[inline]
    pub fn place_vm(&self, placement_spec: &crate::types::structs::PlacementSpec) -> Result<crate::types::structs::PlacementResult> {
        let input = crate::mo::cluster_compute_resource::PlaceVmRequestType {placement_spec, };
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "PlaceVm", Some(&input))?;
        let result: crate::types::structs::PlacementResult = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Deprecated as of VI API 2.5, use *Datacenter.PowerOnMultiVM_Task*.
    /// *ClusterComputeResource.RecommendHostsForVm* cannot make any recommendations if DRS cannot
    /// find the specified host in the cluster.
    /// With *Datacenter.PowerOnMultiVM_Task*, DRS attempts to migrate virtual machines
    /// and power on hosts in standby mode, given the same conditions.
    /// 
    /// Gets a recommendation for where to power on, resume, revert
    /// from powered-off state to powered on state, or to migrate a
    /// specific virtual machine.
    /// 
    /// If no host is found, an empty list is
    /// returned.
    /// 
    /// The type of operation is implied by the state of the virtual machine. Returned
    /// hosts are intended for power-on or resume if the virtual machine is powered-off or
    /// suspended. However, if the virtual machine is powered-on, the request is assumed
    /// to be for migrating a virtual machine into a DRS enabled cluster. In that case,
    /// the ResourcePool argument should be specified and the ResourcePool and the virtual
    /// machine cannot be in the same cluster.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Specifies the virtual machine for which the user is requesting a
    /// recommendations.
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### pool
    /// Specifies the ResourcePool into which the virtual machine is to be
    /// migrated. If the virtual machine is powered-on, this argument must be
    /// specified and it is relevant only when the virtual machine is
    /// powered-on. This ResourcePool cannot be in the same cluster as the
    /// virtual machine.
    /// 
    /// Refers instance of *ResourcePool*.
    ///
    /// ## Returns:
    ///
    /// An array of HostRecommendation ordered by their rating.
    #[inline]
    pub fn recommend_hosts_for_vm(&self, vm: &crate::types::structs::ManagedObjectReference, pool: Option<&crate::types::structs::ManagedObjectReference>) -> Result<Option<Vec<crate::types::structs::ClusterHostRecommendation>>> {
        let input = crate::mo::cluster_compute_resource::RecommendHostsForVmRequestType {vm, pool, };
        let bytes_opt = self.client.invoke_optional("", "ClusterComputeResource", &self.mo_id, "RecommendHostsForVm", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Deprecated as of VI API 2.5, use *ComputeResource.ReconfigureComputeResource_Task*.
    /// 
    /// Reconfigures a cluster.
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// A set of configuration changes to apply to the cluster. The
    /// specification can be a complete set of changes or a partial set of
    /// changes, applied incrementally.
    ///
    /// ### modify
    /// Flag to specify whether the specification ("spec") should
    /// be applied incrementally. If "modify" is false and the
    /// operation succeeds, then the configuration of the cluster
    /// matches the specification exactly; in this case any unset
    /// portions of the specification will result in unset or
    /// default portions of the configuration.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor the
    /// operation.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn reconfigure_cluster_task(&self, spec: &crate::types::structs::ClusterConfigSpec, modify: bool) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cluster_compute_resource::ReconfigureClusterRequestType {spec, modify, };
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "ReconfigureCluster_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Change the compute resource configuration.
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// A set of configuration changes to apply to the compute resource.
    /// The specification can be a complete set of changes or a partial
    /// set of changes, applied incrementally. When invoking
    /// reconfigureEx on a cluster, this argument may be a
    /// *ClusterConfigSpecEx* object.
    ///
    /// ### modify
    /// Flag to specify whether the specification ("spec") should
    /// be applied incrementally. If "modify" is false and the
    /// operation succeeds, then the configuration of the cluster
    /// matches the specification exactly; in this case any unset
    /// portions of the specification will result in unset or
    /// default portions of the configuration.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor
    /// the operation.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn reconfigure_compute_resource_task(&self, spec: &dyn crate::types::traits::ComputeResourceConfigSpecTrait, modify: bool) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cluster_compute_resource::ReconfigureComputeResourceRequestType {spec, modify, };
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "ReconfigureComputeResource_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Make DRS invoke again and return a new list of recommendations.
    /// 
    /// Concurrent "refresh" requests may be combined together and trigger only
    /// one DRS invocation.
    /// 
    /// The recommendations generated is stored at *ClusterComputeResource.recommendation*.
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    #[inline]
    pub fn refresh_recommendation(&self) -> Result<()> {
        self.client.invoke_void("", "ClusterComputeResource", &self.mo_id, "RefreshRecommendation", None)
    }
    /// Reload the entity state.
    /// 
    /// Clients only need to call this method
    /// if they changed some external state that affects the service
    /// without using the Web service interface to perform the change.
    /// For example, hand-editing a virtual machine configuration file
    /// affects the configuration of the associated virtual machine but
    /// the service managing the virtual machine might not monitor the
    /// file for changes. In this case, after such an edit, a client
    /// would call "reload" on the associated virtual machine to ensure
    /// the service and its clients have current data for the
    /// virtual machine.
    /// 
    /// ***Required privileges:*** System.Read
    #[inline]
    pub fn reload(&self) -> Result<()> {
        self.client.invoke_void("", "ClusterComputeResource", &self.mo_id, "Reload", None)
    }
    /// Renames this managed entity.
    /// 
    /// Any % (percent) character used in this name parameter
    /// must be escaped, unless it is used to start an escape
    /// sequence. Clients may also escape any other characters in
    /// this name parameter.
    /// 
    /// See also *ManagedEntity.name*.
    /// 
    /// ***Required privileges:*** Host.Inventory.RenameCluster
    ///
    /// ## Parameters:
    ///
    /// ### new_name
    /// -
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor the
    /// operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***DuplicateName***: If another object in the same folder has the target name.
    /// 
    /// ***InvalidName***: If the new name is not a valid entity name.
    #[inline]
    pub fn rename_task(&self, new_name: &str) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::cluster_compute_resource::RenameRequestType {new_name, };
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "Rename_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Retrieve DAS advanced runtime info for this cluster.
    /// 
    /// ***Required privileges:*** System.Read
    #[inline]
    pub fn retrieve_das_advanced_runtime_info(&self) -> Result<Option<Box<dyn crate::types::traits::ClusterDasAdvancedRuntimeInfoTrait>>> {
        let bytes_opt = self.client.invoke_optional("", "ClusterComputeResource", &self.mo_id, "RetrieveDasAdvancedRuntimeInfo", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Set the desired encryption mode and host key for the cluster.
    /// 
    /// The cryptoMode parameter can be used to set crypto mode policy for the
    /// cluster.
    /// 
    /// The desired host key of the cluster can also be specified optionally
    /// using the policy parameter.
    /// 
    /// ***Required privileges:*** Cryptographer.RegisterHost
    ///
    /// ## Parameters:
    ///
    /// ### crypto_mode
    /// The encryption mode for the cluster.
    /// See *ClusterCryptoConfigInfoCryptoMode_enum* for
    /// supported values. An empty string is treated as a valid
    /// input and will be interpreted as
    /// *onDemand*.
    ///
    /// ### policy
    /// The encryption mode policy for the cluster. When no policy
    /// is specified, host keys will be automatically generated
    /// using the current default key provider.
    /// 
    /// ***Since:*** vSphere API Release 8.0.3.0
    ///
    /// ## Errors:
    ///
    /// ***InvalidRequest***: if the interface is not implemented.
    /// 
    /// ***InvalidArgument***: if one of the parameters is invalid.
    #[inline]
    pub fn set_crypto_mode(&self, crypto_mode: &str, policy: Option<&crate::types::structs::ClusterComputeResourceCryptoModePolicy>) -> Result<()> {
        let input = crate::mo::cluster_compute_resource::SetCryptoModeRequestType {crypto_mode, policy, };
        self.client.invoke_void("", "ClusterComputeResource", &self.mo_id, "SetCryptoMode", Some(&input))
    }
    /// Assigns a value to a custom field.
    /// 
    /// The setCustomValue method requires
    /// whichever updatePrivilege is defined as one of the
    /// *CustomFieldDef.fieldInstancePrivileges*
    /// for the CustomFieldDef whose value is being changed.
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// The name of the field whose value is to be updated.
    ///
    /// ### value
    /// Value to be assigned to the custom field.
    #[inline]
    pub fn set_custom_value(&self, key: &str, value: &str) -> Result<()> {
        let input = crate::mo::cluster_compute_resource::SetCustomValueRequestType {key, value, };
        self.client.invoke_void("", "ClusterComputeResource", &self.mo_id, "setCustomValue", Some(&input))
    }
    /// Stamp all rules in the cluster with ruleUuid.
    /// 
    /// If a rule has ruleUuid field set, and it has a value, leave it untouched.
    /// If rule's ruleUuid field is unset, generate a UUID and stamp the rule.
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    #[inline]
    pub fn stamp_all_rules_with_uuid_task(&self) -> Result<crate::types::structs::ManagedObjectReference> {
        let bytes = self.client.invoke("", "ClusterComputeResource", &self.mo_id, "StampAllRulesWithUuid_Task", None)?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Validate HCI configuration in pre-configure and post-configure use-cases.
    /// 1. pre-configure use-case: Validates the HCI configuration to be applied on
    ///    the cluster. A successful validation in this case means the HCIConfigSpec
    ///    can be applied without errors on the cluster using
    ///    *ClusterComputeResource.ConfigureHCI_Task* or
    ///    *ClusterComputeResource.ExtendHCI_Task*  
    ///    These are the things the API validates:
    ///    1. When providing a set of physical adapters in the
    ///       *ClusterComputeResourceHCIConfigSpec.dvsProf* argument,
    ///       the API validates that all the adapters should be present on all the
    ///       hosts to be validated. The adapters should either be unmapped or mapped
    ///       to the same vSwitch across hosts. In addition to this, if the adapters
    ///       are connected to a *DistributedVirtualSwitch*, it should be
    ///       exactly the same way as specified in the
    ///       *ClusterComputeResourceHCIConfigSpec.dvsProf* or in the
    ///       *ClusterComputeResourceHCIConfigInfo.dvsSetting*.
    ///    2. The API will also validate that the ESXi versions of the hosts are
    ///       compatible with the version of the *DistributedVirtualSwitch*
    ///       being created.
    /// 2. post-configure case: Validate the cluster has been configured correctly
    ///    as per the *ClusterComputeResourceHCIConfigInfo* for the
    ///    cluster. In this case, the API should be invoked with both params omitted
    ///    as the intent is to validate all hosts in the cluster using the existing
    ///    *ClusterComputeResourceHCIConfigInfo*
    ///    
    /// ***Required privileges:*** System.Read
    ///
    /// ## Parameters:
    ///
    /// ### hci_config_spec
    /// The *ClusterComputeResourceHCIConfigSpec*
    /// to be used for validating the hosts. If not specified, the
    /// existing *ClusterComputeResourceHCIConfigInfo* of the
    /// cluster will be used.  
    /// Note:- This param must be omitted for post-configure validation.
    ///
    /// ### hosts
    /// The set of hosts to be validated. If not specified, the set
    /// of existing hosts in the cluster will be used.  
    /// Note:- This param must be omitted for post-configure validation.
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// A list of configuration errors. A non-empty list indicates
    /// validation has failed.
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn validate_hci_configuration(&self, hci_config_spec: Option<&crate::types::structs::ClusterComputeResourceHciConfigSpec>, hosts: Option<&[crate::types::structs::ManagedObjectReference]>) -> Result<Option<Vec<Box<dyn crate::types::traits::ClusterComputeResourceValidationResultBaseTrait>>>> {
        let input = crate::mo::cluster_compute_resource::ValidateHciConfigurationRequestType {hci_config_spec, hosts, };
        let bytes_opt = self.client.invoke_optional("", "ClusterComputeResource", &self.mo_id, "ValidateHCIConfiguration", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// The set of actions that have been performed recently.
    #[inline]
    pub fn action_history(&self) -> Result<Option<Vec<crate::types::structs::ClusterActionHistory>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "actionHistory")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Whether alarm actions are enabled for this entity.
    /// 
    /// True if enabled; false otherwise.
    /// 
    /// ***Required privileges:*** System.Read
    #[inline]
    pub fn alarm_actions_enabled(&self) -> Result<Option<bool>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "alarmActionsEnabled")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// List of custom field definitions that are valid for the object's type.
    /// 
    /// The fields are sorted by *CustomFieldDef.name*.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn available_field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "availableField")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Current configuration issues that have been detected for this entity.
    /// 
    /// Typically,
    /// these issues have already been logged as events. The entity stores these
    /// events as long as they are still current. The
    /// *configStatus* property provides an overall status
    /// based on these events.
    #[inline]
    pub fn config_issue(&self) -> Result<Option<Vec<crate::types::structs::Event>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "configIssue")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Flag indicating whether or not desired configuration
    /// management platform is enabled on the compute resource.
    /// 
    /// This property can be set only at the time of creation or through the
    /// *ComputeResource.EnableConfigurationManagement* method.
    /// 
    /// ***Since:*** vSphere API Release 8.0.0.0
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn config_manager_enabled(&self) -> Result<Option<bool>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "configManagerEnabled")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// The configStatus indicates whether or not the system has detected a configuration
    /// issue involving this entity.
    /// 
    /// For example, it might have detected a
    /// duplicate IP address or MAC address, or a host in a cluster
    /// might be out of compliance. The meanings of the configStatus values are:
    /// - red: A problem has been detected involving the entity.
    /// - yellow: A problem is about to occur or a transient condition
    ///   has occurred (For example, reconfigure fail-over policy).
    /// - green: No configuration issues have been detected.
    /// - gray: The configuration status of the entity is not being monitored.
    ///   
    /// A green status indicates only that a problem has not been detected;
    /// it is not a guarantee that the entity is problem-free.
    /// 
    /// The *configIssue* property contains a list of the
    /// problems that have been detected.
    /// In releases after vSphere API 5.0, vSphere Servers might not
    /// generate property collector update notifications for this property.
    /// To obtain the latest value of the property, you can use
    /// PropertyCollector methods RetrievePropertiesEx or WaitForUpdatesEx.
    /// If you use the PropertyCollector.WaitForUpdatesEx method, specify
    /// an empty string for the version parameter. Any other version value will not
    /// produce any property values as no updates are generated.
    #[inline]
    pub fn config_status(&self) -> Result<crate::types::enums::ManagedEntityStatusEnum> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "configStatus")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property configStatus was empty".to_string()))?;
        let result: crate::types::enums::ManagedEntityStatusEnum = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Deprecated as of VI API 2.5, use *ComputeResource.configurationEx*,
    /// which is a *ClusterConfigInfoEx* data object..
    /// 
    /// Configuration of the cluster.
    #[inline]
    pub fn configuration(&self) -> Result<crate::types::structs::ClusterConfigInfo> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "configuration")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property configuration was empty".to_string()))?;
        let result: crate::types::structs::ClusterConfigInfo = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Configuration of the compute resource; applies to both standalone hosts
    /// and clusters.
    /// 
    /// For a cluster this property will return a
    /// *ClusterConfigInfoEx* object.
    #[inline]
    pub fn configuration_ex(&self) -> Result<Box<dyn crate::types::traits::ComputeResourceConfigInfoTrait>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "configurationEx")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property configurationEx was empty".to_string()))?;
        let result: Box<dyn crate::types::traits::ComputeResourceConfigInfoTrait> = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Custom field values.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn custom_value(&self) -> Result<Option<Vec<Box<dyn crate::types::traits::CustomFieldValueTrait>>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "customValue")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// The datastore property is the subset of datastore objects in the datacenter
    /// available in this ComputeResource.
    /// 
    /// This property is computed as the aggregate set of datastores available from all
    /// the hosts that are part of this compute resource.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Returns:
    ///
    /// Refers instances of *Datastore*.
    #[inline]
    pub fn datastore(&self) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "datastore")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// A set of alarm states for alarms that apply to this managed entity.
    /// 
    /// The set includes alarms defined on this entity
    /// and alarms inherited from the parent entity,
    /// or from any ancestors in the inventory hierarchy.
    /// 
    /// Alarms are inherited if they can be triggered by this entity or its descendants.
    /// This set does not include alarms that are defined on descendants of this entity.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn declared_alarm_state(&self) -> Result<Option<Vec<crate::types::structs::AlarmState>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "declaredAlarmState")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// List of operations that are disabled, given the current runtime
    /// state of the entity.
    /// 
    /// For example, a power-on operation always fails if a
    /// virtual machine is already powered on. This list can be used by clients to
    /// enable or disable operations in a graphical user interface.
    /// 
    /// Note: This list is determined by the current runtime state of an entity,
    /// not by its permissions.
    /// 
    /// This list may include the following operations for a HostSystem:
    /// - *HostSystem.EnterMaintenanceMode_Task*
    /// - *HostSystem.ExitMaintenanceMode_Task*
    /// - *HostSystem.RebootHost_Task*
    /// - *HostSystem.ShutdownHost_Task*
    /// - *HostSystem.ReconnectHost_Task*
    /// - *HostSystem.DisconnectHost_Task*
    ///   
    /// This list may include the following operations for a VirtualMachine:
    /// - *VirtualMachine.AnswerVM*
    /// - *ManagedEntity.Rename_Task*
    /// - *VirtualMachine.CloneVM_Task*
    /// - *VirtualMachine.PowerOffVM_Task*
    /// - *VirtualMachine.PowerOnVM_Task*
    /// - *VirtualMachine.SuspendVM_Task*
    /// - *VirtualMachine.ResetVM_Task*
    /// - *VirtualMachine.ReconfigVM_Task*
    /// - *VirtualMachine.RelocateVM_Task*
    /// - *VirtualMachine.MigrateVM_Task*
    /// - *VirtualMachine.CustomizeVM_Task*
    /// - *VirtualMachine.ShutdownGuest*
    /// - *VirtualMachine.StandbyGuest*
    /// - *VirtualMachine.RebootGuest*
    /// - *VirtualMachine.CreateSnapshot_Task*
    /// - *VirtualMachine.RemoveAllSnapshots_Task*
    /// - *VirtualMachine.RevertToCurrentSnapshot_Task*
    /// - *VirtualMachine.MarkAsTemplate*
    /// - *VirtualMachine.MarkAsVirtualMachine*
    /// - *VirtualMachine.ResetGuestInformation*
    /// - *VirtualMachine.MountToolsInstaller*
    /// - *VirtualMachine.UnmountToolsInstaller*
    /// - *ManagedEntity.Destroy_Task*
    /// - *VirtualMachine.UpgradeVM_Task*
    /// - *VirtualMachine.ExportVm*
    ///   
    /// This list may include the following operations for a ResourcePool:
    /// - *ResourcePool.ImportVApp*
    /// - *ResourcePool.CreateChildVM_Task*
    /// - *ResourcePool.UpdateConfig*
    /// - *Folder.CreateVM_Task*
    /// - *ManagedEntity.Destroy_Task*
    /// - *ManagedEntity.Rename_Task*
    ///   
    /// This list may include the following operations for a VirtualApp:
    /// - *ManagedEntity.Destroy_Task*
    /// - *VirtualApp.CloneVApp_Task*
    /// - *VirtualApp.unregisterVApp_Task*
    /// - *VirtualApp.ExportVApp*
    /// - *VirtualApp.PowerOnVApp_Task*
    /// - *VirtualApp.PowerOffVApp_Task*
    /// - *VirtualApp.UpdateVAppConfig*
    ///   
    /// In releases after vSphere API 5.0, vSphere Servers might not
    /// generate property collector update notifications for this property.
    /// To obtain the latest value of the property, you can use
    /// PropertyCollector methods RetrievePropertiesEx or WaitForUpdatesEx.
    /// If you use the PropertyCollector.WaitForUpdatesEx method, specify
    /// an empty string for the version parameter. Any other version value will not
    /// produce any property values as no updates are generated.
    #[inline]
    pub fn disabled_method(&self) -> Result<Option<Vec<String>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "disabledMethod")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// A collection of the DRS faults generated in the last DRS invocation.
    /// 
    /// Each element of the collection is the set of faults generated in one
    /// recommendation.
    /// DRS faults are generated when DRS tries to make recommendations
    /// for rule enforcement, power management, etc., and indexed in a tree
    /// structure with reason for recommendations and VM to migrate (optional)
    /// as the index keys.
    /// In releases after vSphere API 5.0, vSphere Servers might not
    /// generate property collector update notifications for this property.
    /// To obtain the latest value of the property, you can use
    /// PropertyCollector methods RetrievePropertiesEx or WaitForUpdatesEx.
    /// If you use the PropertyCollector.WaitForUpdatesEx method, specify
    /// an empty string for the version parameter. Any other version value will not
    /// produce any property values as no updates are generated.
    /// 
    /// ***Required privileges:*** System.Read
    #[inline]
    pub fn drs_fault(&self) -> Result<Option<Vec<crate::types::structs::ClusterDrsFaults>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "drsFault")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Deprecated as of VI API 2.5, use
    /// *ClusterComputeResource.recommendation*.
    /// vSphere 6.5 is the last version where this property is populated.
    /// Later versions of vSphere no longer populate this property.
    /// 
    /// If DRS is enabled, this returns the set of recommended
    /// migrations from the DRS module.
    #[inline]
    pub fn drs_recommendation(&self) -> Result<Option<Vec<crate::types::structs::ClusterDrsRecommendation>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "drsRecommendation")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Access rights the current session has to this entity.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn effective_role(&self) -> Result<Option<Vec<i32>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "effectiveRole")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// The environment browser object that identifies the environments that are supported
    /// on this compute resource.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Returns:
    ///
    /// Refers instance of *EnvironmentBrowser*.
    #[inline]
    pub fn environment_browser(&self) -> Result<Option<crate::types::structs::ManagedObjectReference>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "environmentBrowser")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// This is applicable to clusters which are configured using the HCI
    /// workflow and contains data related to the workflow and specification.
    #[inline]
    pub fn hci_config(&self) -> Result<Option<crate::types::structs::ClusterComputeResourceHciConfigInfo>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "hciConfig")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// List of hosts that are part of this compute resource.
    /// 
    /// If the compute resource is a
    /// standalone type, then this list contains just one element.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Returns:
    ///
    /// Refers instances of *HostSystem*.
    #[inline]
    pub fn host(&self) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "host")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Flag indicating whether or not the lifecycle of the compute resource is
    /// managed.
    /// 
    /// Once it is enabled, it cannot be disabled.
    /// This property can be set only at the time of creation or through the
    /// *ComputeResource.EnableLifecycleManagement* method.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn lifecycle_managed(&self) -> Result<Option<bool>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "lifecycleManaged")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// The set of migration decisions that have recently been performed.
    /// 
    /// This list is populated only when DRS is in automatic mode.
    #[inline]
    pub fn migration_history(&self) -> Result<Option<Vec<crate::types::structs::ClusterDrsMigration>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "migrationHistory")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Name of this entity, unique relative to its parent.
    /// 
    /// Any / (slash), \\ (backslash), character used in this
    /// name element will be escaped. Similarly, any % (percent) character used in
    /// this name element will be escaped, unless it is used to start an escape
    /// sequence. A slash is escaped as %2F or %2f. A backslash is escaped as %5C or
    /// %5c, and a percent is escaped as %25.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn name(&self) -> Result<String> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "name")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property name was empty".to_string()))?;
        let result: String = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// The subset of network objects available in the datacenter that is available in
    /// this ComputeResource.
    /// 
    /// This property is computed as the aggregate set of networks available from all the
    /// hosts that are part of this compute resource.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Returns:
    ///
    /// Refers instances of *Network*.
    #[inline]
    pub fn network(&self) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "network")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Managed property indicating whether and what kind of netwoork boot mode
    /// is configured for this compute resource.
    /// 
    /// Supported values are enumerated
    /// in *ComputeResourceNetworkBootMode_enum*.
    /// This property can be configured via the
    /// *ComputeResource.EnableNetworkBoot_Task* method or during compute
    /// resource creation through the
    /// *ComputeResource.networkBootMode* property.
    /// 
    /// ***Since:*** vSphere API Release 9.0.0.0
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn network_boot_mode(&self) -> Result<Option<String>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "networkBootMode")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// General health of this managed entity.
    /// 
    /// The overall status of the managed entity is computed as the worst status
    /// among its alarms and the configuration issues detected on the entity.
    /// The status is reported as one of the following values:
    /// - red: The entity has alarms or configuration issues with a red status.
    /// - yellow: The entity does not have alarms or configuration issues with a
    ///   red status, and has at least one with a yellow status.
    /// - green: The entity does not have alarms or configuration issues with a
    ///   red or yellow status, and has at least one with a green status.
    /// - gray: All of the entity's alarms have a gray status and the
    ///   configuration status of the entity is not being monitored.
    ///   
    /// In releases after vSphere API 5.0, vSphere Servers might not
    /// generate property collector update notifications for this property.
    /// To obtain the latest value of the property, you can use
    /// PropertyCollector methods RetrievePropertiesEx or WaitForUpdatesEx.
    /// If you use the PropertyCollector.WaitForUpdatesEx method, specify
    /// an empty string for the version parameter. Any other version value will not
    /// produce any property values as no updates are generated.
    #[inline]
    pub fn overall_status(&self) -> Result<crate::types::enums::ManagedEntityStatusEnum> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "overallStatus")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property overallStatus was empty".to_string()))?;
        let result: crate::types::enums::ManagedEntityStatusEnum = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Parent of this entity.
    /// 
    /// This value is null for the root object and for
    /// *VirtualMachine* objects that are part of
    /// a *VirtualApp*.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Returns:
    ///
    /// Refers instance of *ManagedEntity*.
    #[inline]
    pub fn parent(&self) -> Result<Option<crate::types::structs::ManagedObjectReference>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "parent")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// List of the permissions explicitly defined for this entity.
    #[inline]
    pub fn permission(&self) -> Result<Option<Vec<crate::types::structs::Permission>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "permission")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// The set of recent tasks operating on this managed entity.
    /// 
    /// This is a subset
    /// of *TaskManager.recentTask* belong to this entity. A task in this
    /// list could be in one of the four states: pending, running, success or error.
    /// 
    /// This property can be used to deduce intermediate power states for
    /// a virtual machine entity. For example, if the current powerState is "poweredOn"
    /// and there is a running task performing the "suspend" operation, then the virtual
    /// machine's intermediate state might be described as "suspending."
    /// 
    /// Most tasks (such as power operations) obtain exclusive access to the virtual
    /// machine, so it is unusual for this list to contain more than one running task.
    /// One exception, however, is the task of cloning a virtual machine.
    /// In releases after vSphere API 5.0, vSphere Servers might not
    /// generate property collector update notifications for this property.
    /// To obtain the latest value of the property, you can use
    /// PropertyCollector methods RetrievePropertiesEx or WaitForUpdatesEx.
    /// If you use the PropertyCollector.WaitForUpdatesEx method, specify
    /// an empty string for the version parameter. Any other version value will not
    /// produce any property values as no updates are generated.
    ///
    /// ## Returns:
    ///
    /// Refers instances of *Task*.
    #[inline]
    pub fn recent_task(&self) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "recentTask")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// List of recommended actions for the cluster.
    /// 
    /// It is
    /// possible that the current set of recommendations may be empty,
    /// either due to not having any running dynamic recommendation
    /// generation module, or since there may be no recommended actions
    /// at this time.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Returns:
    ///
    /// An array of recommendations, with each of them having
    /// one or more actions.
    #[inline]
    pub fn recommendation(&self) -> Result<Option<Vec<crate::types::structs::ClusterRecommendation>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "recommendation")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Reference to root resource pool.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Returns:
    ///
    /// Refers instance of *ResourcePool*.
    #[inline]
    pub fn resource_pool(&self) -> Result<Option<crate::types::structs::ManagedObjectReference>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "resourcePool")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Basic runtime information about a compute resource.
    /// 
    /// This information is used on
    /// summary screens and in list views.
    #[inline]
    pub fn summary(&self) -> Result<Box<dyn crate::types::traits::ComputeResourceSummaryTrait>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "summary")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property summary was empty".to_string()))?;
        let result: Box<dyn crate::types::traits::ComputeResourceSummaryTrait> = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Deprecated do not use this property.
    /// The same information could be obtained via
    /// *ComputeResource.summary*.
    /// 
    /// The cluster summary.
    /// 
    /// ***Since:*** vSphere API Release 7.0.1.1
    #[inline]
    pub fn summary_ex(&self) -> Result<crate::types::structs::ClusterComputeResourceSummary> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "summaryEx")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property summaryEx was empty".to_string()))?;
        let result: crate::types::structs::ClusterComputeResourceSummary = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// The set of tags associated with this managed entity.
    /// 
    /// Experimental. Subject to change.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn tag(&self) -> Result<Option<Vec<crate::types::structs::Tag>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "tag")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// A set of alarm states for alarms triggered by this entity
    /// or by its descendants.
    /// 
    /// Triggered alarms are propagated up the inventory hierarchy
    /// so that a user can readily tell when a descendant has triggered an alarm.
    /// In releases after vSphere API 5.0, vSphere Servers might not
    /// generate property collector update notifications for this property.
    /// To obtain the latest value of the property, you can use
    /// PropertyCollector methods RetrievePropertiesEx or WaitForUpdatesEx.
    /// If you use the PropertyCollector.WaitForUpdatesEx method, specify
    /// an empty string for the version parameter. Any other version value will not
    /// produce any property values as no updates are generated.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn triggered_alarm_state(&self) -> Result<Option<Vec<crate::types::structs::AlarmState>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "triggeredAlarmState")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// List of custom field values.
    /// 
    /// Each value uses a key to associate
    /// an instance of a *CustomFieldStringValue* with
    /// a custom field definition.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn value(&self) -> Result<Option<Vec<Box<dyn crate::types::traits::CustomFieldValueTrait>>>> {
        let pv_opt = self.client.fetch_property_raw("", "ClusterComputeResource", &self.mo_id, "value")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
