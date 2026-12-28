// Auto-generated operation options

/// Optional inputs of [`Associations::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// The specification of a page to be retrieved.
    ///
    /// If missing or `null`, the first page will be retrieved.
    pub iterate: Option<crate::api::vcenter::tagging::associations::IterationSpec>,
}

