// Auto-generated operation options

/// Optional inputs of [`Categories::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Categories need to have a name equal to one of the strings in this set to match the filter.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null`, then categories with any name match this filter.
    pub names: Vec<String>,
    /// The specification of a page to be retrieved.
    ///
    /// If missing or `null`, the first page will be retrieved.
    pub iterate: Option<crate::api::vcenter::tagging::categories::IterationSpec>,
}

