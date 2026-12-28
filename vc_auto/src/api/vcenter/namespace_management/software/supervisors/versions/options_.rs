// Auto-generated operation options

/// Optional inputs of [`Versions::check_compatibility`].
#[derive(Debug, Default)]
pub struct CheckCompatibilityOptions {
    /// Specification to compute the compatibility for the provided Supervisor version.
    ///
    /// If missing or `null`, the compatibility check of ESX hosts will be omitted.
    pub spec: Option<crate::api::vcenter::namespace_management::software::supervisors::versions::CheckCompatibilitySpec>,
    /// List of Zones for which the compatibility of Supervisor version is being checked.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null`, the field *Vcenter.NamespaceManagement.Software.Supervisors.Versions.CheckCompatibilitySpec.cluster* or *Vcenter.NamespaceManagement.Software.Supervisors.Versions.CheckCompatibilitySpec.supervisor* should be specified.
    pub zones: Vec<String>,
}

/// Optional inputs of [`Versions::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Optional specification to constrain the candidate versions returned.
    ///
    /// This parameter was added in __vSphere API 9.1.0.0__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    pub filter: Option<crate::api::vcenter::namespace_management::software::supervisors::versions::FilterSpec>,
    /// The vSphere Zones for which the compatibility of a Supervisor version is being checked.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, cluster based lookup is performed.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.consumption_domains.Zone`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    pub zones: Vec<String>,
}

