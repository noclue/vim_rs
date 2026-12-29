// Auto-generated operation options

/// Optional inputs of [`TimeSeries::get`].
#[derive(Debug, Default)]
pub struct GetOptions {
    /// The namespace that the pod is running in.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    pub pod_namespace: Option<String>,
    /// The name of the pod itself.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub pod_name: Option<String>,
}

