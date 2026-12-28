// Auto-generated API structs

/// The Esx.Settings.Depots resource provides operations to manage Software Depots used during ESX lifecycle management.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Depots<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Depots<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Syncs the metadata from the currently configured online or umds depots. If any umds depot is set, then metadata is downloaded from that depot else metadata is downloaded from the online depots. The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `POST /api/esx/settings/depots?action=sync&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Depots_sync$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Depot sync operation spec.
    ///
    /// This parameter was added in __vSphere API 9.0.0.0__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.TimedOut*** if the service is timed out.
    ///
    /// ***Vapi.Std.Errors.Error*** if there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the service is not available.
    pub fn sync_task(
        &self,
        body: Option<&crate::api::esx::settings::depots::SyncSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/depots?action=sync&vmw-task=true")
                .body(&body)
                .json(),
        )
    }
}

/// The Esx.Settings.Inventory resource defines operations that can be performed on entities belonging to vCenter's inventory.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Inventory<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Inventory<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Applies the assigned desired software specification to hosts contained in the provided inventories. 
    ///
    /// The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Write` and `VcIntegrity.lifecycleHealth.Read`. 
    ///   -  The resource `HostSystem` referenced by the property *Esx.Settings.Inventory.EntitySpec.hosts* requires `VcIntegrity.lifecycleSoftwareRemediation.Write` and `VcIntegrity.lifecycleHealth.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Esx.Settings.Inventory.EntitySpec.clusters* requires `VcIntegrity.lifecycleSoftwareRemediation.Write` and `VcIntegrity.lifecycleHealth.Read`. 
    ///   -  The resource `Datacenter` referenced by the property *Esx.Settings.Inventory.EntitySpec.datacenters* requires `VcIntegrity.lifecycleSoftwareRemediation.Write` and `VcIntegrity.lifecycleHealth.Read`. 
    ///   -  The resource `Folder` referenced by the property *Esx.Settings.Inventory.EntitySpec.folders* requires `VcIntegrity.lifecycleSoftwareRemediation.Write` and `VcIntegrity.lifecycleHealth.Read`.
    ///
    /// `POST /api/esx/settings/inventory?action=apply&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Inventory_apply$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Apply specification.
    ///
    ///
    /// ## Returns:
    ///
    /// The result summaries of the com.vmware.esx.settings.repository.Inventory#apply operation for the inventories.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If some of the provided inventories doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If there is an unknown internal error or if the EULA has not been accepted. The accompanying error message will give more details about the failure.
    ///
    /// ***Vapi.Std.Errors.TimedOut*** If the operation times out.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn apply_task(
        &self,
        body: &crate::api::esx::settings::inventory::ApplySpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/inventory?action=apply&vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// Assign a software specification from the repository to the entities. If the input for this API is vcenter, datacenter or folder, the software specification will be assigned to all the clusters and SAH under those entities. If the input of this API is list of entities(cluster or SAH), the software specification will be assigned to only those entities.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `HostSystem` referenced by the property *Esx.Settings.Inventory.EntitySpec.hosts* requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Esx.Settings.Inventory.EntitySpec.clusters* requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `Datacenter` referenced by the property *Esx.Settings.Inventory.EntitySpec.datacenters* requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `Folder` referenced by the property *Esx.Settings.Inventory.EntitySpec.folders* requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `POST /api/esx/settings/inventory?action=assign-entities&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Inventory_assignEntities$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Describe the software specification and the inventory objects on which the specified operation will be performed.
    ///
    ///
    /// ## Returns:
    ///
    /// Assignment result of all the entities.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no software specification associated with softwareSpecId in the repository.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn assign_entities_task(
        &self,
        body: &crate::api::esx::settings::inventory::AssignEntitiesSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/inventory?action=assign-entities&vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// Runs checks on the inventories against the provided software specification or the assigned software specification before applying the desired software specification across all hosts in the inventories. 
    ///
    /// Checks if all hosts in the inventories are in a good state to be updated with the provided software specification by identifier or the assigned desired software specifications. 
    ///
    /// The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Read` and `VcIntegrity.lifecycleHealth.Read`. 
    ///   -  The resource `HostSystem` referenced by the property *Esx.Settings.Inventory.EntitySpec.hosts* requires `VcIntegrity.lifecycleSoftwareRemediation.Read` and `VcIntegrity.lifecycleHealth.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Esx.Settings.Inventory.EntitySpec.clusters* requires `VcIntegrity.lifecycleSoftwareRemediation.Read` and `VcIntegrity.lifecycleHealth.Read`. 
    ///   -  The resource `Datacenter` referenced by the property *Esx.Settings.Inventory.EntitySpec.datacenters* requires `VcIntegrity.lifecycleSoftwareRemediation.Read` and `VcIntegrity.lifecycleHealth.Read`. 
    ///   -  The resource `Folder` referenced by the property *Esx.Settings.Inventory.EntitySpec.folders* requires `VcIntegrity.lifecycleSoftwareRemediation.Read` and `VcIntegrity.lifecycleHealth.Read`.
    ///
    /// `POST /api/esx/settings/inventory?action=check&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Inventory_check$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The specification for check operation.
    ///
    ///
    /// ## Returns:
    ///
    /// The result summaries of the com.vmware.esx.settings.repository.Inventory#check operation for the inventories.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If some of the provided inventories doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***Vapi.Std.Errors.TimedOut*** If the operation times out.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn check_task(
        &self,
        body: &crate::api::esx::settings::inventory::CheckSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/inventory?action=check&vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// Extract installed image from all the entities specified in the input spec. This API works for all the clusters and SAH managed by Baselines. If the input for this API is vCenter, datacenter or folder it will fetch all the clusters and SAH managed by Baseline and extract currently installed image from these entities. If the input of this API is list of entities(cluster and SAH), it will fetch the currently installed image of defined entries only.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `HostSystem` referenced by the property *Esx.Settings.Inventory.EntitySpec.hosts* requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Esx.Settings.Inventory.EntitySpec.clusters* requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `Folder` referenced by the property *Esx.Settings.Inventory.EntitySpec.folders* requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `Datacenter` referenced by the property *Esx.Settings.Inventory.EntitySpec.datacenters* requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `POST /api/esx/settings/inventory?action=extract-installed-image&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Inventory_extractInstalledImage$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Describe the inventory objects on which the specified operation will be performed.
    ///
    ///
    /// ## Returns:
    ///
    /// installed image of all the entities.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If invalid *Esx.Settings.Inventory.ExtractInstalledImageSpec* is passed as an input.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no entity associated in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn extract_installed_image_task(
        &self,
        body: &crate::api::esx::settings::inventory::ExtractInstalledImageSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/inventory?action=extract-installed-image&vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// Scans all the hosts in provided inventories against the provided software specification by identifier or the software specifications assigned to hosts or their parents/accestors in the inventory. 
    ///
    /// The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the property *Esx.Settings.Inventory.EntitySpec.hosts* requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Esx.Settings.Inventory.EntitySpec.clusters* requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `Datacenter` referenced by the property *Esx.Settings.Inventory.EntitySpec.datacenters* requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `Folder` referenced by the property *Esx.Settings.Inventory.EntitySpec.folders* requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `POST /api/esx/settings/inventory?action=scan&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Inventory_scan$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The scan specification.
    ///
    ///
    /// ## Returns:
    ///
    /// The result summaries of the com.vmware.esx.settings.repository.Inventory#scan operation for the inventories.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If some of the provided inventories doesn't exist and/or if the provided software specification doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn scan_task(
        &self,
        body: &crate::api::esx::settings::inventory::ScanSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/inventory?action=scan&vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// Stages the assigned desired software specification to the hosts contained in the provided inventories. 
    ///
    /// The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Write`. 
    ///   -  The resource `HostSystem` referenced by the property *Esx.Settings.Inventory.EntitySpec.hosts* requires `VcIntegrity.lifecycleSoftwareRemediation.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Esx.Settings.Inventory.EntitySpec.clusters* requires `VcIntegrity.lifecycleSoftwareRemediation.Write`. 
    ///   -  The resource `Datacenter` referenced by the property *Esx.Settings.Inventory.EntitySpec.datacenters* requires `VcIntegrity.lifecycleSoftwareRemediation.Write`. 
    ///   -  The resource `Folder` referenced by the property *Esx.Settings.Inventory.EntitySpec.folders* requires `VcIntegrity.lifecycleSoftwareRemediation.Write`.
    ///
    /// `POST /api/esx/settings/inventory?action=stage&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Inventory_stage$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The stage specification.
    ///
    ///
    /// ## Returns:
    ///
    /// The result summaries of the com.vmware.esx.settings.repository.Inventory#stage operation for the inventories.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If some of the provided inventories doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***Vapi.Std.Errors.TimedOut*** If the operation times out.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn stage_task(
        &self,
        body: &crate::api::esx::settings::inventory::StageSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/inventory?action=stage&vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// Transition the cluster or SAH managed by baseline to single image. This API works for all the clusters and SAH managed by Baselines. If the input for this API is vCenter, datacenter or folder it will fetch all the clusters and SAH managed by Baselines and transition them to single image. If the input of this API is list of entities(cluster or SAH), it will transition only them to single image.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`. 
    ///   -  The resource `HostSystem` referenced by the property *Esx.Settings.Inventory.EntitySpec.hosts* requires `VcIntegrity.lifecycleSettings.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Esx.Settings.Inventory.EntitySpec.clusters* requires `VcIntegrity.lifecycleSettings.Write`. 
    ///   -  The resource `Folder` referenced by the property *Esx.Settings.Inventory.EntitySpec.folders* requires `VcIntegrity.lifecycleSettings.Write`. 
    ///   -  The resource `Datacenter` referenced by the property *Esx.Settings.Inventory.EntitySpec.datacenters* requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `POST /api/esx/settings/inventory?action=transition&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Inventory_transition$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Describe the inventory objects on which the specified operation will be performed.
    ///
    ///
    /// ## Returns:
    ///
    /// transition result of all the entities.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If invalid *Esx.Settings.Inventory.TransitionSpec* is passed as an input
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no entity associated in the system
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn transition_task(
        &self,
        body: &crate::api::esx::settings::inventory::TransitionSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/inventory?action=transition&vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// Update the VUM capability at vCenter level. This API examines all the clusters managed by Baselines (VUM) and if it finds that a cluster needs VUM operations then it will set (enable) the VUM capability at vCenter. If none of the clusters need VUM operations then it will reset (disable) VUM capability at vCenter. Example: If the workflow identifies that a given cluster has hosts belonging to different vendors then the API will determine that the cluster needs VUM operations and enable the same on vCenter.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `POST /api/esx/settings/inventory?action=update-vum-capability&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Inventory_updateVumCapability$Task`
    ///
    /// ## Returns:
    ///
    /// VUM operations are enabled or not.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn update_vum_capability_task(&self) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/inventory?action=update-vum-capability&vmw-task=true")
                .json(),
        )
    }
}

