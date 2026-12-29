// Auto-generated operation options

/// Optional inputs of [`Nodes::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Types of the appliance that a vCenter and Platform Services Controller node must be to match the filter (see *Vcenter.Topology.Nodes.ApplianceType*.
    ///
    /// Possible values:
    ///   - `VCSA_EMBEDDED`: vCenter Server Appliance with an embedded Platform Services Controller.
    ///   - `VCSA_EXTERNAL`: vCenter Server Appliance with an external Platform Services Controller.
    ///   - `PSC_EXTERNAL`: An external Platform Services Controller.
    ///
    ///
    /// For more information see: *Vcenter.Topology.Nodes.ApplianceType*.
    ///
    /// This property was added in __vSphere API 6.7.2__.
    ///
    /// If missing or `null` or empty, node of any ApplianceType match the filter.
    pub types: Vec<crate::api::vcenter::topology::nodes::ApplianceType>,
}

