// Auto-generated operation options

/// Optional inputs of [`ResourcePool::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers of resource pools that can match the filter.
    ///
    /// If missing or `null` or empty, resource pools with any identifier match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `ResourcePool`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `ResourcePool`.
    pub resource_pools: Vec<String>,
    /// Names that resource pools must have to match the filter (see *Vcenter.ResourcePool.Info.name*).
    ///
    /// If missing or `null` or empty, resource pools with any name match the filter.
    pub names: Vec<String>,
    /// Resource pools that must contain the resource pool for the resource pool to match the filter.
    ///
    /// If missing or `null` or empty, resource pools in any resource pool match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `ResourcePool`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `ResourcePool`.
    pub parent_resource_pools: Vec<String>,
    /// Datacenters that must contain the resource pool for the resource pool to match the filter.
    ///
    /// If missing or `null` or empty, resource pools in any datacenter match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Datacenter`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Datacenter`.
    pub datacenters: Vec<String>,
    /// Hosts that must contain the resource pool for the resource pool to match the filter.
    ///
    /// If missing or `null` or empty, resource pools in any host match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub hosts: Vec<String>,
    /// Clusters that must contain the resource pool for the resource pool to match the filter.
    ///
    /// If missing or `null` or empty, resource pools in any cluster match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `ClusterComputeResource`.
    pub clusters: Vec<String>,
}

