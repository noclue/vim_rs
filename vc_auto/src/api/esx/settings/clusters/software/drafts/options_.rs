// Auto-generated operation options

/// Optional inputs of [`Drafts::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Owners of the drafts.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null` or empty, drafts from all owners will be returned.
    pub owners: Vec<String>,
}

