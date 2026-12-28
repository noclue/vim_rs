// Auto-generated operation options

/// Optional inputs of [`Compatibility::check`].
#[derive(Debug, Default)]
pub struct CheckOptions {
    /// Identifier of the cluster or zones.
    ///
    /// This parameter was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.NamespaceManagement.Networks.Nsx.Projects.Vpcconnectivityprofiles.Compatibility.FilterSpec* with all properties missing or `null` which means no validation is performed.
    pub filter: Option<crate::api::vcenter::namespace_management::networks::nsx::projects::vpcconnectivityprofiles::compatibility::FilterSpec>,
    /// Identifies the set of vSphere Zones the Supervisor is enabled on.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, the Transit Gateway in the VPC Connectivity Profile does not need to span any zones.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.consumption_domains.Zone`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    pub zones: Vec<String>,
}

