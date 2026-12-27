use crate::blocking::Client;
use crate::core::client::Result;
#[derive(Clone)]
pub struct HealthUpdateManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HealthUpdateManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Adds health update filters.
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    ///
    /// ## Parameters:
    ///
    /// ### provider_id
    /// The provider identifier.
    ///
    /// ### filter_name
    /// The filter name.
    ///
    /// ### info_ids
    /// The list of HealthUpdateInfo IDs that should be
    /// filtered.
    ///
    /// ## Returns:
    ///
    /// The filter identifier.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no provider with this id is registered.
    /// 
    /// ***InvalidArgument***: - If filter name exceeds the maximum length
    /// limit of 56 characters.
    /// \- If a filter with this name already exists for
    /// this provider.
    /// \- If infoIds list contains a HealthUpdateInfo id
    /// which is not associated with the specified
    /// provider.
    /// \- If there are duplicate HealthUpdateInfo ids
    /// in the infoIds list.
    #[inline]
    pub fn add_filter(&self, provider_id: &str, filter_name: &str, info_ids: Option<&[String]>) -> Result<String> {
        let input = crate::mo::health_update_manager::AddFilterRequestType {provider_id, filter_name, info_ids, };
        let bytes = self.client.invoke("", "HealthUpdateManager", &self.mo_id, "AddFilter", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Add entities on which this filter is configured.
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    ///
    /// ## Parameters:
    ///
    /// ### filter_id
    /// The filter id.
    ///
    /// ### entities
    /// The list of additional managed entities. Only
    /// entities of type HostSystem or
    /// ClusterComputeResource are valid.
    /// 
    /// Refers instances of *ManagedEntity*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no filter with this id is registered.
    /// 
    /// ***InvalidArgument***: - If any of the entities is already associated
    /// with the specified filter.
    /// \- If there are duplicate entities in the given
    /// entities list.
    /// \- If the entities list contains an entity of
    /// type other than HostSystem and
    /// ClusterComputeResource.
    #[inline]
    pub fn add_filter_entities(&self, filter_id: &str, entities: Option<&[crate::types::structs::ManagedObjectReference]>) -> Result<()> {
        let input = crate::mo::health_update_manager::AddFilterEntitiesRequestType {filter_id, entities, };
        self.client.invoke_void("", "HealthUpdateManager", &self.mo_id, "AddFilterEntities", Some(&input))
    }
    /// The provider monitors additional managed entities.
    /// 
    /// A particular
    /// managed entity can be monitored by multiple providers.
    /// 
    /// ***Required privileges:*** HealthUpdateProvider.Update
    ///
    /// ## Parameters:
    ///
    /// ### provider_id
    /// The provider id.
    ///
    /// ### entities
    /// The entities that are newly monitored by this
    /// provider.
    /// 
    /// Refers instances of *ManagedEntity*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no provider with this id is registered.
    /// 
    /// ***NotSupported***: If the http session user does not match the user
    /// who registered the provider, or if the http
    /// session cannot be retrieved.
    /// 
    /// ***InvalidArgument***: - If any of the entities is not of type
    /// HostSystem.
    /// \- If there are duplicate entities in the given
    /// entities list.
    /// \- If any of the entities is already monitored by
    /// the specified provider.
    #[inline]
    pub fn add_monitored_entities(&self, provider_id: &str, entities: Option<&[crate::types::structs::ManagedObjectReference]>) -> Result<()> {
        let input = crate::mo::health_update_manager::AddMonitoredEntitiesRequestType {provider_id, entities, };
        self.client.invoke_void("", "HealthUpdateManager", &self.mo_id, "AddMonitoredEntities", Some(&input))
    }
    /// Check if the managed entity is monitored by the provider.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### provider_id
    /// The provider id.
    ///
    /// ### entity
    /// An entity of type HostSystem.
    /// 
    /// Refers instance of *ManagedEntity*.
    ///
    /// ## Returns:
    ///
    /// True iff the entity is monitored by this
    /// provider.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no provider with this id is registered.
    /// 
    /// ***InvalidArgument***: If the specified entity is not of type
    /// HostSystem.
    #[inline]
    pub fn has_monitored_entity(&self, provider_id: &str, entity: &crate::types::structs::ManagedObjectReference) -> Result<bool> {
        let input = crate::mo::health_update_manager::HasMonitoredEntityRequestType {provider_id, entity, };
        let bytes = self.client.invoke("", "HealthUpdateManager", &self.mo_id, "HasMonitoredEntity", Some(&input))?;
        let result: bool = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Verifies if the given provider is registered.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### id
    /// The provider id.
    ///
    /// ## Returns:
    ///
    /// True iff the provider is registered.
    #[inline]
    pub fn has_provider(&self, id: &str) -> Result<bool> {
        let input = crate::mo::health_update_manager::HasProviderRequestType {id, };
        let bytes = self.client.invoke("", "HealthUpdateManager", &self.mo_id, "HasProvider", Some(&input))?;
        let result: bool = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Report a change in health status.
    /// 
    /// ***Required privileges:*** HealthUpdateProvider.Update
    ///
    /// ## Parameters:
    ///
    /// ### provider_id
    /// The provider id.
    ///
    /// ### updates
    /// The changes in health states.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no provider with this id is registered.
    /// 
    /// ***NotSupported***: If the http session user does not match the user
    /// who registered the provider, or if the http
    /// session cannot be retrieved.
    /// 
    /// ***InvalidArgument***: - If an unknown HealthUpdate id is given.
    /// \- If updates list contains a HealthUpdate for a
    /// host which is not monitored by the specified
    /// provider.
    /// \- If updates list contains multiple
    /// HealthUpdates with the same id.
    /// \- If an existing HealthUpdate id is used in the
    /// given updates.
    /// \- If there is a HealthUpdate with green status
    /// and non-empty remediation.
    /// \- If there is a HealthUpdate with gray status.
    #[inline]
    pub fn post_health_updates(&self, provider_id: &str, updates: Option<&[crate::types::structs::HealthUpdate]>) -> Result<()> {
        let input = crate::mo::health_update_manager::PostHealthUpdatesRequestType {provider_id, updates, };
        self.client.invoke_void("", "HealthUpdateManager", &self.mo_id, "PostHealthUpdates", Some(&input))
    }
    /// Returns the list of entities on which this filter is configured.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### filter_id
    /// The filter id.
    ///
    /// ## Returns:
    ///
    /// The list of managed entities.
    /// 
    /// Refers instances of *ManagedEntity*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no filter with this id is registered.
    #[inline]
    pub fn query_filter_entities(&self, filter_id: &str) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let input = crate::mo::health_update_manager::QueryFilterEntitiesRequestType {filter_id, };
        let bytes_opt = self.client.invoke_optional("", "HealthUpdateManager", &self.mo_id, "QueryFilterEntities", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Returns the list of HealthUpdateInfos configured for this filter.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### filter_id
    /// The filter id.
    ///
    /// ## Returns:
    ///
    /// The list of identifiers of the configured
    /// HealthUpdateInfos.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no filter with this id is registered.
    #[inline]
    pub fn query_filter_info_ids(&self, filter_id: &str) -> Result<Option<Vec<String>>> {
        let input = crate::mo::health_update_manager::QueryFilterInfoIdsRequestType {filter_id, };
        let bytes_opt = self.client.invoke_optional("", "HealthUpdateManager", &self.mo_id, "QueryFilterInfoIds", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Returns the list of filters.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### provider_id
    /// The provider id.
    ///
    /// ## Returns:
    ///
    /// The list of filters identifiers.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no provider with this id is registered.
    #[inline]
    pub fn query_filter_list(&self, provider_id: &str) -> Result<Option<Vec<String>>> {
        let input = crate::mo::health_update_manager::QueryFilterListRequestType {provider_id, };
        let bytes_opt = self.client.invoke_optional("", "HealthUpdateManager", &self.mo_id, "QueryFilterList", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Returns the filter name.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### filter_id
    /// The filter id.
    ///
    /// ## Returns:
    ///
    /// The name of the filter.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no filter with this id is registered.
    #[inline]
    pub fn query_filter_name(&self, filter_id: &str) -> Result<String> {
        let input = crate::mo::health_update_manager::QueryFilterNameRequestType {filter_id, };
        let bytes = self.client.invoke("", "HealthUpdateManager", &self.mo_id, "QueryFilterName", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Returns the list of HealthUpdateInfo configured for the given provider.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### provider_id
    /// The provider id.
    ///
    /// ## Returns:
    ///
    /// The list of configured HealthUpdateInfo.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no provider with this id is registered.
    #[inline]
    pub fn query_health_update_infos(&self, provider_id: &str) -> Result<Option<Vec<crate::types::structs::HealthUpdateInfo>>> {
        let input = crate::mo::health_update_manager::QueryHealthUpdateInfosRequestType {provider_id, };
        let bytes_opt = self.client.invoke_optional("", "HealthUpdateManager", &self.mo_id, "QueryHealthUpdateInfos", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Returns the list of health updates reported by the given provider.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### provider_id
    /// The provider id.
    ///
    /// ## Returns:
    ///
    /// The list of current health updates by this provider.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no provider with this id is registered.
    #[inline]
    pub fn query_health_updates(&self, provider_id: &str) -> Result<Option<Vec<crate::types::structs::HealthUpdate>>> {
        let input = crate::mo::health_update_manager::QueryHealthUpdatesRequestType {provider_id, };
        let bytes_opt = self.client.invoke_optional("", "HealthUpdateManager", &self.mo_id, "QueryHealthUpdates", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Returns the list of managed entities monitored by the given provider.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### provider_id
    /// The provider id.
    ///
    /// ## Returns:
    ///
    /// The list of monitored managed entities.
    /// 
    /// Refers instances of *ManagedEntity*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no provider with this id is registered.
    #[inline]
    pub fn query_monitored_entities(&self, provider_id: &str) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let input = crate::mo::health_update_manager::QueryMonitoredEntitiesRequestType {provider_id, };
        let bytes_opt = self.client.invoke_optional("", "HealthUpdateManager", &self.mo_id, "QueryMonitoredEntities", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// The providers.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Returns:
    ///
    /// The list of identifiers of registered providers.
    #[inline]
    pub fn query_provider_list(&self) -> Result<Option<Vec<String>>> {
        let bytes_opt = self.client.invoke_optional("", "HealthUpdateManager", &self.mo_id, "QueryProviderList", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Query the name of the provider.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### id
    /// -
    ///
    /// ## Returns:
    ///
    /// The name of the provider.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no provider with this id is registered.
    #[inline]
    pub fn query_provider_name(&self, id: &str) -> Result<String> {
        let input = crate::mo::health_update_manager::QueryProviderNameRequestType {id, };
        let bytes = self.client.invoke("", "HealthUpdateManager", &self.mo_id, "QueryProviderName", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// The set of hosts that are in the cluster, but not monitored by
    /// the provider.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### provider_id
    /// The provider id.
    ///
    /// ### cluster
    /// The cluster.
    /// 
    /// Refers instance of *ClusterComputeResource*.
    ///
    /// ## Returns:
    ///
    /// The hosts in the cluster that are not monitored by
    /// the provider.
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no provider with this id is registered.
    #[inline]
    pub fn query_unmonitored_hosts(&self, provider_id: &str, cluster: &crate::types::structs::ManagedObjectReference) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let input = crate::mo::health_update_manager::QueryUnmonitoredHostsRequestType {provider_id, cluster, };
        let bytes_opt = self.client.invoke_optional("", "HealthUpdateManager", &self.mo_id, "QueryUnmonitoredHosts", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Registers provider.
    /// 
    /// ***Required privileges:*** HealthUpdateProvider.Register
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// The provider name. Should follow Java package
    /// naming convention to minimize name clashes with
    /// currently registered providers.
    /// For example, "com.vmware.HealthUpdateProvider".
    ///
    /// ### health_update_info
    /// The list of healthUpdateInfo that can be
    /// reported in healthUpdates.
    ///
    /// ## Returns:
    ///
    /// The identifier for the registered provider.
    #[inline]
    pub fn register_health_update_provider(&self, name: &str, health_update_info: Option<&[crate::types::structs::HealthUpdateInfo]>) -> Result<String> {
        let input = crate::mo::health_update_manager::RegisterHealthUpdateProviderRequestType {name, health_update_info, };
        let bytes = self.client.invoke("", "HealthUpdateManager", &self.mo_id, "RegisterHealthUpdateProvider", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Removes the specified filter.
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    ///
    /// ## Parameters:
    ///
    /// ### filter_id
    /// The filter id.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no filter with this id is registered.
    #[inline]
    pub fn remove_filter(&self, filter_id: &str) -> Result<()> {
        let input = crate::mo::health_update_manager::RemoveFilterRequestType {filter_id, };
        self.client.invoke_void("", "HealthUpdateManager", &self.mo_id, "RemoveFilter", Some(&input))
    }
    /// Remove entities on which this filter is configured.
    /// 
    /// ***Required privileges:*** Host.Inventory.EditCluster
    ///
    /// ## Parameters:
    ///
    /// ### filter_id
    /// The filter id.
    ///
    /// ### entities
    /// The list of removed managed entities.
    /// 
    /// Refers instances of *ManagedEntity*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no filter with this id is registered.
    /// 
    /// ***InvalidArgument***: - If there are duplicate managed entities in the
    /// given entities list.
    /// \- If there is a managed entity of type other
    /// than HostSystem and ClusterComputeResource.
    /// \- If the entities list contains an entity which
    /// is not associated with the specified filter.
    #[inline]
    pub fn remove_filter_entities(&self, filter_id: &str, entities: Option<&[crate::types::structs::ManagedObjectReference]>) -> Result<()> {
        let input = crate::mo::health_update_manager::RemoveFilterEntitiesRequestType {filter_id, entities, };
        self.client.invoke_void("", "HealthUpdateManager", &self.mo_id, "RemoveFilterEntities", Some(&input))
    }
    /// The provider monitors fewer managed entities.
    /// 
    /// ***Required privileges:*** HealthUpdateProvider.Update
    ///
    /// ## Parameters:
    ///
    /// ### provider_id
    /// The provider id.
    ///
    /// ### entities
    /// The entities that are no longer monitored by
    /// this provider.
    /// 
    /// Refers instances of *ManagedEntity*.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If no provider with this id is registered.
    /// 
    /// ***InvalidState***: If any of the entities is a part of an
    /// InfraUpdateHa cluster that has the provider
    /// enabled.
    /// 
    /// ***NotSupported***: If the http session user does not match the user
    /// who registered the provider, or if the http
    /// session cannot be retrieved.
    /// 
    /// ***InvalidArgument***: - If any of the specified entities is not of
    /// type HostSystem.
    /// \- If there are duplicate entities in the given
    /// entities list.
    /// \- If any of the entities is already not being
    /// monitored by the specified provider.
    #[inline]
    pub fn remove_monitored_entities(&self, provider_id: &str, entities: Option<&[crate::types::structs::ManagedObjectReference]>) -> Result<()> {
        let input = crate::mo::health_update_manager::RemoveMonitoredEntitiesRequestType {provider_id, entities, };
        self.client.invoke_void("", "HealthUpdateManager", &self.mo_id, "RemoveMonitoredEntities", Some(&input))
    }
    /// Unregisters the specified provider, if it exists.
    /// 
    /// A VirtualCenter
    /// Server restart implicitly unregisters all providers.
    /// 
    /// ***Required privileges:*** HealthUpdateProvider.Unregister
    ///
    /// ## Parameters:
    ///
    /// ### provider_id
    /// The provider id.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: If the specified provider is not registered.
    /// 
    /// ***InvalidState***: If the specified provider is still used in an
    /// InfraUpdateHa cluster.
    #[inline]
    pub fn unregister_health_update_provider(&self, provider_id: &str) -> Result<()> {
        let input = crate::mo::health_update_manager::UnregisterHealthUpdateProviderRequestType {provider_id, };
        self.client.invoke_void("", "HealthUpdateManager", &self.mo_id, "UnregisterHealthUpdateProvider", Some(&input))
    }
}
