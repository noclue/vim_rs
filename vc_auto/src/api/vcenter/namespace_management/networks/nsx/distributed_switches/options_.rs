// Auto-generated operation options

/// Optional inputs of [`DistributedSwitches::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Specification of matching Distributed Switches for which information should be returned.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.NamespaceManagement.Networks.Nsx.DistributedSwitches.FilterSpec* with all properties missing or `null` which means all Distributed Switches will be returned.
    pub filter: Option<crate::api::vcenter::namespace_management::networks::nsx::distributed_switches::FilterSpec>,
    /// Zone compatibility criteria. If zones are specified, the common distributed switches across the given zones will returned. A distributed switch is considered common if it is present in all of the vSphere clusters in a given zone. This must not be specified if *Vcenter.NamespaceManagement.Networks.Nsx.DistributedSwitches.FilterSpec.cluster* is specified.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.consumption_domains.Zone`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    pub zones: Vec<String>,
}

