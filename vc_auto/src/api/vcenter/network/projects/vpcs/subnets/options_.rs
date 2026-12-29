// Auto-generated operation options

/// Optional inputs of [`Subnets::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers that subnet must have to match the filter (see *Vcenter.Network.Projects.Vpcs.Subnets.SubnetInfo.id*).
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` or empty, subnets with any ID match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.network.subnet`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.network.subnet`.
    pub ids: Vec<String>,
    /// Names that subnet must have to match the filter (see *Vcenter.Network.Projects.Vpcs.Subnets.SubnetInfo.name*).
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` or empty, subnets with any name match the filter.
    pub names: Vec<String>,
    /// External identifiers that subnet must have to match the filter (see *Vcenter.Network.Projects.Vpcs.Subnets.SubnetInfo.external_id*).
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` or empty, subnets with any external identifier match the filter.
    pub external_ids: Vec<String>,
}

