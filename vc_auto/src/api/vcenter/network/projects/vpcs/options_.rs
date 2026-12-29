// Auto-generated operation options

/// Optional inputs of [`Vpcs::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers that VPC must have to match the filter (see *Vcenter.Network.Projects.Vpcs.VpcInfo.id*).
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` or empty, VPC with any ID match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.network.vpc`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.network.vpc`.
    pub ids: Vec<String>,
    /// Names that VPC must have to match the filter (see *Vcenter.Network.Projects.Vpcs.VpcInfo.name*).
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` or empty, VPC with any name match the filter.
    pub names: Vec<String>,
    /// External identifiers that VPC must have to match the filter (see *Vcenter.Network.Projects.Vpcs.VpcInfo.external_id*).
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` or empty, VPC with any external identifier match the filter.
    pub external_ids: Vec<String>,
}

