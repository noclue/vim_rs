// Auto-generated operation options

/// Optional inputs of [`Hosts::get`].
#[derive(Debug, Default)]
pub struct GetOptions {
    /// List of standalone hosts on which the specified operation needs to be executed.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Inventory.Reports.TransitionSummary.Hosts.GetParams.InventoryType.HOST*.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub hosts: Vec<String>,
    /// List of folders on which the specified operation will be executed. Internally each folder entity will be expanded to individual baseline managed standalone hosts which are underneath the designated folder. If the list contains the managed object ID of the root folder, the specified operation will be executed on all baseline managed standalone hosts.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Inventory.Reports.TransitionSummary.Hosts.GetParams.InventoryType.FOLDER*.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Folder`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Folder`.
    pub folders: Vec<String>,
    /// List of the data-centers on which the specified operation will be executed. Internally each data-center entity will be expanded to individual baseline managed standalone hosts which are underneath the designated data-center.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Inventory.Reports.TransitionSummary.Hosts.GetParams.InventoryType.DATACENTER*.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Datacenter`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Datacenter`.
    pub datacenters: Vec<String>,
}

