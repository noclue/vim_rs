// Auto-generated operation options

/// Optional inputs of [`ConfigTargets::get`].
#[derive(Debug, Default)]
pub struct GetOptions {
    /// A set of Cluster IDs that specify for which Clusters the configuration target is requested.
    ///
    /// This property was added in __vSphere API 8.0.2.00300__.
    ///
    /// if missing or `null` or empty an error will be returned. Ability to pass unset value is left for future expansion.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `ClusterComputeResource`.
    pub clusters: Vec<String>,
    /// Specify a filter to narrow the results.
    ///
    /// Possible values:
    ///   - `DATASTORES`: Datastores category includes datastore list within a vim.vm.ConfigTarget.
    ///   - `NETWORKS`: Networks category includes network, opaqueNetwork, distributedVirtualPortgroup, distributedVirtualSwitch and legacyNetworkInfo within a vim.vm.ConfigTarget.
    ///   - `DEVICES`: Devices category includes cdRom, serial, parallel, sound, usb, floppy, scsiPassthrough, pciPassthrough, sriov, vFlashModule and sharedGpuPassthroughTypes within a vim.vm.ConfigTarget.
    ///   - `DISKS`: Disks category includes scsiDisk and ideDisk within a vim.vm.ConfigTarget.
    ///
    ///
    /// For more information see: *Vcenter.EnvironmentBrowser.ConfigTargets.ConfigTargetSpec*.
    ///
    /// This property was added in __vSphere API 8.0.2.00300__.
    ///
    /// if missing or `null` or empty, all information for a given config target is returned.
    pub filter: Vec<crate::api::vcenter::environment_browser::config_targets::ConfigTargetSpec>,
}

