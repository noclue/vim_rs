// Auto-generated operation options

/// Optional inputs of [`Archives::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Set of parameters that can be used to constrain the results of the operation.
    ///
    /// if missing or `null` all records will be returned.
    pub filter: Option<crate::api::vcenter::namespace_management::supervisors::recovery::backup::archives::FilterSpec>,
}

