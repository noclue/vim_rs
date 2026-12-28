// Auto-generated operation options

/// Optional inputs of [`Cluster::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers of clusters that can match the filter.
    ///
    /// If missing or `null` or empty, clusters with any identifier match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `ClusterComputeResource`.
    pub clusters: Vec<String>,
    /// Names that clusters must have to match the filter (see *Vcenter.Cluster.Info.name*).
    ///
    /// If missing or `null` or empty, clusters with any name match the filter.
    pub names: Vec<String>,
    /// Folders that must contain the cluster for the cluster to match the filter.
    ///
    /// If missing or `null` or empty, clusters in any folder match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Folder`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Folder`.
    pub folders: Vec<String>,
    /// Datacenters that must contain the cluster for the cluster to match the filter.
    ///
    /// If missing or `null` or empty, clusters in any datacenter match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Datacenter`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Datacenter`.
    pub datacenters: Vec<String>,
}

