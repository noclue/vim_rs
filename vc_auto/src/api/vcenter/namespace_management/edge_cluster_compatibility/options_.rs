// Auto-generated operation options

/// Optional inputs of [`EdgeClusterCompatibility::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Specification of matching Edge Clusters for which information should be returned.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.NamespaceManagement.EdgeClusterCompatibility.FilterSpec* with all properties missing or `null` which means all Edge Clusters match the filter.
    pub filter: Option<crate::api::vcenter::namespace_management::edge_cluster_compatibility::FilterSpec>,
}

