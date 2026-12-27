use crate::blocking::Client;
use crate::core::client::Result;
/// VASA(vStorage APIs for Storage Awareness) provider
/// definition.
#[derive(Clone)]
pub struct VasaProvider {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl VasaProvider {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Failover the specified device groups.
    /// 
    /// This function will always be called
    /// at the replication target location.
    /// 
    /// ***Required privileges:*** StorageViews.ConfigureService
    ///
    /// ## Parameters:
    ///
    /// ### failover_param
    /// Settings for the failover.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if failoverParam is null or contains invalid data.
    /// 
    /// ***NotImplemented***: if the provider does not implement this function.
    /// 
    /// ***ProviderUnavailable***: if the provider is temporarily unavailable.
    /// 
    /// ***ProviderOutOfResource***: if it is not possible to perform the operation
    /// due to lack of resources.
    /// 
    /// ***InactiveProvider***: if the provider is inactive for the specified entity.
    /// 
    /// ***TooMany***: Thrown if the Provider is unable to handle the given set of
    /// replication groups in one call. The client needs to call this method based
    /// on the maxBatchSize specified in the TooMany fault. If the maxBatchSize is
    /// not specified, the client is expected to call the function for each group
    /// individually (i.e. maxBatchSize = 1).
    /// 
    /// ***ProviderBusy***: if the provider is busy and cannot process the request.
    /// 
    /// ***SmsReplicationFault***: if an error is encountered while processing the request.
    #[inline]
    pub fn failover_replication_group_task(&self, failover_param: &dyn crate::types::traits::FailoverParamTrait) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vasa_provider::FailoverReplicationGroupRequestType {failover_param, };
        let bytes = self.client.invoke("sms", "VasaProvider", &self.mo_id, "FailoverReplicationGroup_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Prepare to fail over the specified replication groups.
    /// 
    /// This function is always
    /// called at the replication source location.
    /// 
    /// ***Required privileges:*** StorageViews.ConfigureService
    ///
    /// ## Parameters:
    ///
    /// ### group_id
    /// List of replication group IDs.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if groupId is null or empty.
    /// 
    /// ***NotImplemented***: if the provider does not implement this function.
    /// 
    /// ***ProviderUnavailable***: if the provider is temporarily unavailable.
    /// 
    /// ***ProviderOutOfResource***: if it is not possible to perform the operation
    /// due to lack of resources.
    /// 
    /// ***TooMany***: Thrown if the Provider is unable to handle the given set of
    /// replication groups in one call. The client needs to call this method based
    /// on the maxBatchSize specified in the TooMany fault. If the maxBatchSize is
    /// not specified, the client is expected to call the function for each group
    /// individually (i.e. maxBatchSize = 1).
    /// 
    /// ***InactiveProvider***: if the provider is inactive for the specified entity.
    /// 
    /// ***ProviderBusy***: if the provider is busy and cannot process the request.
    /// 
    /// ***SmsReplicationFault***: if an error is encountered while processing the request.
    #[inline]
    pub fn prepare_failover_replication_group_task(&self, group_id: Option<&[crate::types::structs::ReplicationGroupId]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vasa_provider::PrepareFailoverReplicationGroupRequestType {group_id, };
        let bytes = self.client.invoke("sms", "VasaProvider", &self.mo_id, "PrepareFailoverReplicationGroup_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Promotes the replication groups currently *INTEST*
    /// to *FAILEDOVER*.
    /// 
    /// This
    /// function must be called at the replication target location.
    /// 
    /// ***Required privileges:*** StorageViews.ConfigureService
    ///
    /// ## Parameters:
    ///
    /// ### promote_param
    /// Specifies an array of replication group IDs whose
    /// in-test devices (*INTEST*) need to be
    /// promoted to failover *FAILEDOVER* state.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if promoteParam is null or contains invalid data.
    /// 
    /// ***NotImplemented***: if the provider does not implement this function.
    /// 
    /// ***ProviderUnavailable***: if the provider is temporarily unavailable.
    /// 
    /// ***ProviderOutOfResource***: if it is not possible to perform the operation
    /// due to lack of resources.
    /// 
    /// ***InactiveProvider***: if the provider is inactive for the specified entity.
    /// 
    /// ***TooMany***: Thrown if the Provider is unable to handle the given set of
    /// replication groups in one call. The client needs to call this method based
    /// on the maxBatchSize specified in the TooMany fault. If the maxBatchSize is
    /// not specified, the client is expected to call the function for each group
    /// individually (i.e. maxBatchSize = 1).
    /// 
    /// ***ProviderBusy***: if the provider is busy and cannot process the request.
    /// 
    /// ***SmsReplicationFault***: if an error is encountered while processing the request.
    #[inline]
    pub fn promote_replication_group_task(&self, promote_param: &crate::types::structs::PromoteParam) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vasa_provider::PromoteReplicationGroupRequestType {promote_param, };
        let bytes = self.client.invoke("sms", "VasaProvider", &self.mo_id, "PromoteReplicationGroup_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Query for the currently active alarms known to this VASA provider.
    /// 
    /// Provider is expected to return Red and Yellow types of alarms only.
    /// No Green alarms should be included in the result for this API.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### alarm_filter
    /// Filter criteria for the alarm state.
    ///
    /// ## Returns:
    ///
    /// *AlarmResult* containing all (or requested) active alarm objects owned
    /// by the VASA provider.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if invalid input is provided.
    /// 
    /// ***NotImplemented***: if the provider does not implement this function.
    /// 
    /// ***NotFound***: if the specified entity does not exist.
    /// 
    /// ***ProviderBusy***: if the provider is busy and cannot process the request.
    /// 
    /// ***InactiveProvider***: if the provider is inactive for the specified entity.
    /// 
    /// ***ProviderUnavailable***: if the provider is temporarily unavailable.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while processing the
    /// query request.
    #[inline]
    pub fn query_active_alarm(&self, alarm_filter: Option<&crate::types::structs::AlarmFilter>) -> Result<Option<crate::types::structs::AlarmResult>> {
        let input = crate::mo::vasa_provider::QueryActiveAlarmRequestType {alarm_filter, };
        let bytes_opt = self.client.invoke_optional("sms", "VasaProvider", &self.mo_id, "QueryActiveAlarm", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Query for the point-in-time replicas available at the target location.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### group_id
    /// List of replication group IDs.
    ///
    /// ### query_param
    /// Search criteria specification for all the groups.
    ///
    /// ## Returns:
    ///
    /// An array of GroupOperationResult elements.
    /// 
    /// Each of these elements is either *GroupErrorResult* or
    /// *QueryPointInTimeReplicaSuccessResult* or
    /// *QueryPointInTimeReplicaSummaryResult* for CDP capable replicators.
    /// 
    /// The fault in the result entry can be set to:
    /// - *NotFound* if the replication group identifier is not present.
    /// - *DuplicateEntry* if the replication group identifier is duplicate.
    /// - *TooMany* if the number of entries is too large to be returned in one call.
    /// - *QueryExecutionFault* for any other error.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if groupId is null or empty, or queryParam is invalid.
    /// 
    /// ***NotImplemented***: if the provider does not implement this function.
    /// 
    /// ***ProviderUnavailable***: if the provider is temporarily unavailable.
    /// 
    /// ***InactiveProvider***: if the provider is inactive for the specified
    /// replication groups.
    /// 
    /// ***ProviderBusy***: if the provider is busy and cannot process the request.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while processing
    /// the query request.
    #[inline]
    pub fn query_point_in_time_replica(&self, group_id: Option<&[crate::types::structs::ReplicationGroupId]>, query_param: Option<&crate::types::structs::QueryPointInTimeReplicaParam>) -> Result<Option<Vec<Box<dyn crate::types::traits::GroupOperationResultTrait>>>> {
        let input = crate::mo::vasa_provider::QueryPointInTimeReplicaRequestType {group_id, query_param, };
        let bytes_opt = self.client.invoke_optional("sms", "VasaProvider", &self.mo_id, "QueryPointInTimeReplica", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get provider information.
    /// 
    /// ***Required privileges:*** StorageViews.View
    #[inline]
    pub fn query_provider_info(&self) -> Result<Box<dyn crate::types::traits::SmsProviderInfoTrait>> {
        let bytes = self.client.invoke("sms", "VasaProvider", &self.mo_id, "QueryProviderInfo", None)?;
        let result: Box<dyn crate::types::traits::SmsProviderInfoTrait> = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Query for the replication group details.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### group_id
    /// List of replication group IDs.
    ///
    /// ## Returns:
    ///
    /// An array of *GroupOperationResult* elements.
    /// 
    /// If the input array is null or empty, VASA Provider needs to return all
    /// available replication groups. Depending on the number of replication
    /// groups to be returned, VASA Provider can return either a list of
    /// *GroupOperationResult* or a list of
    /// *QueryReplicationGroupSuccessResult*. However, VASA
    /// Provider should not return a hybrid result.
    /// 
    /// If the input array is not empty, VASA Provider needs to return an array
    /// of results, one for each entry in the input. Each entry in the returned
    /// array is either a *QueryReplicationGroupSuccessResult*
    /// (for success), or a *GroupErrorResult* (for failure).
    /// The length of the result arrays must be the same as the input.
    /// 
    /// The fault in the result entry can be set to:
    /// - *NotFound* if the replication group identifier is not present.
    /// - *DuplicateEntry* if the replication group identifier is duplicate.
    /// - *TooMany* if the number of entries is too large to be returned in one call.
    /// - *QueryExecutionFault* for any other error.
    ///
    /// ## Errors:
    ///
    /// ***NotImplemented***: if the provider does not implement this function.
    /// 
    /// ***ProviderUnavailable***: if the provider is temporarily unavailable.
    /// 
    /// ***InactiveProvider***: if the provider is inactive for the specified
    /// replication groups.
    /// 
    /// ***ProviderBusy***: if the provider is busy and cannot process the request.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while processing
    /// the query request.
    #[inline]
    pub fn query_replication_group(&self, group_id: Option<&[crate::types::structs::ReplicationGroupId]>) -> Result<Option<Vec<Box<dyn crate::types::traits::GroupOperationResultTrait>>>> {
        let input = crate::mo::vasa_provider::QueryReplicationGroupRequestType {group_id, };
        let bytes_opt = self.client.invoke_optional("sms", "VasaProvider", &self.mo_id, "QueryReplicationGroup", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Query for the replication peer fault domains.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### fault_domain_id
    /// An optional list of source fault domain ID.
    ///
    /// ## Returns:
    ///
    /// An array of *QueryReplicationPeerResult*.
    /// 
    /// If the input array is null or empty, VASA provider needs to return
    /// result for all available source FaultDomain(s). If the input array is
    /// not empty, VASA Provider needs to return one entry in result for each
    /// entry in the input. The length of the input and result arrays must be
    /// same in that case.
    /// 
    /// The fault in the result entry can be set to:
    /// - *NotFound* if the fault domain identifier is not present.
    /// - *DuplicateEntry* if the fault domain identifier is duplicate.
    /// - *TooMany* if the number of entries is too large to be returned in one call.
    /// - *QueryExecutionFault* for any other error.
    ///
    /// ## Errors:
    ///
    /// ***NotImplemented***: if the provider does not implement this function.
    /// 
    /// ***ProviderUnavailable***: if the provider is temporarily unavailable.
    /// 
    /// ***InactiveProvider***: if the provider is inactive for the specified
    /// fault domains.
    /// 
    /// ***ProviderBusy***: if the provider is busy and cannot process the request.
    /// 
    /// ***QueryExecutionFault***: if an error is encountered while processing
    /// the query request.
    #[inline]
    pub fn query_replication_peer(&self, fault_domain_id: Option<&[Box<dyn crate::types::traits::FaultDomainIdTrait>]>) -> Result<Option<Vec<crate::types::structs::QueryReplicationPeerResult>>> {
        let input = crate::mo::vasa_provider::QueryReplicationPeerRequestType {fault_domain_id, };
        let bytes_opt = self.client.invoke_optional("sms", "VasaProvider", &self.mo_id, "QueryReplicationPeer", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Reconnect to the provider.
    /// 
    /// This API will be used to reconnect to a provider that
    /// is in "disconnected" state. If reconnecting fails due to InvalidCertificate exception,
    /// that means the current provider certificate is expired or corrupted. Then user has to
    /// recover the provider following these steps:
    /// 1\. Unregister the provider using *SmsStorageManager.UnregisterProvider_Task*
    /// 2\. Provision a new self signed certificate for the provider
    /// 3\. Register the provider using *SmsStorageManager.RegisterProvider_Task*
    /// If the provider is not in "disconnected" state, this operation will be a no-op.
    /// Note: This API works only for providers that support VASA 2.0 and onwards.
    /// 
    /// ***Required privileges:*** StorageViews.ConfigureService
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidCertificate***: if the provider certificate is invalid
    /// 
    /// ***ProviderConnectionFailed***: if an error is encountered while reconnecting to
    /// the provider.
    #[inline]
    pub fn vasa_provider_reconnect_task(&self) -> Result<crate::types::structs::ManagedObjectReference> {
        let bytes = self.client.invoke("sms", "VasaProvider", &self.mo_id, "VasaProviderReconnect_Task", None)?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Refresh a CA signed certificate for the provider.
    /// 
    /// This API will be used when provider
    /// certificate is about to expire, but still within soft or hard limit window. If the
    /// provider is in "disconnected" state, this operation will be a no-op.
    /// Note: This API works only for non-IOFilter and non-VSAN providers that support VASA 2.0 and onwards.
    /// 
    /// ***Required privileges:*** StorageViews.ConfigureService
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***CertificateRefreshFailed***: if an error is encountered while refreshing
    /// CA signed certificate for the provider.
    #[inline]
    pub fn vasa_provider_refresh_certificate_task(&self) -> Result<crate::types::structs::ManagedObjectReference> {
        let bytes = self.client.invoke("sms", "VasaProvider", &self.mo_id, "VasaProviderRefreshCertificate_Task", None)?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Initiate replication in the reverse way, making the currently
    /// *FAILEDOVER* devices as sources.
    /// 
    /// ***Required privileges:*** StorageViews.ConfigureService
    ///
    /// ## Parameters:
    ///
    /// ### group_id
    /// Array of replication groups (currently in
    /// *FAILEDOVER* state) that need to be reversed.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if groupId is null or empty.
    /// 
    /// ***NotImplemented***: if the provider does not implement this function.
    /// 
    /// ***ProviderUnavailable***: if the provider is temporarily unavailable.
    /// 
    /// ***ProviderOutOfResource***: if it is not possible to perform the operation
    /// due to lack of resources.
    /// 
    /// ***InactiveProvider***: if the provider is inactive for the specified entity.
    /// 
    /// ***TooMany***: Thrown if the Provider is unable to handle the given set of
    /// replication groups in one call. The client needs to call this method based
    /// on the maxBatchSize specified in the TooMany fault. If the maxBatchSize is
    /// not specified, the client is expected to call the function for each group
    /// individually (i.e. maxBatchSize = 1).
    /// 
    /// ***ProviderBusy***: if the provider is busy and cannot process the request.
    /// 
    /// ***SmsReplicationFault***: if an error is encountered while processing the request.
    #[inline]
    pub fn reverse_replicate_group_task(&self, group_id: Option<&[crate::types::structs::ReplicationGroupId]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vasa_provider::ReverseReplicateGroupRequestType {group_id, };
        let bytes = self.client.invoke("sms", "VasaProvider", &self.mo_id, "ReverseReplicateGroup_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Revoke CA signed certificate of the provider.
    /// 
    /// This API will unregister the
    /// provider automatically.
    /// Note: This API works only for non-IOFilter and non-VSAN providers that support VASA 2.0 and onwards.
    /// 
    /// ***Required privileges:*** StorageViews.ConfigureService
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***CertificateRevocationFailed***: if an error is encountered while revoking CA signed
    /// certificate of the provider.
    #[inline]
    pub fn vasa_provider_revoke_certificate_task(&self) -> Result<crate::types::structs::ManagedObjectReference> {
        let bytes = self.client.invoke("sms", "VasaProvider", &self.mo_id, "VasaProviderRevokeCertificate_Task", None)?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Issue a sync for the given Storage Array.
    /// 
    /// ***Required privileges:*** StorageViews.View
    ///
    /// ## Parameters:
    ///
    /// ### array_id
    /// -
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if invalid input is provided.
    /// 
    /// ***ProviderSyncFailed***: if an error is encountered while
    /// executing sync operation for the
    /// provider.
    #[inline]
    pub fn vasa_provider_sync_task(&self, array_id: Option<&str>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vasa_provider::VasaProviderSyncRequestType {array_id, };
        let bytes = self.client.invoke("sms", "VasaProvider", &self.mo_id, "VasaProviderSync_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Synchronize the data between source and replica for the specified
    /// replication group.
    /// 
    /// This function will always be called at the replication
    /// target location.
    /// 
    /// ***Required privileges:*** StorageViews.ConfigureService
    ///
    /// ## Parameters:
    ///
    /// ### group_id
    /// List of replication group IDs.
    ///
    /// ### pit_name
    /// Localized name for the point-in-time snapshot created.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if groupId is null or empty, or pitName is null.
    /// 
    /// ***NotImplemented***: if the provider does not implement this function.
    /// 
    /// ***ProviderUnavailable***: if the provider is temporarily unavailable.
    /// 
    /// ***ProviderOutOfResource***: if it is not possible to perform the operation
    /// due to lack of resources.
    /// 
    /// ***InactiveProvider***: if the provider is inactive for the specified entity.
    /// 
    /// ***ProviderBusy***: if the provider is busy and cannot process the request.
    /// 
    /// ***SmsReplicationFault***: if an error is encountered while processing the request.
    /// 
    /// ***TooMany***: Thrown if the Provider is unable to handle the given set of
    /// replication groups in one call. The client needs to call this method based
    /// on the maxBatchSize specified in the TooMany fault. If the maxBatchSize is
    /// not specified, the client is expected to call the function for each group
    /// individually (i.e. maxBatchSize = 1).
    #[inline]
    pub fn sync_replication_group_task(&self, group_id: Option<&[crate::types::structs::ReplicationGroupId]>, pit_name: &str) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vasa_provider::SyncReplicationGroupRequestType {group_id, pit_name, };
        let bytes = self.client.invoke("sms", "VasaProvider", &self.mo_id, "SyncReplicationGroup_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Start a test failover for the specified replication groups.
    /// 
    /// This
    /// function will always be called at the replication target location.
    /// 
    /// ***Required privileges:*** StorageViews.ConfigureService
    ///
    /// ## Parameters:
    ///
    /// ### test_failover_param
    /// Settings for the failover.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if testFailoverParam is null or contains invalid data.
    /// 
    /// ***NotImplemented***: if the provider does not implement this function.
    /// 
    /// ***ProviderUnavailable***: if the provider is temporarily unavailable.
    /// 
    /// ***ProviderOutOfResource***: if it is not possible to perform the operation
    /// due to lack of resources.
    /// 
    /// ***InactiveProvider***: if the provider is inactive for the specified entity.
    /// 
    /// ***TooMany***: Thrown if the Provider is unable to handle the given set of
    /// replication groups in one call. The client needs to call this method based
    /// on the maxBatchSize specified in the TooMany fault. If the maxBatchSize is
    /// not specified, the client is expected to call the function for each group
    /// individually (i.e. maxBatchSize = 1).
    /// 
    /// ***ProviderBusy***: if the provider is busy and cannot process the request.
    /// 
    /// ***SmsReplicationFault***: if an error is encountered while processing the request.
    #[inline]
    pub fn test_failover_replication_group_start_task(&self, test_failover_param: &crate::types::structs::TestFailoverParam) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vasa_provider::TestFailoverReplicationGroupStartRequestType {test_failover_param, };
        let bytes = self.client.invoke("sms", "VasaProvider", &self.mo_id, "TestFailoverReplicationGroupStart_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Stop the ongoing test failover.
    /// 
    /// This function will always be called at
    /// the replication target location.
    /// 
    /// ***Required privileges:*** StorageViews.ConfigureService
    ///
    /// ## Parameters:
    ///
    /// ### group_id
    /// Array of replication groups that need to stop test.
    ///
    /// ### force
    /// \- if true, VP should force-unbind all Virtual Volumes
    /// and move the RG from INTEST to TARGET state. If false, VP will report all the
    /// Virtual Volumes which need to be cleaned up before a failover operation
    /// can be triggered. The default value will be false.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if groupId is null or empty.
    /// 
    /// ***NotImplemented***: if the provider does not implement this function.
    /// 
    /// ***ProviderUnavailable***: if the provider is temporarily unavailable.
    /// 
    /// ***ProviderOutOfResource***: if it is not possible to perform the operation
    /// due to lack of resources.
    /// 
    /// ***InactiveProvider***: if the provider is inactive for the specified
    /// replication groups.
    /// 
    /// ***TooMany***: Thrown if the Provider is unable to handle the given set of
    /// replication groups in one call. The client needs to call this method based
    /// on the maxBatchSize specified in the TooMany fault. If the maxBatchSize is
    /// not specified, the client is expected to call the function for each group
    /// individually (i.e. maxBatchSize = 1).
    /// 
    /// ***ProviderBusy***: if the provider is busy and cannot process the request.
    /// 
    /// ***SmsReplicationFault***: if an error is encountered while processing the request.
    /// 
    /// ***NotSupportedByProvider***: if the provider does not support force operation.
    #[inline]
    pub fn test_failover_replication_group_stop_task(&self, group_id: Option<&[crate::types::structs::ReplicationGroupId]>, force: bool) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vasa_provider::TestFailoverReplicationGroupStopRequestType {group_id, force, };
        let bytes = self.client.invoke("sms", "VasaProvider", &self.mo_id, "TestFailoverReplicationGroupStop_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
