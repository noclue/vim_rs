// Auto-generated operation options

/// Optional inputs of [`Edges::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Specification of matching Edges for which information should be returned.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.NamespaceManagement.Networks.Nsx.Edges.FilterSpec* with all properties missing or `null` which means all Edges will be returned.
    pub filter: Option<crate::api::vcenter::namespace_management::networks::nsx::edges::FilterSpec>,
    /// Distributed switch UUID criteria. If distributed switches identifiers are specified, they will be used to filter the Edges. To obtain the available distributed switch UUIDs, use: *GET /vcenter/namespace-management/networks/nsx/distributed-switches*.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `vSphereDistributedSwitch`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `vSphereDistributedSwitch`.
    pub distributed_switch: Vec<String>,
}

