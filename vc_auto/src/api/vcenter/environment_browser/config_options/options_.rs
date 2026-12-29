// Auto-generated operation options

/// Optional inputs of [`ConfigOptions::get`].
#[derive(Debug, Default)]
pub struct GetOptions {
    /// The clusters whose config option are requested.
    ///
    /// This property was added in __vSphere API 8.0.2.00300__.
    ///
    /// if missing or `null` or empty an InvalidArgument error is returned. missing or `null` is allowed for future extensibility e.g. generating options for hosts, VM etc.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `ClusterComputeResource`.
    pub clusters: Vec<String>,
    /// Filter the set of Guest OSs for which descriptors will be returned.
    ///
    /// This property was added in __vSphere API 8.0.2.00300__.
    ///
    /// if missing or `null` all guest OS descriptors are returned.
    pub guest_ids: Vec<String>,
}

