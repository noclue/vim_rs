// Auto-generated operation options

/// Optional inputs of [`Projects::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers that projects must have to match the filter (see *Vcenter.Network.Projects.ProjectInfo.id*).
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` or empty, projects with any ID match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.network.project`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.network.project`.
    pub ids: Vec<String>,
    /// Names that projects must have to match the filter (see *Vcenter.Network.Projects.ProjectInfo.name*).
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` or empty, projects with any name match the filter.
    pub names: Vec<String>,
    /// External identifiers that projects must have to match the filter (see *Vcenter.Network.Projects.ProjectInfo.external_id*).
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` or empty, projects with any external identifier match the filter.
    pub external_ids: Vec<String>,
}

