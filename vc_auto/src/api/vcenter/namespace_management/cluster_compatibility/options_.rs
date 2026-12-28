// Auto-generated operation options

/// Optional inputs of [`ClusterCompatibility::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Specification of matching clusters for which information should be returned.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.NamespaceManagement.ClusterCompatibility.FilterSpec* with all properties missing or `null` which means all NSX clusters the user is authorized to view will be returned.
    pub filter: Option<crate::api::vcenter::namespace_management::cluster_compatibility::FilterSpec>,
}

/// Optional inputs of [`ClusterCompatibility::list_v2`].
#[derive(Debug, Default)]
pub struct ListV2Options {
    /// A list of vSphere Zone identifiers which will be used to filter vSphere Zones that correspond to this specific set of identifiers.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null` or empty, results will not be filtered for specific vSphere Zone identifiers.
    pub zones: Vec<String>,
    /// Specification of matching vSphere clusters for which information should be returned.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.NamespaceManagement.ClusterCompatibility.FilterSpecV2* with all properties missing or `null` which means all NSX clusters the user is authorized to view will be returned.
    pub cluster_filter: Option<crate::api::vcenter::namespace_management::cluster_compatibility::FilterSpecV2>,
}

