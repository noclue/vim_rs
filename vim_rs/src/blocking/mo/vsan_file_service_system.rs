use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object type provides the file service related configuration
/// and query APIs.
/// 
/// It can be accessed through MOID of 'vsan-cluster-file-service-system',
/// through vSAN service on vCenter at cluster level, or accessed through MOID
/// of 'vsan-file-service-system' on ESXi host for the detailed operation.
#[derive(Clone)]
pub struct VsanFileServiceSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl VsanFileServiceSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Creates a file service domain in the vSAN cluster.
    /// 
    /// A vSAN file service domain is designed with the following properties:
    /// - A file service domain has a FQDN domain name (e.g., fs.mycompany.com)
    ///   that client can mount.
    /// - It can join an Active Directory domain and use Kerberos for
    ///   authentication and user ID mapping, or use AUTH\_SYS to trust user ID
    ///   sent from clients.
    /// - One more more file shares can be created in a file service domain
    ///   and all these file shares have the same security/network properties
    ///   of this file service domain. These file shares can be accessed from a
    ///   certain network (e.g., VM Network).
    ///   
    /// In current version, only one file service domain can be created per cluster,
    /// which can be initiated when the file service is enabled.
    ///
    /// ## Parameters:
    ///
    /// ### domain_config
    /// Domain configuration information.
    ///
    /// ### cluster
    /// The target cluster. Ignored when called on ESXi hosts.
    /// 
    /// ***Required privileges:*** Host.Config.Storage
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// A task tracking the domain creation progress.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: Exception when vSAN file service is not enabled in
    /// this cluster.
    /// 
    /// ***InvalidArgument***: Exception for invalid input arguments, for example,
    /// if the domain name already configured in the cluster.
    #[inline]
    pub fn vsan_cluster_create_fs_domain(&self, domain_config: &crate::types::structs::VsanFileServiceDomainConfig, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_file_service_system::VsanClusterCreateFsDomainRequestType {domain_config, cluster, };
        let bytes = self.client.invoke("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanClusterCreateFsDomain", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Creates a file share in this vSAN cluster.
    ///
    /// ## Parameters:
    ///
    /// ### config
    /// The file share configuration, as specified in
    /// . Note that the backing vSAN object for the
    /// file share will be by default 1TB if the file share is thin
    /// provisioned. Otherwise the backing vSAN object is set to 255GB if
    /// quota is not set.
    ///
    /// ### cluster
    /// The target cluster. Ignored when called on ESXi hosts.
    /// 
    /// ***Required privileges:*** Host.Config.Storage
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// A task tracking the share creation progress. The UUID of the file
    /// share will be set to the task result field if the task succeeds.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: Exception when vSAN file service is not enabled in
    /// this cluster.
    /// 
    /// ***InvalidArgument***: Exception for invalid input arguments, for example,
    /// if the domain for this new file share does not exist
    /// in this cluster.
    #[inline]
    pub fn vsan_create_file_share(&self, config: &crate::types::structs::VsanFileShareConfig, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_file_service_system::VsanCreateFileShareRequestType {config, cluster, };
        let bytes = self.client.invoke("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanCreateFileShare", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Create a snapshot for a file share in this vSAN cluster.
    ///
    /// ## Parameters:
    ///
    /// ### config
    /// The snapshot configuration.
    ///
    /// ### cluster
    /// The target cluster. Ignored when called on ESXi hosts.
    /// 
    /// ***Required privileges:*** Host.Config.Storage
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// A task tracking the snapshot creation progress.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: Exception for invalid states, for example, if vSAN
    /// file service is not enabled in this cluster.
    /// 
    /// ***InvalidArgument***: Exception for invalid input arguments, for example,
    /// if the file share to create a snapshot does not exist
    /// in this cluster.
    #[inline]
    pub fn vsan_cluster_create_share_snapshot(&self, config: &crate::types::structs::VsanFileShareSnapshotConfig, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_file_service_system::VsanClusterCreateShareSnapshotRequestType {config, cluster, };
        let bytes = self.client.invoke("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanClusterCreateShareSnapshot", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Downloads a file service OVF file of the specified version from VMware
    /// website and install it to the OVF repository in vCenter.
    /// 
    /// ***Required privileges:*** Global.VCServer
    ///
    /// ## Parameters:
    ///
    /// ### download_url
    /// URL to download the vSAN file service OVF, only HTTPS URL
    /// is supported.
    ///
    /// ## Returns:
    ///
    /// Task for tracking the OVF installation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: Exception if the OVF of the specified version does
    /// not exist as specified in the source URL.
    #[inline]
    pub fn vsan_download_file_service_ovf(&self, download_url: &str) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_file_service_system::VsanDownloadFileServiceOvfRequestType {download_url, };
        let bytes = self.client.invoke("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanDownloadFileServiceOvf", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Find a compatible vSAN File Service OVF download URL for the target cluster.
    /// 
    /// This API needs internet access to fetch the latest OVF download URL for the
    /// specified cluster.
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The target cluster to download OVF files.
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// The OVF download URL. Return an empty string if no proper OVF
    /// download URL could be found.
    #[inline]
    pub fn vsan_find_ovf_download_url(&self, cluster: &crate::types::structs::ManagedObjectReference) -> Result<String> {
        let input = crate::mo::vsan_file_service_system::VsanFindOvfDownloadUrlRequestType {cluster, };
        let bytes = self.client.invoke("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanFindOvfDownloadUrl", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Perform a preflight check on a cluster for enabling vSAN file service
    /// and/or for the new file service domain configuration.
    /// 
    /// The preflight check items includes:
    /// - Basic check
    ///   - Network partition check
    ///   - vSAN datastore presence to each host
    ///   - The versions of the ESXi hosts match in this cluster
    ///   - NTP configuration check in ESXi hosts if vSAN file service
    ///     version is 8.0 or newer
    ///   - Domain configuration format check
    ///   - Running OVF information check
    ///   - If a DVS portgroup is passed as network,
    ///     it checks if DVS version is older than 6.6
    /// - Advanced check
    ///   - Checks covered in 'basic' scope
    ///   - File server domain configuration validation in live environment
    ///     when vSAN file service has been enabled
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The target cluster to perform preflight check.
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ### domain_config
    /// The domain configuration to be validated.
    /// If not specified, the validation for the
    /// domain will be skipped.
    ///
    /// ### network
    /// The network which will be used for fs containers
    /// 
    /// Refers instance of *Network*.
    ///
    /// ### scope
    /// The scope that preflight check will cover. Valid inputs are
    /// listed in the *VsanFileServicePreflightCheckScope_enum*
    /// field. Defaults to "basic".
    ///
    /// ### domain_uuid
    /// The file service domain UUID. It is required when
    /// the advanced preflight check is performed on an
    /// existing domain. If a new file service domain is
    /// to be created, leave it empty.
    ///
    /// ## Returns:
    ///
    /// Preflight check result.
    #[inline]
    pub fn vsan_perform_file_service_enable_preflight_check(&self, cluster: &crate::types::structs::ManagedObjectReference, domain_config: Option<&crate::types::structs::VsanFileServiceDomainConfig>, network: Option<&crate::types::structs::ManagedObjectReference>, scope: Option<&str>, domain_uuid: Option<&str>) -> Result<crate::types::structs::VsanFileServicePreflightCheckResult> {
        let input = crate::mo::vsan_file_service_system::VsanPerformFileServiceEnablePreflightCheckRequestType {cluster, domain_config, network, scope, domain_uuid, };
        let bytes = self.client.invoke("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanPerformFileServiceEnablePreflightCheck", Some(&input))?;
        let result: crate::types::structs::VsanFileServicePreflightCheckResult = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Lists all file service domains in the vSAN cluster.
    /// 
    /// To list all the file service domains, leave both the uuids and names
    /// field empty. Otherwise the return result will be a set of file service
    /// domains matches the domain UUID or domain name provided in the parameters.
    /// If both fields are provided, only those file service domain with both
    /// domain name and domain UUID matched will be returned.
    ///
    /// ## Parameters:
    ///
    /// ### query_spec
    /// The specifications of the file service domains to be
    /// queried.
    ///
    /// ### cluster
    /// The target cluster. Ignored when called on ESXi hosts.
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// List of all the domain information on this host.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: Exception when the file service is not enabled in this
    /// cluster.
    #[inline]
    pub fn vsan_cluster_query_fs_domains(&self, query_spec: Option<&crate::types::structs::VsanFileServiceDomainQuerySpec>, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<Option<Vec<crate::types::structs::VsanFileServiceDomain>>> {
        let input = crate::mo::vsan_file_service_system::VsanClusterQueryFsDomainsRequestType {query_spec, cluster, };
        let bytes_opt = self.client.invoke_optional("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanClusterQueryFsDomains", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Lists all available vSAN File Service OVF in this vCenter.
    /// 
    /// ***Required privileges:*** Global.VCServer
    ///
    /// ## Returns:
    ///
    /// List of the file services OVFs available in this vCenter.
    #[inline]
    pub fn vsan_query_file_service_ovfs(&self) -> Result<Option<Vec<crate::types::structs::VsanFileServiceOvfSpec>>> {
        let bytes_opt = self.client.invoke_optional("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanQueryFileServiceOvfs", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// List all the snapshots that match the query spec.
    ///
    /// ## Parameters:
    ///
    /// ### query_spec
    /// The specification of the snapshots to be queried.
    ///
    /// ### cluster
    /// The target cluster. Ignored when called on ESXi hosts.
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// Result of the snapshot query.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: Exception for invalid states, for example, if vSAN
    /// file service is not enabled in this cluster.
    /// 
    /// ***InvalidArgument***: Exception for invalid input arguments, for example,
    /// if the share does not exist in this cluster.
    #[inline]
    pub fn vsan_cluster_query_share_snapshots(&self, query_spec: &crate::types::structs::VsanFileShareSnapshotQuerySpec, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<Option<crate::types::structs::VsanFileShareSnapshotQueryResult>> {
        let input = crate::mo::vsan_file_service_system::VsanClusterQueryShareSnapshotsRequestType {query_spec, cluster, };
        let bytes_opt = self.client.invoke_optional("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanClusterQueryShareSnapshots", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Lists all file shares in the domain.
    /// 
    /// To list all the file shares in the domain, leave both the shareUuids and
    /// shareNames field empty. Otherwise the return result will be a set of file
    /// shares matches the share UUID or share name provided in the parameters. If
    /// both fields are provided, only those file shares with both share name and
    /// share UUID matched will be returned.
    /// Note that if none of file shares matches the querySpec, the return value is
    /// None.
    ///
    /// ## Parameters:
    ///
    /// ### query_spec
    /// The specifications of the file shares to be queried.
    ///
    /// ### cluster
    /// The target cluster. Ignored when called on ESXi hosts.
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// Result of the file share query.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: Exception when vSAN file service is not enabled in
    /// this cluster.
    /// 
    /// ***InvalidArgument***: Exception for invalid input arguments, for example,
    /// if the domain does not exist in this cluster.
    #[inline]
    pub fn vsan_cluster_query_file_shares(&self, query_spec: &crate::types::structs::VsanFileShareQuerySpec, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<Option<crate::types::structs::FileShareQueryResult>> {
        let input = crate::mo::vsan_file_service_system::VsanClusterQueryFileSharesRequestType {query_spec, cluster, };
        let bytes_opt = self.client.invoke_optional("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanClusterQueryFileShares", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// This API is to rebalance file service in cluster.
    /// 
    /// ***Required privileges:*** Host.Config.Storage
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The target cluster to do rebalance.
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// the task tracking the rebalance progress.
    /// 
    /// Refers instance of *Task*.
    #[inline]
    pub fn vsan_rebalance_file_service(&self, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_file_service_system::VsanRebalanceFileServiceRequestType {cluster, };
        let bytes = self.client.invoke("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanRebalanceFileService", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Updates a file service domain in the vSAN cluster.
    ///
    /// ## Parameters:
    ///
    /// ### domain_uuid
    /// The UUID of the domain to be reconfigured.
    ///
    /// ### domain_config
    /// New configuration of the domain. Only set the fields that
    /// require reconfiguration, and leave others unset.
    ///
    /// ### cluster
    /// The target cluster. Ignored when called on ESXi hosts.
    /// 
    /// ***Required privileges:*** Host.Config.Storage
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ### delete_domain_config_fields
    /// The domain config fields to be deleted. For
    /// example to remove directoryServerConfig
    /// from the domainConfig provide
    /// \["directoryServerConfig"\] here and keep the
    /// same unset in provided domainConfig. Do note
    /// removing directoryServerConfig is only
    /// allowed when there are no active shares.
    /// Here is the list of currently supported field:
    /// - directoryServerConfig since 7.0U1
    /// - directoryServerConfig.preferredADServers
    ///   since 8.0U1 
    ///   
    /// Providing any other value here will cause
    /// InvalidArgumentError fault.
    ///
    /// ## Returns:
    ///
    /// A task tracking the domain reconfiguration progress.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: Exception when vSAN file service is not enabled in
    /// this cluster.
    /// 
    /// ***InvalidArgument***: Exception for invalid input arguments, for example,
    /// if the domain does not exist in this cluster.
    #[inline]
    pub fn vsan_cluster_reconfigure_fs_domain(&self, domain_uuid: &str, domain_config: &crate::types::structs::VsanFileServiceDomainConfig, cluster: Option<&crate::types::structs::ManagedObjectReference>, delete_domain_config_fields: Option<&[String]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_file_service_system::VsanClusterReconfigureFsDomainRequestType {domain_uuid, domain_config, cluster, delete_domain_config_fields, };
        let bytes = self.client.invoke("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanClusterReconfigureFsDomain", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Reconfigures a file share in this vSAN cluster.
    /// 
    /// All the configurations of a vSAN file share can be reconfigured through this
    /// API, except the file service domain.
    ///
    /// ## Parameters:
    ///
    /// ### share_uuid
    /// The UUID of the file share to be reconfigured.
    ///
    /// ### config
    /// The file services configuration. Only set the fields that
    /// require reconfiguration, and leave the others unset.
    /// This API will update or create the labels specified in the
    /// config. Labels to be deleted should be specified in the
    /// 'deleteLabelKeys' parameter. Other labels will remain intact.
    ///
    /// ### cluster
    /// The target cluster. Ignored when called on ESXi hosts.
    /// 
    /// ***Required privileges:*** Host.Config.Storage
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ### delete_label_keys
    /// The keys of share labels to be deleted. If a specified
    /// label key does not exist in the file share, the deletion of
    /// this label will be ignored.
    ///
    /// ### force
    /// The force flag is to force the reconfiguration of a vSphere
    /// managed file share, for example, the file share managed by Cloud
    /// Native Storage (CNS) service.
    ///
    /// ## Returns:
    ///
    /// A task tracking the share reconfiguring progress.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: Exception when vSAN file service is not enabled in
    /// this cluster.
    /// 
    /// ***InvalidArgument***: Exception for invalid input arguments, for example,
    /// if the file share does not exist in this cluster.
    #[inline]
    pub fn vsan_reconfigure_file_share(&self, share_uuid: &str, config: &crate::types::structs::VsanFileShareConfig, cluster: Option<&crate::types::structs::ManagedObjectReference>, delete_label_keys: Option<&[String]>, force: Option<bool>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_file_service_system::VsanReconfigureFileShareRequestType {share_uuid, config, cluster, delete_label_keys, force, };
        let bytes = self.client.invoke("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanReconfigureFileShare", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Removes a file service domain in the vSAN cluster.
    /// 
    /// A file service domain is not allowed to be removed if it still has any
    /// file shares.
    ///
    /// ## Parameters:
    ///
    /// ### domain_uuid
    /// The unique domain uuid that is configured in the directory
    /// service, for example, Active Directory (AD) from Microsoft.
    ///
    /// ### cluster
    /// The target cluster. Ignored when called on ESXi hosts.
    /// 
    /// ***Required privileges:*** Host.Config.Storage
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// A task tracking the domain remove progress.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: Exception when vSAN file service is not enabled in
    /// this cluster, or it still has file shares.
    /// 
    /// ***InvalidArgument***: Exception for invalid input arguments, for example,
    /// if the domain does not exist in this cluster.
    #[inline]
    pub fn vsan_cluster_remove_fs_domain(&self, domain_uuid: &str, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_file_service_system::VsanClusterRemoveFsDomainRequestType {domain_uuid, cluster, };
        let bytes = self.client.invoke("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanClusterRemoveFsDomain", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Removes a file share in the domain.
    ///
    /// ## Parameters:
    ///
    /// ### share_uuid
    /// The UUID of the file share to be removed.
    ///
    /// ### cluster
    /// The target cluster. Ignored when called on ESXi hosts.
    /// 
    /// ***Required privileges:*** Host.Config.Storage
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ### force
    /// The force flag is to force the removal of a vSphere managed
    /// file share, for example, the file share managed by Cloud
    /// Native Storage (CNS) service.
    ///
    /// ## Returns:
    ///
    /// A task tracking the file share remove progress.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: Exception when vSAN file service is not enabled in
    /// this cluster.
    /// 
    /// ***InvalidArgument***: Exception for invalid input arguments, for example,
    /// if the file share does not exist in this cluster.
    #[inline]
    pub fn vsan_cluster_remove_share(&self, share_uuid: &str, cluster: Option<&crate::types::structs::ManagedObjectReference>, force: Option<bool>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_file_service_system::VsanClusterRemoveShareRequestType {share_uuid, cluster, force, };
        let bytes = self.client.invoke("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanClusterRemoveShare", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Remove a snapshot of a file share in this vSAN cluster.
    /// 
    /// Note: due to the limitation, it's not allowed to remove the latest snapshot
    /// for file service in 70U2 and an InvalidState exception will be thrown for
    /// this case.
    ///
    /// ## Parameters:
    ///
    /// ### share_uuid
    /// UUID of the file share to delete the snapshots.
    ///
    /// ### snapshot_name
    /// Name of the snapshot to be deleted.
    ///
    /// ### cluster
    /// The target cluster. Ignored when called on ESXi hosts.
    /// 
    /// ***Required privileges:*** Host.Config.Storage
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// A task tracking the snapshot remove progress.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: Exception for invalid states, for example, if vSAN
    /// file service is not enabled in this cluster.
    /// 
    /// ***InvalidArgument***: Exception for invalid input arguments, for example,
    /// if the snapshot does not exist in this cluster.
    #[inline]
    pub fn vsan_cluster_remove_share_snapshot(&self, share_uuid: &str, snapshot_name: &str, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_file_service_system::VsanClusterRemoveShareSnapshotRequestType {share_uuid, snapshot_name, cluster, };
        let bytes = self.client.invoke("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanClusterRemoveShareSnapshot", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Upgrade FSVM to latest ovf that is compatible with cluster's host version.
    /// 
    /// A compatible OVF is expected be uploaded before calling this API.
    /// A preflight check will be conducted before the upgrade on the following API.
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The target cluster in which FSVM deployed.
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// None
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: Exception if the OVF of the compatible version for the
    /// hosts cannot be found on the corresponding vCenter
    /// server, or file service is not running in a valid state.
    #[inline]
    pub fn vsan_upgrade_fsvm(&self, cluster: &crate::types::structs::ManagedObjectReference) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_file_service_system::VsanUpgradeFsvmRequestType {cluster, };
        let bytes = self.client.invoke("vsan", "VsanFileServiceSystem", &self.mo_id, "VsanUpgradeFsvm", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
