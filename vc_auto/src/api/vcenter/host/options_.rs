// Auto-generated operation options

/// Optional inputs of [`Host::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Specification of matching hosts for which information should be returned.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.Host.FilterSpec* with all properties missing or `null` which means all hosts match the filter.
    pub filter: Option<crate::api::vcenter::host::FilterSpec>,
    /// Identifiers of hosts that can match the filter.
    ///
    /// If missing or `null` or empty, hosts with any identifier match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub hosts: Vec<String>,
    /// Names that hosts must have to match the filter (see *Vcenter.Host.Summary.name*).
    ///
    /// If missing or `null` or empty, hosts with any name match the filter.
    pub names: Vec<String>,
    /// Folders that must contain the hosts for the hosts to match the filter.
    ///
    /// If missing or `null` or empty, hosts in any folder match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Folder`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Folder`.
    pub folders: Vec<String>,
    /// Datacenters that must contain the hosts for the hosts to match the filter.
    ///
    /// If missing or `null` or empty, hosts in any datacenter match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Datacenter`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Datacenter`.
    pub datacenters: Vec<String>,
    /// Clusters that must contain the hosts for the hosts to match the filter.
    ///
    /// If missing or `null` or empty, hosts in any cluster and hosts that are not in a cluster match the filter. If this property is not empty and *Vcenter.Host.FilterSpec.standalone* is true, no hosts will match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `ClusterComputeResource`.
    pub clusters: Vec<String>,
    /// Connection states that a host must be in to match the filter (see *Vcenter.Host.Summary.connection_state*.
    ///
    /// Possible values:
    ///   - `CONNECTED`: Host is connected to the vCenter Server
    ///   - `DISCONNECTED`: Host is disconnected from the vCenter Server
    ///   - `NOT_RESPONDING`: VirtualCenter is not receiving heartbeats from the server. The state automatically changes to connected once heartbeats are received again.
    ///
    ///
    /// For more information see: *Vcenter.Host.ConnectionState*.
    ///
    /// If missing or `null` or empty, hosts in any connection state match the filter.
    pub connection_states: Vec<crate::api::vcenter::host::ConnectionState>,
    /// UUID of hosts that can match the filter. Maps to "UUID" in SMBIOS: System Information (Type 1) and offset 08h
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` or empty, hosts with any identifier match the filter.
    pub host_uuids: Vec<String>,
}

