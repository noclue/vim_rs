// Auto-generated operation options

/// Optional inputs of [`DistributedSwitchCompatibility::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Specification of matching Distributed Switches for which information should be returned.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.NamespaceManagement.DistributedSwitchCompatibility.FilterSpec* with all properties missing or `null` which means all Distributed Switches match the filter.
    pub filter: Option<crate::api::vcenter::namespace_management::distributed_switch_compatibility::FilterSpec>,
}

