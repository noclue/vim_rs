// Auto-generated operation options

/// Optional inputs of [`Vm::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers of virtual machines that can match the filter
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` or empty, virtual machines with any identifier matches the filter
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `VirtualMachine`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `VirtualMachine`.
    pub vms: Vec<String>,
}

