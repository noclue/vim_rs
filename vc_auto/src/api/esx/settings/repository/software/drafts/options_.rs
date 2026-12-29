// Auto-generated operation options

/// Optional inputs of [`Drafts::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Software specification identifier for which the draft is created. If the software specification identifier is set to -1, global software drafts are returned.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` or empty, drafts from all software specification identifiers are returned.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.esx.settings.repository.software_spec`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.esx.settings.repository.software_spec`.
    pub software_spec_ids: Vec<String>,
    /// Owners of the drafts.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` or empty, drafts from all owners will be returned.
    pub owners: Vec<String>,
}

