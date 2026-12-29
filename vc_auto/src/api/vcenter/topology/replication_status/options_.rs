// Auto-generated operation options

/// Optional inputs of [`ReplicationStatus::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifier that a vCenter and Platform Services Controller node must have to match the filter. (see *Vcenter.Topology.ReplicationStatus.Summary.node*).
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// If missing or `null` or empty, all vCenter and Platform Services Controller nodes of type VCSA_EMBEDDED/PSC_EXTERNAL match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.VCenter.name`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.VCenter.name`.
    pub nodes: Vec<String>,
}

