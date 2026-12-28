// Auto-generated operation options

/// Optional inputs of [`Folder::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Specification of matching folders for which information should be returned.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.Folder.FilterSpec* with all properties missing or `null` which means all folders match the filter.
    pub filter: Option<crate::api::vcenter::folder::FilterSpec>,
    /// Identifiers of folders that can match the filter.
    ///
    /// If missing or `null` or empty, folders with any identifier match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Folder`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Folder`.
    pub folders: Vec<String>,
    /// Names that folders must have to match the filter (see *Vcenter.Folder.Summary.name*).
    ///
    /// If missing or `null` or empty, folders with any name match the filter.
    pub names: Vec<String>,
    /// Folders that must contain the folder for the folder to match the filter.
    ///
    /// If missing or `null` or empty, folder in any folder match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Folder`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Folder`.
    pub parent_folders: Vec<String>,
    /// Datacenters that must contain the folder for the folder to match the filter.
    ///
    /// If missing or `null` or empty, folder in any datacenter match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Datacenter`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Datacenter`.
    pub datacenters: Vec<String>,
}

