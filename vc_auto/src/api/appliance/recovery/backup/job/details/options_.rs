// Auto-generated operation options

/// Optional inputs of [`Details::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers of backup jobs that can match the filter.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` the filter will match all the backup jobs.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.appliance.recovery.backup.job`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.appliance.recovery.backup.job`.
    pub jobs: Vec<String>,
}

