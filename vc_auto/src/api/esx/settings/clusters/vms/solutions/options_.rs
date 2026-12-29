// Auto-generated operation options

/// Optional inputs of [`Solutions::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Solutions to return desired specification for.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// if missing or `null` or empty the desired specification of all solutions in the cluster to be returned.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.esx.settings.vms.SystemVmSolution`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.esx.settings.vms.SystemVmSolution`.
    pub solutions: Vec<String>,
}

