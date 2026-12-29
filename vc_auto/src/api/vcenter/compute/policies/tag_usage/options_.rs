// Auto-generated operation options

/// Optional inputs of [`TagUsage::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers that compute policies must have to match the filter.
    ///
    /// This property was added in __vSphere API 7.0.3.0__.
    ///
    /// If missing or `null` or empty, then tags used by any policy match this filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.compute.Policy`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.compute.Policy`.
    pub policies: Vec<String>,
    /// Identifiers that tags must have to match the filter.
    ///
    /// This property was added in __vSphere API 7.0.3.0__.
    ///
    /// If missing or `null` or empty, then tags with any tag identifier match this filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.cis.tagging.Tag`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.cis.tagging.Tag`.
    pub tags: Vec<String>,
    /// Identifiers that tag types must have to match the filter.
    ///
    /// This property was added in __vSphere API 7.0.3.0__.
    ///
    /// If missing or `null` or empty, then tags of any type match this filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vapi.resource`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vapi.resource`.
    pub tag_types: Vec<String>,
    /// Names that the policies must have to match the filter.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null` or empty, then policies of any name match this filter.
    pub policy_names: Vec<String>,
    /// Capabilities that the policies must have to match the filter.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null` or empty, then policies of any capability match this filter.
    pub capabilities: Vec<String>,
}

