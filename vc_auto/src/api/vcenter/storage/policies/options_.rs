// Auto-generated operation options

/// Optional inputs of [`Policies::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers of storage policies that can match the filter.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` or empty, storage policies with any identifiers match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.StoragePolicy`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.StoragePolicy`.
    pub policies: Vec<String>,
}

