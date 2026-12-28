// Auto-generated operation options

/// Optional inputs of [`ConfigOptionDescriptors::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// A set of Cluster IDs that specify for which Clusters the configuration option descriptors are requested.
    ///
    /// This property was added in __vSphere API 8.0.2.00300__.
    ///
    /// if missing or `null` or empty an error will be returned. Ability to pass unset value is left for future expansion.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `ClusterComputeResource`.
    pub clusters: Vec<String>,
}

