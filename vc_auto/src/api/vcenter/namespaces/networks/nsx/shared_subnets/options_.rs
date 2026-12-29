// Auto-generated operation options

/// Optional inputs of [`SharedSubnets::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifies the set of vSphere Zones for the vSphere Namespace.
    ///
    /// This property was added in __vSphere API 9.1.1.0__.
    ///
    /// If missing or `null`, the vSphere Namespace will use the same zones for Supervisor, *Vcenter.Namespaces.Networks.Nsx.SharedSubnets.FilterSpec.supervisor* needs to be set.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.consumption_domains.Zone`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    pub zones: Vec<String>,
}

