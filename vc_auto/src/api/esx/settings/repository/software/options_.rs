// Auto-generated operation options

/// Optional inputs of [`Software::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Filter software specification in repository based on the image owners.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null`, the filter will match all the owners.
    pub owners: Vec<String>,
    /// Filter software specification in repository based on the display names.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null`, the filter will match all the display names.
    pub display_names: Vec<String>,
}

