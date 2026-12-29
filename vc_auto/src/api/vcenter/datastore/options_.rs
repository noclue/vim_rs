// Auto-generated operation options

/// Optional inputs of [`Datastore::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers of datastores that can match the filter.
    ///
    /// If missing or `null` or empty, datastores with any identifier match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Datastore`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Datastore`.
    pub datastores: Vec<String>,
    /// Names that datastores must have to match the filter (see *Vcenter.Datastore.Info.name*).
    ///
    /// If missing or `null` or empty, datastores with any name match the filter.
    pub names: Vec<String>,
    /// Types that datastores must have to match the filter (see *Vcenter.Datastore.Summary.type*).
    ///
    /// Possible values:
    ///   - `VMFS`: VMware File System (ESX Server only).
    ///   - `NFS`: Network file system v3 (linux & esx servers only).
    ///   - `NFS41`: Network file system v4.1 (linux & esx servers only).
    ///   - `CIFS`: Common Internet File System.
    ///   - `VSAN`: Virtual SAN (ESX Server only).
    ///   - `VFFS`: Flash Read Cache (ESX Server only).
    ///   - `VVOL`: vSphere Virtual Volume (ESX Server only).
    ///
    ///
    /// For more information see: *Vcenter.Datastore.Type*.
    ///
    /// If missing or `null` or empty, datastores with any type match the filter.
    pub types: Vec<crate::api::vcenter::datastore::Type>,
    /// Folders that must contain the datastore for the datastore to match the filter.
    ///
    /// If missing or `null` or empty, datastores in any folder match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Folder`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Folder`.
    pub folders: Vec<String>,
    /// Datacenters that must contain the datastore for the datastore to match the filter.
    ///
    /// If missing or `null` or empty, datastores in any datacenter match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Datacenter`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Datacenter`.
    pub datacenters: Vec<String>,
}

