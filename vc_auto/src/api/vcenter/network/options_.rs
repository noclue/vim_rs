// Auto-generated operation options

/// Optional inputs of [`Network::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers of networks that can match the filter.
    ///
    /// If missing or `null` or empty, networks with any identifier match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Network`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Network`.
    pub networks: Vec<String>,
    /// Names that networks must have to match the filter (see *Vcenter.Network.Summary.name*).
    ///
    /// If missing or `null` or empty, networks with any name match the filter.
    pub names: Vec<String>,
    /// Types that networks must have to match the filter (see *Vcenter.Network.Summary.type*).
    ///
    /// Possible values:
    ///   - `STANDARD_PORTGROUP`: vSphere standard portgroup (created and managed on ESX)
    ///   - `DISTRIBUTED_PORTGROUP`: Distributed virtual portgroup (created and managed through vCenter)
    ///   - `OPAQUE_NETWORK`: A network whose configuration is managed outside of vSphere. The identifier and name of the network is made available through vSphere so that host and virtual machine virtual ethernet devices can connect to them.
    ///
    ///
    /// For more information see: *Vcenter.Network.Type*.
    ///
    /// If missing or `null`, networks with any type match the filter.
    pub types: Vec<crate::api::vcenter::network::Type>,
    /// Folders that must contain the network for the network to match the filter.
    ///
    /// If missing or `null` or empty, networks in any folder match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Folder`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Folder`.
    pub folders: Vec<String>,
    /// Datacenters that must contain the network for the network to match the filter.
    ///
    /// If missing or `null` or empty, networks in any datacenter match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Datacenter`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Datacenter`.
    pub datacenters: Vec<String>,
}

