// Auto-generated operation options

/// Optional inputs of [`ManagementServices::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers of Management Services.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.namespace_management.supervisor.ManagementService`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.namespace_management.supervisor.ManagementService`.
    pub management_services: Vec<String>,
}

