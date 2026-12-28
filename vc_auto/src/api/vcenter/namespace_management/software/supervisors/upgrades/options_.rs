// Auto-generated operation options

/// Optional inputs of [`Upgrades::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers of Supervisors to filter the upgrade summaries.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, filtering on a particular Supervisor will not occur.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    pub supervisors: Vec<String>,
}

