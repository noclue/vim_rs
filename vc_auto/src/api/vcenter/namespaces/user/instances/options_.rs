// Auto-generated operation options

/// Optional inputs of [`Instances::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Specification of matching principals for which namespaces should be returned.
    ///
    /// This parameter was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, the behavior is equivalent to a FilterSpec with all properties missing or `null`, and this operation will return the namespaces that user making the call is authorized to access.
    pub filter: Option<crate::api::vcenter::namespaces::user::instances::FilterSpec>,
    /// List of group names.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If set, only return namespaces that are associated with the given group(s). If missing or `null`, this filter is not applied.
    pub groups: Vec<String>,
}

