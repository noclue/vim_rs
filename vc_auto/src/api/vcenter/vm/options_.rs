// Auto-generated operation options

/// Optional inputs of [`Vm::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Identifiers of virtual machines that can match the filter.
    ///
    /// If missing or `null` or empty, virtual machines with any identifier match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `VirtualMachine`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `VirtualMachine`.
    pub vms: Vec<String>,
    /// Names that virtual machines must have to match the filter (see *Vcenter.VM.Info.name*).
    ///
    /// If missing or `null` or empty, virtual machines with any name match the filter.
    pub names: Vec<String>,
    /// Folders that must contain the virtual machine for the virtual machine to match the filter.
    ///
    /// If missing or `null` or empty, virtual machines in any folder match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Folder`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Folder`.
    pub folders: Vec<String>,
    /// Datacenters that must contain the virtual machine for the virtual machine to match the filter.
    ///
    /// If missing or `null` or empty, virtual machines in any datacenter match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `Datacenter`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `Datacenter`.
    pub datacenters: Vec<String>,
    /// Hosts that must contain the virtual machine for the virtual machine to match the filter.
    ///
    /// If missing or `null` or empty, virtual machines on any host match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub hosts: Vec<String>,
    /// Clusters that must contain the virtual machine for the virtual machine to match the filter.
    ///
    /// If missing or `null` or empty, virtual machines in any cluster match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `ClusterComputeResource`.
    pub clusters: Vec<String>,
    /// Resource pools that must contain the virtual machine for the virtual machine to match the filter.
    ///
    /// If missing or `null` or empty, virtual machines in any resource pool match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `ResourcePool`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `ResourcePool`.
    pub resource_pools: Vec<String>,
    /// Power states that a virtual machine must be in to match the filter (see *Vcenter.Vm.Power.Info.state*.
    ///
    /// Possible values:
    ///   - `POWERED_OFF`: The virtual machine is powered off.
    ///   - `POWERED_ON`: The virtual machine is powered on.
    ///   - `SUSPENDED`: The virtual machine is suspended.
    ///
    ///
    /// For more information see: *Vcenter.Vm.Power.State*.
    ///
    /// If missing or `null` or empty, virtual machines in any power state match the filter.
    pub power_states: Vec<crate::api::vcenter::vm::power::State>,
}

