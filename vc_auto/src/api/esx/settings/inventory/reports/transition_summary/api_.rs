// Auto-generated API structs

/// The Esx.Settings.Inventory.Reports.TransitionSummary.Clusters resource provides operations to fetch the installed image report and transition status for given clusters. The transition operation refers to transitioning a baseline managed entity to image managed entity.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Clusters<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Clusters<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the image and transition summary of the clusters defined in the *Esx.Settings.Inventory.Reports.TransitionSummary.Clusters.GetParams* as an input.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Esx.Settings.Inventory.Reports.TransitionSummary.Clusters.GetParams.clusters* requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `Folder` referenced by the property *Esx.Settings.Inventory.Reports.TransitionSummary.Clusters.GetParams.folders* requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `Datacenter` referenced by the property *Esx.Settings.Inventory.Reports.TransitionSummary.Clusters.GetParams.datacenters* requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/inventory/reports/transition-summary/clusters`
    ///
    /// Operation ID: `Esx.Settings.Inventory.Reports.TransitionSummary.Clusters_get`
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// Describe the inventory objects on which the specified operation will be performed.
    ///
    ///
    /// ## Returns:
    ///
    /// Summary containing image details and transition status of the entities passed in input
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If invalid *Esx.Settings.Inventory.Reports.TransitionSummary.Clusters.GetParams* is passed as an input
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller is not authorized to invoke the interface.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If some of the provided inventories doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will contain more details.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        spec: &crate::api::esx::settings::inventory::reports::transition_summary::clusters::GetParams,
        options: &crate::api::esx::settings::inventory::reports::transition_summary::clusters::GetOptions,
    ) -> C::Output<crate::api::esx::settings::inventory::reports::transition_summary::clusters::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/inventory/reports/transition-summary/clusters")
                .query("spec", &spec)
                .query("clusters", &options.clusters)
                .query("folders", &options.folders)
                .query("datacenters", &options.datacenters)
                .json(),
        )
    }
}

/// The Esx.Settings.Inventory.Reports.TransitionSummary.Hosts resource provides operations to fetch the installed image report and transition status for standalone hosts. The transition operation refers to transitioning a baseline managed entity to image managed entity.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Hosts<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Hosts<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the image and transition summaries of standalone hosts defined in the *Esx.Settings.Inventory.Reports.TransitionSummary.Hosts.GetParams* which is passed as an input.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `HostSystem` referenced by the property *Esx.Settings.Inventory.Reports.TransitionSummary.Hosts.GetParams.hosts* requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `Folder` referenced by the property *Esx.Settings.Inventory.Reports.TransitionSummary.Hosts.GetParams.folders* requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `Datacenter` referenced by the property *Esx.Settings.Inventory.Reports.TransitionSummary.Hosts.GetParams.datacenters* requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/inventory/reports/transition-summary/hosts`
    ///
    /// Operation ID: `Esx.Settings.Inventory.Reports.TransitionSummary.Hosts_get`
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// Describe the inventory objects on which the specified operation will be performed.
    ///
    ///
    /// ## Returns:
    ///
    /// Summary containing image details and transition status of the entities passed in input
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If invalid *Esx.Settings.Inventory.Reports.TransitionSummary.Hosts.GetParams* is passed as an input
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller is not authorized to invoke the interface.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If some of the provided inventories doesn't exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will contain more details.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        spec: &crate::api::esx::settings::inventory::reports::transition_summary::hosts::GetParams,
        options: &crate::api::esx::settings::inventory::reports::transition_summary::hosts::GetOptions,
    ) -> C::Output<crate::api::esx::settings::inventory::reports::transition_summary::hosts::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/inventory/reports/transition-summary/hosts")
                .query("spec", &spec)
                .query("hosts", &options.hosts)
                .query("folders", &options.folders)
                .query("datacenters", &options.datacenters)
                .json(),
        )
    }
}

