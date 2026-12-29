// Auto-generated operation options

/// Optional inputs of [`Edges::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Filter by one or more edge providers.
    ///
    /// Possible values:
    ///   - `AVI`: *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.AVI* specifies the Avi Load Balancer. This edge provider is supported on Supervisors configured with network type *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.VSPHERE*.
    ///   - `HAPROXY`: This constant is deprecated as of __vSphere API 9.0.0.0__. Use *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.VSPHERE_FOUNDATION* or *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.AVI* instead.
    ///
    /// *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.HAPROXY* is an HAProxy load balancer fronted by the Data Plane API. This edge provider is supported on Supervisors configured with network type *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.VSPHERE*.
    ///   - `NSX_LB`: *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.NSX_LB* specifies the NSX Load Balancer configured on the NSX manager, specific to Supervisors configured with network type *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.NSX_VPC* or *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.NSXT*.
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    ///   - `NSX_REGISTERED_AVI`: *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.NSX_REGISTERED_AVI* specifies the NSX Advanced Load Balancer (Avi Load Balancer) configured on the NSX manager, specific to Supervisors configured with network type *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.NSX_VPC* or *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.NSXT*.
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    ///   - `VSPHERE_FOUNDATION`
    ///
    ///
    /// For more information see: *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider*.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// if missing or `null` this filter is not applied.
    pub providers: Vec<crate::api::vcenter::namespace_management::supervisors::networks::edges::EdgeProvider>,
    /// Filter by one or more unique edge identifiers.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// if missing or `null` this filter is not applied.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.namespace_management.network.edge.Edge`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.namespace_management.network.edge.Edge`.
    pub edges: Vec<String>,
    /// Filter by one or more unique edge names.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// if missing or `null` this filter is not applied.
    pub names: Vec<String>,
}

