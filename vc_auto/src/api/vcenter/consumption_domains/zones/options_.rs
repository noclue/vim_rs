// Auto-generated operation options

/// Optional inputs of [`Zones::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Matches all zones corresponding to the specified set of zone identifiers.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null` or empty, results will not be filtered for specific zone identifiers.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.consumption_domains.Zone`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    pub zones: Vec<String>,
}

