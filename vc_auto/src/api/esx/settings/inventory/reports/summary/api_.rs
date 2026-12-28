// Auto-generated API structs

/// The Esx.Settings.Inventory.Reports.Summary.Clusters resource provides operations summary report of clusters under given inventory.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Clusters<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Clusters<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the information about the software specifications from the repository assigned to clusters as well as operations summary performed on the clusters under inventory defined in the *Esx.Settings.Inventory.Reports.Summary.Clusters.GetParams* as an input.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the property *Esx.Settings.Inventory.Reports.Summary.Clusters.GetParams.clusters* requires `VcIntegrity.lifecycleSoftwareRemediation.Read`. 
    ///   -  The resource `Folder` referenced by the property *Esx.Settings.Inventory.Reports.Summary.Clusters.GetParams.folders* requires `VcIntegrity.lifecycleSoftwareRemediation.Read`. 
    ///   -  The resource `Datacenter` referenced by the property *Esx.Settings.Inventory.Reports.Summary.Clusters.GetParams.datacenters* requires `VcIntegrity.lifecycleSoftwareRemediation.Read`.
    ///
    /// `GET /api/esx/settings/inventory/reports/summary/clusters`
    ///
    /// Operation ID: `Esx.Settings.Inventory.Reports.Summary.Clusters_get`
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// Describe the inventory objects on which the specified operation will be performed.
    ///
    ///
    /// ## Returns:
    ///
    /// Summary containing the software specifications from the repository assigned to clusters and operations summary performed on the clusters under inventory passed in as input
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If invalid *Esx.Settings.Inventory.Reports.Summary.Clusters.GetParams* is passed as an input.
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
        spec: &crate::api::esx::settings::inventory::reports::summary::clusters::GetParams,
        options: &crate::api::esx::settings::inventory::reports::summary::clusters::GetOptions,
    ) -> C::Output<crate::api::esx::settings::inventory::reports::summary::clusters::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/inventory/reports/summary/clusters")
                .query("spec", &spec)
                .query("clusters", &options.clusters)
                .query("folders", &options.folders)
                .query("datacenters", &options.datacenters)
                .json(),
        )
    }
}

/// The Esx.Settings.Inventory.Reports.Summary.Hosts resource provides operations summary report of standalone hosts under given inventory.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Hosts<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Hosts<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the information about the software specifications from the repository assigned to standalone hosts as well as operations summary performed on the standalone hosts under inventory defined in the *Esx.Settings.Inventory.Reports.Summary.Hosts.GetParams* as an input.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Read`. 
    ///   -  The resource `HostSystem` referenced by the property *Esx.Settings.Inventory.Reports.Summary.Hosts.GetParams.hosts* requires `VcIntegrity.lifecycleSoftwareRemediation.Read`. 
    ///   -  The resource `Folder` referenced by the property *Esx.Settings.Inventory.Reports.Summary.Hosts.GetParams.folders* requires `VcIntegrity.lifecycleSoftwareRemediation.Read`. 
    ///   -  The resource `Datacenter` referenced by the property *Esx.Settings.Inventory.Reports.Summary.Hosts.GetParams.datacenters* requires `VcIntegrity.lifecycleSoftwareRemediation.Read`.
    ///
    /// `GET /api/esx/settings/inventory/reports/summary/hosts`
    ///
    /// Operation ID: `Esx.Settings.Inventory.Reports.Summary.Hosts_get`
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// Describe the inventory objects on which the specified operation will be performed.
    ///
    ///
    /// ## Returns:
    ///
    /// Summary containing the software specifications from the repository assigned to standalone hosts and operations summary performed on the standalone hosts under inventory passed in as input.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If invalid *Esx.Settings.Inventory.Reports.Summary.Hosts.GetParams* is passed as an input.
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
        spec: &crate::api::esx::settings::inventory::reports::summary::hosts::GetParams,
        options: &crate::api::esx::settings::inventory::reports::summary::hosts::GetOptions,
    ) -> C::Output<crate::api::esx::settings::inventory::reports::summary::hosts::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/inventory/reports/summary/hosts")
                .query("spec", &spec)
                .query("hosts", &options.hosts)
                .query("folders", &options.folders)
                .query("datacenters", &options.datacenters)
                .json(),
        )
    }
}

