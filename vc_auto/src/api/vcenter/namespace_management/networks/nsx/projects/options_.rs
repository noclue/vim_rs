// Auto-generated operation options

/// Optional inputs of [`Projects::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Specification of matching Projects for which information should be returned.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.NamespaceManagement.Networks.Nsx.Projects.FilterSpec* with all properties missing or `null` which means all Projects will be returned.
    pub filter: Option<crate::api::vcenter::namespace_management::networks::nsx::projects::FilterSpec>,
}

