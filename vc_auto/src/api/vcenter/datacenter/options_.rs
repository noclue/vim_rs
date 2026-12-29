// Auto-generated operation options

/// Optional inputs of [`Datacenter::delete`].
#[derive(Debug, Default)]
pub struct DeleteOptions {
    /// If true, delete the datacenter even if it is not empty.
    ///
    /// If missing or `null` a *Vapi.Std.Errors.ResourceInUse* error will be reported if the datacenter is not empty. This is the equivalent of passing the value false.
    pub force: Option<bool>,
}

/// Optional inputs of [`Datacenter::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers of datacenters that can match the filter.
    ///
    /// If missing or `null` or empty, datacenters with any identifier match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Datacenter`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Datacenter`.
    pub datacenters: Vec<String>,
    /// Names that datacenters must have to match the filter (see *Vcenter.Datacenter.Info.name*).
    ///
    /// If missing or `null` or empty, datacenters with any name match the filter.
    pub names: Vec<String>,
    /// Folders that must contain the datacenters for the datacenter to match the filter.
    ///
    /// If missing or `null` or empty, datacenters in any folder match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Folder`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Folder`.
    pub folders: Vec<String>,
}

