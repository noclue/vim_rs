// Auto-generated operation options

/// Optional inputs of [`Connections::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// List of services to be included in the result.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// if missing or `null` or empty, the result will not be filtered by service.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.services.Service`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.services.Service`.
    pub services: Vec<String>,
    /// List of port numbers to be included in the result.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// if missing or `null` or empty, the result will not be filtered by port.
    pub ports: Vec<i64>,
}

