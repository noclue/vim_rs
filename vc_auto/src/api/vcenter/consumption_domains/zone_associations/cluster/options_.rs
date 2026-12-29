// Auto-generated operation options

/// Optional inputs of [`Cluster::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Zone-cluster associations will be filtered such that each association that is returned will have a cluster identifier from this set of specified cluster identifiers.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null` or empty, zone-cluster associations will not be filtered based on cluster identifiers. Associations with any cluster identifier will match this filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `ClusterComputeResource`.
    pub clusters: Vec<String>,
    /// Zone-cluster associations will be filtered such that each association that is returned will have a zone identifier from this set of specified zone identifiers.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null` or empty, zone-cluster associations will not be filtered based on zone identifiers. Associations with any zone identifier will match this filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.consumption_domains.Zone`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    pub zones: Vec<String>,
}

