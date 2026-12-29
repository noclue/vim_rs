// Auto-generated enums

/// Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider describes the supported available edge services.
///
/// Possible values:
///   - `HAPROXY`: This constant is deprecated as of __vSphere API 9.0.0.0__. Use *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.VSPHERE_FOUNDATION* or *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.NSX_ADVANCED* instead.
///
/// *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.HAPROXY* is an HAProxy load balancer fronted by the Data Plane API. This provider is only compatible with Supervisors configured with network type *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.VSPHERE*.
///   - `NSX`: *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.NSX* specifies NSX-managed edge services. This provider is only compatible with Supervisors configured with network type *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.NSXT*. 
///
/// With this provider, an edge configuration managed by NSX will be automatically detected by the Supervisor. Upon edge detection, either edge provider *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.NSX_LB*, or if entitled to NSX Advanced Load Balancer (Avi Load Balancer), then *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.NSX_REGISTERED_AVI*, will be configured.
///   - `NSX_ADVANCED`: *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.NSX_ADVANCED* specifies the NSX Advanced Load Balancer and Ingress. This provider is only compatible with Supervisors configured with network type *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.VSPHERE*. *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.NSX_ADVANCED* maps to edge provider *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.AVI* after Supervisor enablement.
///   - `NSX_VPC`: *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.NSX_VPC* specifies NSX-managed edge services with support for Virtual Private Clouds (VPCs). This provider is only compatible with Supervisors configured with network type *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.NSX_VPC*. 
///
/// With this provider, an edge configuration managed by NSX will be automatically detected by the Supervisor. Upon edge detection, either edge provider *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.NSX_LB*, or if entitled to NSX Advanced Load Balancer (Avi Load Balancer), then *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.NSX_REGISTERED_AVI*, will be configured.
///
/// This constant was added in __vSphere API 9.0.0.0__.
///   - `VSPHERE_FOUNDATION`: *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.VSPHERE_FOUNDATION* specifies the vSphere Foundation Load Balancer. This provider is only compatible with Supervisors configured with network type *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.VSPHERE*.
///
/// This constant was added in __vSphere API 9.0.0.0__.
///
///
/// This enumeration was added in __vSphere API 8.0.0.1__.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum EdgeProvider {
    /// This constant is deprecated as of __vSphere API 9.0.0.0__. Use *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.VSPHERE_FOUNDATION* or *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.NSX_ADVANCED* instead.
    ///
    /// *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.HAPROXY* is an HAProxy load balancer fronted by the Data Plane API. This provider is only compatible with Supervisors configured with network type *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.VSPHERE*.
    Haproxy,
    /// *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.NSX* specifies NSX-managed edge services. This provider is only compatible with Supervisors configured with network type *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.NSXT*. 
    ///
    /// With this provider, an edge configuration managed by NSX will be automatically detected by the Supervisor. Upon edge detection, either edge provider *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.NSX_LB*, or if entitled to NSX Advanced Load Balancer (Avi Load Balancer), then *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.NSX_REGISTERED_AVI*, will be configured.
    Nsx,
    /// *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.NSX_ADVANCED* specifies the NSX Advanced Load Balancer and Ingress. This provider is only compatible with Supervisors configured with network type *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.VSPHERE*. *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.NSX_ADVANCED* maps to edge provider *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.AVI* after Supervisor enablement.
    NsxAdvanced,
    /// *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.NSX_VPC* specifies NSX-managed edge services with support for Virtual Private Clouds (VPCs). This provider is only compatible with Supervisors configured with network type *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.NSX_VPC*. 
    ///
    /// With this provider, an edge configuration managed by NSX will be automatically detected by the Supervisor. Upon edge detection, either edge provider *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.NSX_LB*, or if entitled to NSX Advanced Load Balancer (Avi Load Balancer), then *Vcenter.NamespaceManagement.Supervisors.Networks.Edges.EdgeProvider.NSX_REGISTERED_AVI*, will be configured.
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    NsxVpc,
    /// *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.VSPHERE_FOUNDATION* specifies the vSphere Foundation Load Balancer. This provider is only compatible with Supervisors configured with network type *Vcenter.NamespaceManagement.Supervisors.Networks.Workload.NetworkType.VSPHERE*.
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    VsphereFoundation,
    /// Enumeration value not known at compile time.
    Other_(String),
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown: string_variant
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    fn midiserde_classify(midiserde_text: &::core::primitive::str) -> EdgeProvider {
        match midiserde_text {
            "HAPROXY" => EdgeProvider::Haproxy,
            "NSX" => EdgeProvider::Nsx,
            "NSX_ADVANCED" => EdgeProvider::NsxAdvanced,
            "NSX_VPC" => EdgeProvider::NsxVpc,
            "VSPHERE_FOUNDATION" => EdgeProvider::VsphereFoundation,
            _ => EdgeProvider::Other_(::std::borrow::ToOwned::to_owned(midiserde_text)),
        }
    }
    impl ::midiserde::Deserialize for EdgeProvider {
        fn begin(
            midiserde_value: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_value)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<EdgeProvider> {
        fn string(
            &mut self,
            midiserde_text: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<()> {
            let midiserde_value = midiserde_classify(midiserde_text);
            self.out = ::core::option::Option::Some(midiserde_value);
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_wire(midiserde_this: &EdgeProvider) -> &::core::primitive::str {
        match midiserde_this {
            EdgeProvider::Haproxy => "HAPROXY",
            EdgeProvider::Nsx => "NSX",
            EdgeProvider::NsxAdvanced => "NSX_ADVANCED",
            EdgeProvider::NsxVpc => "NSX_VPC",
            EdgeProvider::VsphereFoundation => "VSPHERE_FOUNDATION",
            EdgeProvider::Other_(midiserde_payload) => midiserde_payload,
        }
    }
    impl ::midiserde::Serialize for EdgeProvider {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Str(
                ::std::borrow::Cow::Borrowed(midiserde_wire(self)),
            )
        }
    }
};

/// The Vcenter.NamespaceManagement.Networks.Edges.LoadBalancerSize schema enumerates load balancer sizes supported by NSX.
///
/// Possible values:
///   - `SMALL`: *Vcenter.NamespaceManagement.Networks.Edges.LoadBalancerSize.SMALL* is a load balancer that hosts up to 20 virtual servers.
///   - `MEDIUM`: *Vcenter.NamespaceManagement.Networks.Edges.LoadBalancerSize.MEDIUM* is a load balancer that hosts up to 100 virtual servers.
///   - `LARGE`: *Vcenter.NamespaceManagement.Networks.Edges.LoadBalancerSize.LARGE* is a load balancer that hosts up to 1000 virtual servers.
///
///
/// This enumeration was added in __vSphere API 8.0.0.1__.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum LoadBalancerSize {
    /// *Vcenter.NamespaceManagement.Networks.Edges.LoadBalancerSize.SMALL* is a load balancer that hosts up to 20 virtual servers.
    Small,
    /// *Vcenter.NamespaceManagement.Networks.Edges.LoadBalancerSize.MEDIUM* is a load balancer that hosts up to 100 virtual servers.
    Medium,
    /// *Vcenter.NamespaceManagement.Networks.Edges.LoadBalancerSize.LARGE* is a load balancer that hosts up to 1000 virtual servers.
    Large,
    /// Enumeration value not known at compile time.
    Other_(String),
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown: string_variant
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    fn midiserde_classify(midiserde_text: &::core::primitive::str) -> LoadBalancerSize {
        match midiserde_text {
            "SMALL" => LoadBalancerSize::Small,
            "MEDIUM" => LoadBalancerSize::Medium,
            "LARGE" => LoadBalancerSize::Large,
            _ => {
                LoadBalancerSize::Other_(
                    ::std::borrow::ToOwned::to_owned(midiserde_text),
                )
            }
        }
    }
    impl ::midiserde::Deserialize for LoadBalancerSize {
        fn begin(
            midiserde_value: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_value)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<LoadBalancerSize> {
        fn string(
            &mut self,
            midiserde_text: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<()> {
            let midiserde_value = midiserde_classify(midiserde_text);
            self.out = ::core::option::Option::Some(midiserde_value);
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_wire(midiserde_this: &LoadBalancerSize) -> &::core::primitive::str {
        match midiserde_this {
            LoadBalancerSize::Small => "SMALL",
            LoadBalancerSize::Medium => "MEDIUM",
            LoadBalancerSize::Large => "LARGE",
            LoadBalancerSize::Other_(midiserde_payload) => midiserde_payload,
        }
    }
    impl ::midiserde::Serialize for LoadBalancerSize {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Str(
                ::std::borrow::Cow::Borrowed(midiserde_wire(self)),
            )
        }
    }
};

/// Vcenter.NamespaceManagement.Networks.Edges.NSXRoutingMode enum defines an enumeration of available routing modes.
///
/// Possible values:
///   - `ROUTED`: *Vcenter.NamespaceManagement.Networks.Edges.NSXRoutingMode.ROUTED* configures NSX to route directly to Pods cluster IP addresses.
///   - `NAT`: *Vcenter.NamespaceManagement.Networks.Edges.NSXRoutingMode.NAT* uses network address translation and the *Vcenter.NamespaceManagement.Networks.Edges.NSXConfig.egress_IP_ranges* to route traffic out of the cluster.
///
///
/// This enumeration was added in __vSphere API 8.0.0.1__.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum NsxRoutingMode {
    /// *Vcenter.NamespaceManagement.Networks.Edges.NSXRoutingMode.ROUTED* configures NSX to route directly to Pods cluster IP addresses.
    Routed,
    /// *Vcenter.NamespaceManagement.Networks.Edges.NSXRoutingMode.NAT* uses network address translation and the *Vcenter.NamespaceManagement.Networks.Edges.NSXConfig.egress_IP_ranges* to route traffic out of the cluster.
    Nat,
    /// Enumeration value not known at compile time.
    Other_(String),
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown: string_variant
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    fn midiserde_classify(midiserde_text: &::core::primitive::str) -> NsxRoutingMode {
        match midiserde_text {
            "ROUTED" => NsxRoutingMode::Routed,
            "NAT" => NsxRoutingMode::Nat,
            _ => NsxRoutingMode::Other_(::std::borrow::ToOwned::to_owned(midiserde_text)),
        }
    }
    impl ::midiserde::Deserialize for NsxRoutingMode {
        fn begin(
            midiserde_value: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_value)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<NsxRoutingMode> {
        fn string(
            &mut self,
            midiserde_text: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<()> {
            let midiserde_value = midiserde_classify(midiserde_text);
            self.out = ::core::option::Option::Some(midiserde_value);
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_wire(midiserde_this: &NsxRoutingMode) -> &::core::primitive::str {
        match midiserde_this {
            NsxRoutingMode::Routed => "ROUTED",
            NsxRoutingMode::Nat => "NAT",
            NsxRoutingMode::Other_(midiserde_payload) => midiserde_payload,
        }
    }
    impl ::midiserde::Serialize for NsxRoutingMode {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Str(
                ::std::borrow::Cow::Borrowed(midiserde_wire(self)),
            )
        }
    }
};

