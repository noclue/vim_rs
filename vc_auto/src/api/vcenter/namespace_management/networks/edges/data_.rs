// Auto-generated data structures

/// Vcenter.NamespaceManagement.Networks.Edges.Edge schema contains configuration for network traffic entering and exiting a Supervisor.
///
/// This schema was added in __vSphere API 8.0.0.1__.
#[derive(Debug, Default)]
pub struct Edge {
    /// *Vcenter.NamespaceManagement.Networks.Edges.Edge.id* is a unique identifier that can be referenced for updates.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If unset, an ID will be automatically generated.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.network.edge.Edge`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.namespace_management.network.edge.Edge`.
    pub id: Option<String>,
    ///
    ///
    /// *Vcenter.NamespaceManagement.Networks.Edges.Edge.load_balancer_address_ranges* defines the list of addresses that a load balancer can consume to publish Kubernetes services. This range must contain at least one IP address unless the NSX Advanced provider is selected. It is recommended to supply a large enough range to support load balancers requested for pods in the control plane and Kubernetes Clusters.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// This field must be set if *Vcenter.NamespaceManagement.Networks.Edges.Edge.provider* is not an NSX Advanced Load Balancer.
    pub load_balancer_address_ranges: Option<Vec<crate::api::vcenter::namespace_management::networks::IpRange>>,
    /// This property is deprecated as of __vSphere API 9.0.0.0__. Instead, use *Vcenter.NamespaceManagement.Networks.Edges.Edge.foundation* with provider type *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.VSPHERE_FOUNDATION* or *Vcenter.NamespaceManagement.Networks.Edges.Edge.nsx_advanced* with provider type *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.NSX_ADVANCED*.
    ///
    /// *Vcenter.NamespaceManagement.Networks.Edges.Edge.haproxy* defines configuration for the HAProxy Load Balancer.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// This property is optional and it is only relevant when the value of provider is *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.HAPROXY*.
    pub haproxy: Option<crate::api::vcenter::namespace_management::networks::edges::HaProxyConfig>,
    /// *Vcenter.NamespaceManagement.Networks.Edges.Edge.nsx* defines configuration for the NSX Load Balancer.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// This property is optional and it is only relevant when the value of provider is *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.NSX*.
    pub nsx: Option<crate::api::vcenter::namespace_management::networks::edges::NsxConfig>,
    /// *Vcenter.NamespaceManagement.Networks.Edges.Edge.nsx_advanced* defines configuration for the NSX Advanced Load Balancer and Ingress Software.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// This property is optional and it is only relevant when the value of provider is *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.NSX_ADVANCED*.
    pub nsx_advanced: Option<crate::api::vcenter::namespace_management::networks::edges::NsxAdvancedLbConfig>,
    /// *Vcenter.NamespaceManagement.Networks.Edges.Edge.foundation* defines configuration for the vSphere Foundation Load Balancer
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of provider is *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider.VSPHERE_FOUNDATION*.
    pub foundation: Option<crate::api::vcenter::namespace_management::networks::edges::VsphereFoundationConfig>,
    /// *Vcenter.NamespaceManagement.Networks.Edges.Edge.provider* specifies the vendor providing edge services.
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
    /// For more information see: *Vcenter.NamespaceManagement.Networks.Edges.EdgeProvider*.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, there will be no edge services provider in this Supervisor.
    pub provider: Option<crate::api::vcenter::namespace_management::networks::edges::EdgeProvider>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Edge {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Edge> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    id: ::core::option::Option::None,
                    load_balancer_address_ranges: ::core::option::Option::None,
                    haproxy: ::core::option::Option::None,
                    nsx: ::core::option::Option::None,
                    nsx_advanced: ::core::option::Option::None,
                    foundation: ::core::option::Option::None,
                    provider: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Edge>,
        id: ::core::option::Option<::core::option::Option<String>>,
        load_balancer_address_ranges: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::vcenter::namespace_management::networks::IpRange>,
            >,
        >,
        haproxy: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::namespace_management::networks::edges::HaProxyConfig,
            >,
        >,
        nsx: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::namespace_management::networks::edges::NsxConfig,
            >,
        >,
        nsx_advanced: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::namespace_management::networks::edges::NsxAdvancedLbConfig,
            >,
        >,
        foundation: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::namespace_management::networks::edges::VsphereFoundationConfig,
            >,
        >,
        provider: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::namespace_management::networks::edges::EdgeProvider,
            >,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_slot3(
            midiserde_key: &::core::primitive::str,
        ) -> ::core::option::Option<::core::primitive::usize> {
            const KEYS: &[(&::core::primitive::str, ::core::primitive::usize)] = &[
                ("foundation", 5usize),
                ("haproxy", 2usize),
                ("id", 0usize),
                ("load_balancer_address_ranges", 1usize),
                ("nsx", 3usize),
                ("nsx_advanced", 4usize),
                ("provider", 6usize),
            ];
            match KEYS
                .binary_search_by(|midiserde_probe| ::core::cmp::Ord::cmp(
                    midiserde_probe.0,
                    midiserde_key,
                ))
            {
                ::core::result::Result::Ok(ref midiserde_at) => {
                    ::core::option::Option::Some(KEYS[*midiserde_at].1)
                }
                ::core::result::Result::Err(_) => ::core::option::Option::None,
            }
        }
        fn midiserde_keys1(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "id" if self.id.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.id),
                    )
                }
                "id" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "load_balancer_address_ranges" if self
                    .load_balancer_address_ranges
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.load_balancer_address_ranges,
                        ),
                    )
                }
                "load_balancer_address_ranges" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "haproxy" if self.haproxy.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.haproxy),
                    )
                }
                "haproxy" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "nsx" if self.nsx.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.nsx),
                    )
                }
                "nsx" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "nsx_advanced" if self.nsx_advanced.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.nsx_advanced),
                    )
                }
                "nsx_advanced" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "foundation" if self.foundation.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.foundation),
                    )
                }
                "foundation" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
        fn midiserde_keys2(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "provider" if self.provider.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.provider),
                    )
                }
                "provider" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
        fn midiserde_keys3(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key1: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 6usize {
                self.midiserde_keys1(midiserde_key1)
            } else {
                self.midiserde_keys2(midiserde_key1)
            }
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match Self::midiserde_slot3(midiserde_key) {
                ::core::option::Option::Some(ref midiserde_slot4) => {
                    self.midiserde_keys3(*midiserde_slot4, midiserde_key)
                }
                ::core::option::Option::None => {
                    let (_, midiserde_slot2) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot2),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(Edge {
                id: self.id.take().flatten(),
                load_balancer_address_ranges: self
                    .load_balancer_address_ranges
                    .take()
                    .flatten(),
                haproxy: self.haproxy.take().flatten(),
                nsx: self.nsx.take().flatten(),
                nsx_advanced: self.nsx_advanced.take().flatten(),
                foundation: self.foundation.take().flatten(),
                provider: self.provider.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key2: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "foundation",
            "haproxy",
            "id",
            "load_balancer_address_ranges",
            "nsx",
            "nsx_advanced",
            "provider",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Edge,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready1(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => self.midiserde_data.id.is_some(),
                1usize => self.midiserde_data.load_balancer_address_ranges.is_some(),
                2usize => self.midiserde_data.haproxy.is_some(),
                3usize => self.midiserde_data.nsx.is_some(),
                4usize => self.midiserde_data.nsx_advanced.is_some(),
                5usize => self.midiserde_data.foundation.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps1(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .id
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("id"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .load_balancer_address_ranges
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("load_balancer_address_ranges"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .haproxy
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("haproxy"),
                            midiserde_value9,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value10) = self
                        .midiserde_data
                        .nsx
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("nsx"),
                            midiserde_value10,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value11) = self
                        .midiserde_data
                        .nsx_advanced
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("nsx_advanced"),
                            midiserde_value11,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .foundation
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("foundation"),
                            midiserde_value12,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                6usize => self.midiserde_data.provider.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                6usize => {
                    if let ::core::option::Option::Some(ref midiserde_value13) = self
                        .midiserde_data
                        .provider
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("provider"),
                            midiserde_value13,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 6usize {
                self.midiserde_ready1(midiserde_index)
            } else {
                self.midiserde_ready2(midiserde_index)
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 6usize {
                self.midiserde_steps1(midiserde_index)
            } else {
                self.midiserde_steps2(midiserde_index)
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 7usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for Edge {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

/// This schema is deprecated as of __vSphere API 9.0.0.0__.
///
/// Vcenter.NamespaceManagement.Networks.Edges.HAProxyConfig schema describes configuration for the HAProxy Load Balancer.
///
/// This schema was added in __vSphere API 8.0.0.1__.
pub struct HaProxyConfig {
    /// This property is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// *Vcenter.NamespaceManagement.Networks.Edges.HAProxyConfig.servers* is a list of the addresses for the data plane API servers used to configure Virtual Servers.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub servers: Vec<crate::api::vcenter::namespace_management::networks::edges::Server>,
    /// This property is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// *Vcenter.NamespaceManagement.Networks.Edges.HAProxyConfig.username* is used by the HAProxy Kubernetes Operator to program the HAProxy Controller.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub username: String,
    /// This property is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// *Vcenter.NamespaceManagement.Networks.Edges.HAProxyConfig.password* secures the *Vcenter.NamespaceManagement.Networks.Edges.HAProxyConfig.username*.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub password: String,
    /// This property is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// *Vcenter.NamespaceManagement.Networks.Edges.HAProxyConfig.certificate_authority_chain* contains PEM-encoded CA chain which is used to verify x509 certificates received from the server.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub certificate_authority_chain: String,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

impl std::fmt::Debug for HaProxyConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HaProxyConfig")
            .field("servers", &self.servers)
            .field("username", &self.username)
            .field("password", &"<redacted>")
            .field("certificate_authority_chain", &self.certificate_authority_chain)
            .finish_non_exhaustive()
    }
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for HaProxyConfig {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<HaProxyConfig> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    servers: ::core::option::Option::None,
                    username: ::core::option::Option::None,
                    password: ::core::option::Option::None,
                    certificate_authority_chain: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<HaProxyConfig>,
        servers: ::core::option::Option<
            Vec<crate::api::vcenter::namespace_management::networks::edges::Server>,
        >,
        username: ::core::option::Option<String>,
        password: ::core::option::Option<String>,
        certificate_authority_chain: ::core::option::Option<String>,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "servers" if self.servers.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.servers),
                    )
                }
                "servers" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "username" if self.username.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.username),
                    )
                }
                "username" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "password" if self.password.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.password),
                    )
                }
                "password" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "certificate_authority_chain" if self
                    .certificate_authority_chain
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.certificate_authority_chain,
                        ),
                    )
                }
                "certificate_authority_chain" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(HaProxyConfig {
                servers: self.servers.take().ok_or(::midiserde::protocol::Error)?,
                username: self.username.take().ok_or(::midiserde::protocol::Error)?,
                password: self.password.take().ok_or(::midiserde::protocol::Error)?,
                certificate_authority_chain: self
                    .certificate_authority_chain
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "certificate_authority_chain",
            "password",
            "servers",
            "username",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b HaProxyConfig,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            ::core::matches!(midiserde_index, 0usize..= 3usize)
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("servers"),
                        &self.midiserde_data.servers,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("username"),
                        &self.midiserde_data.username,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("password"),
                        &self.midiserde_data.password,
                    ))
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("certificate_authority_chain"),
                        &self.midiserde_data.certificate_authority_chain,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 4usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for HaProxyConfig {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl HaProxyConfig {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        servers: Vec<crate::api::vcenter::namespace_management::networks::edges::Server>,
        username: impl Into<String>,
        password: impl Into<String>,
        certificate_authority_chain: impl Into<String>,
    ) -> Self {
        Self {
            servers,
            username: username.into(),
            password: password.into(),
            certificate_authority_chain: certificate_authority_chain.into(),
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// Vcenter.NamespaceManagement.Networks.Edges.NSXAdvancedLBConfig schema is used to describe the NSX Advanced Load Balancer configuration.
///
/// This schema was added in __vSphere API 8.0.0.1__.
pub struct NsxAdvancedLbConfig {
    /// *Vcenter.NamespaceManagement.Networks.Edges.NSXAdvancedLBConfig.server* is the address for the Avi Controller, used to configure Virtual Servers.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub server: crate::api::vcenter::namespace_management::networks::edges::Server,
    /// *Vcenter.NamespaceManagement.Networks.Edges.NSXAdvancedLBConfig.username* is used by the Avi Kubernetes Operator to program the Avi Controller.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub username: String,
    /// *Vcenter.NamespaceManagement.Networks.Edges.NSXAdvancedLBConfig.password* is the password for the username.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub password: String,
    /// *Vcenter.NamespaceManagement.Networks.Edges.NSXAdvancedLBConfig.certificate_authority_chain* contains PEM-encoded CA chain which is used to verify x509 certificates received from the server.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub certificate_authority_chain: String,
    /// The cloud name for the Avi Controller.
    ///
    /// This property was added in __vSphere API 8.0.2.00300__.
    ///
    /// Only set if custom cloud name is configured for this Avi Controller. If missing or `null`, it defaults to "Default-Cloud".
    pub cloud_name: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

impl std::fmt::Debug for NsxAdvancedLbConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NsxAdvancedLbConfig")
            .field("server", &self.server)
            .field("username", &self.username)
            .field("password", &"<redacted>")
            .field("certificate_authority_chain", &self.certificate_authority_chain)
            .field("cloud_name", &self.cloud_name)
            .finish_non_exhaustive()
    }
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for NsxAdvancedLbConfig {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<NsxAdvancedLbConfig> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    server: ::core::option::Option::None,
                    username: ::core::option::Option::None,
                    password: ::core::option::Option::None,
                    certificate_authority_chain: ::core::option::Option::None,
                    cloud_name: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<NsxAdvancedLbConfig>,
        server: ::core::option::Option<
            crate::api::vcenter::namespace_management::networks::edges::Server,
        >,
        username: ::core::option::Option<String>,
        password: ::core::option::Option<String>,
        certificate_authority_chain: ::core::option::Option<String>,
        cloud_name: ::core::option::Option<::core::option::Option<String>>,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "server" if self.server.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.server),
                    )
                }
                "server" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "username" if self.username.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.username),
                    )
                }
                "username" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "password" if self.password.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.password),
                    )
                }
                "password" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "certificate_authority_chain" if self
                    .certificate_authority_chain
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.certificate_authority_chain,
                        ),
                    )
                }
                "certificate_authority_chain" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "cloud_name" if self.cloud_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cloud_name),
                    )
                }
                "cloud_name" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(NsxAdvancedLbConfig {
                server: self.server.take().ok_or(::midiserde::protocol::Error)?,
                username: self.username.take().ok_or(::midiserde::protocol::Error)?,
                password: self.password.take().ok_or(::midiserde::protocol::Error)?,
                certificate_authority_chain: self
                    .certificate_authority_chain
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                cloud_name: self.cloud_name.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "certificate_authority_chain",
            "cloud_name",
            "password",
            "server",
            "username",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b NsxAdvancedLbConfig,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => true,
                1usize => true,
                2usize => true,
                3usize => true,
                4usize => self.midiserde_data.cloud_name.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("server"),
                        &self.midiserde_data.server,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("username"),
                        &self.midiserde_data.username,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("password"),
                        &self.midiserde_data.password,
                    ))
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("certificate_authority_chain"),
                        &self.midiserde_data.certificate_authority_chain,
                    ))
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .cloud_name
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("cloud_name"),
                            midiserde_value5,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 5usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for NsxAdvancedLbConfig {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl NsxAdvancedLbConfig {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        server: crate::api::vcenter::namespace_management::networks::edges::Server,
        username: impl Into<String>,
        password: impl Into<String>,
        certificate_authority_chain: impl Into<String>,
    ) -> Self {
        Self {
            server,
            username: username.into(),
            password: password.into(),
            certificate_authority_chain: certificate_authority_chain.into(),
            cloud_name: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// Vcenter.NamespaceManagement.Networks.Edges.NSXConfig schema describes the configuration for NSX Edge services.
///
/// This schema was added in __vSphere API 8.0.0.1__.
#[derive(Debug, Default)]
pub struct NsxConfig {
    /// *Vcenter.NamespaceManagement.Networks.Edges.NSXConfig.edge_cluster_ID* defines the NSX Edge Cluster to be used for Kubernetes Services of type LoadBalancer, Kubernetes Ingresses, and NSX SNAT.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// Defaults to a the edge cluster created earliest.
    pub edge_cluster_id: Option<String>,
    /// *Vcenter.NamespaceManagement.Networks.Edges.NSXConfig.default_ingress_TLS_certificate* defines a default certificate that is served on Ingress services, when another certificate is not presented. This configuration applies to all namespaces by default.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If unset, there will be no certificate served on Ingress.
    pub default_ingress_tls_certificate: Option<String>,
    /// *Vcenter.NamespaceManagement.Networks.Edges.NSXConfig.routing_mode* enables the network topology in either NAT mode or Routed Mode. Enabling routed mode will result in all the workloads i.e vSphere PODs, VMs and Kubernetes Clusters Node IPs to be directly accessible from networks beyond the Tier-0 router. Once a namespace mode is applied, it cannot be changed.
    ///
    /// Possible values:
    ///   - `ROUTED`: *Vcenter.NamespaceManagement.Networks.Edges.NSXRoutingMode.ROUTED* configures NSX to route directly to Pods cluster IP addresses.
    ///   - `NAT`: *Vcenter.NamespaceManagement.Networks.Edges.NSXRoutingMode.NAT* uses network address translation and the *Vcenter.NamespaceManagement.Networks.Edges.NSXConfig.egress_IP_ranges* to route traffic out of the cluster.
    ///
    ///
    /// For more information see: *Vcenter.NamespaceManagement.Networks.Edges.NSXRoutingMode*.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// The default setting is NAT mode.
    pub routing_mode: Option<crate::api::vcenter::namespace_management::networks::edges::NsxRoutingMode>,
    /// *Vcenter.NamespaceManagement.Networks.Edges.NSXConfig.egress_IP_ranges* lists the IP Ranges from which NSX assigns IP addresses used for performing SNAT from container IPs to external IPs. These ranges must not overlap with other IP ranges on this network.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If this range is empty, network traffic will not be able to exit the cluster.
    pub egress_ip_ranges: Option<Vec<crate::api::vcenter::namespace_management::networks::IpRange>>,
    /// *Vcenter.NamespaceManagement.Networks.Edges.NSXConfig.t0_gateway* specifies the default Tier-0 gateway ID for the namespaces configuration.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If unset, the default Tier-0 gateway from the edge cluster is used.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `NSXTier0Gateway`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `NSXTier0Gateway`.
    pub t0_gateway: Option<String>,
    /// *Vcenter.NamespaceManagement.Networks.Edges.NSXConfig.load_balancer_size* describes the load balancer sizing options available. Larger sizes support more active virtual servers, but consume more resources.
    ///
    /// Possible values:
    ///   - `SMALL`: *Vcenter.NamespaceManagement.Networks.Edges.LoadBalancerSize.SMALL* is a load balancer that hosts up to 20 virtual servers.
    ///   - `MEDIUM`: *Vcenter.NamespaceManagement.Networks.Edges.LoadBalancerSize.MEDIUM* is a load balancer that hosts up to 100 virtual servers.
    ///   - `LARGE`: *Vcenter.NamespaceManagement.Networks.Edges.LoadBalancerSize.LARGE* is a load balancer that hosts up to 1000 virtual servers.
    ///
    ///
    /// For more information see: *Vcenter.NamespaceManagement.Networks.Edges.LoadBalancerSize*.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If unset, the size defaults to small.
    pub load_balancer_size: Option<crate::api::vcenter::namespace_management::networks::edges::LoadBalancerSize>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for NsxConfig {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<NsxConfig> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    edge_cluster_id: ::core::option::Option::None,
                    default_ingress_tls_certificate: ::core::option::Option::None,
                    routing_mode: ::core::option::Option::None,
                    egress_ip_ranges: ::core::option::Option::None,
                    t0_gateway: ::core::option::Option::None,
                    load_balancer_size: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<NsxConfig>,
        edge_cluster_id: ::core::option::Option<::core::option::Option<String>>,
        default_ingress_tls_certificate: ::core::option::Option<
            ::core::option::Option<String>,
        >,
        routing_mode: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::namespace_management::networks::edges::NsxRoutingMode,
            >,
        >,
        egress_ip_ranges: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::vcenter::namespace_management::networks::IpRange>,
            >,
        >,
        t0_gateway: ::core::option::Option<::core::option::Option<String>>,
        load_balancer_size: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::namespace_management::networks::edges::LoadBalancerSize,
            >,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "edge_cluster_ID" if self.edge_cluster_id.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.edge_cluster_id),
                    )
                }
                "edge_cluster_ID" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "default_ingress_TLS_certificate" if self
                    .default_ingress_tls_certificate
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.default_ingress_tls_certificate,
                        ),
                    )
                }
                "default_ingress_TLS_certificate" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "routing_mode" if self.routing_mode.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.routing_mode),
                    )
                }
                "routing_mode" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "egress_IP_ranges" if self.egress_ip_ranges.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.egress_ip_ranges),
                    )
                }
                "egress_IP_ranges" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "t0_gateway" if self.t0_gateway.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.t0_gateway),
                    )
                }
                "t0_gateway" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "load_balancer_size" if self.load_balancer_size.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.load_balancer_size),
                    )
                }
                "load_balancer_size" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(NsxConfig {
                edge_cluster_id: self.edge_cluster_id.take().flatten(),
                default_ingress_tls_certificate: self
                    .default_ingress_tls_certificate
                    .take()
                    .flatten(),
                routing_mode: self.routing_mode.take().flatten(),
                egress_ip_ranges: self.egress_ip_ranges.take().flatten(),
                t0_gateway: self.t0_gateway.take().flatten(),
                load_balancer_size: self.load_balancer_size.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "default_ingress_TLS_certificate",
            "edge_cluster_ID",
            "egress_IP_ranges",
            "load_balancer_size",
            "routing_mode",
            "t0_gateway",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b NsxConfig,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => self.midiserde_data.edge_cluster_id.is_some(),
                1usize => self.midiserde_data.default_ingress_tls_certificate.is_some(),
                2usize => self.midiserde_data.routing_mode.is_some(),
                3usize => self.midiserde_data.egress_ip_ranges.is_some(),
                4usize => self.midiserde_data.t0_gateway.is_some(),
                5usize => self.midiserde_data.load_balancer_size.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .edge_cluster_id
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("edge_cluster_ID"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .default_ingress_tls_certificate
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "default_ingress_TLS_certificate",
                            ),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .routing_mode
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("routing_mode"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .egress_ip_ranges
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("egress_IP_ranges"),
                            midiserde_value9,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value10) = self
                        .midiserde_data
                        .t0_gateway
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("t0_gateway"),
                            midiserde_value10,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value11) = self
                        .midiserde_data
                        .load_balancer_size
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("load_balancer_size"),
                            midiserde_value11,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 6usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for NsxConfig {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

/// A Vcenter.NamespaceManagement.Networks.Edges.Server schema represents an endpoint used to configure load balancers.
///
/// This schema was added in __vSphere API 8.0.0.1__.
#[derive(Debug)]
pub struct Server {
    /// *Vcenter.NamespaceManagement.Networks.Edges.Server.host* specifies a the management hostname or IPv4 address for a load balancer.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub host: String,
    /// *Vcenter.NamespaceManagement.Networks.Edges.Server.port* specifies a management port used to access a load balancer.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub port: i64,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Server {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Server> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    host: ::core::option::Option::None,
                    port: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Server>,
        host: ::core::option::Option<String>,
        port: ::core::option::Option<i64>,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "host" if self.host.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host),
                    )
                }
                "host" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "port" if self.port.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.port),
                    )
                }
                "port" => ::core::result::Result::Err(::midiserde::protocol::Error),
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(Server {
                host: self.host.take().ok_or(::midiserde::protocol::Error)?,
                port: self.port.take().ok_or(::midiserde::protocol::Error)?,
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &["host", "port"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Server,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            ::core::matches!(midiserde_index, 0usize..= 1usize)
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("host"),
                        &self.midiserde_data.host,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("port"),
                        &self.midiserde_data.port,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 2usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for Server {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

impl Server {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(host: impl Into<String>, port: i64) -> Self {
        Self {
            host: host.into(),
            port,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// Vcenter.NamespaceManagement.Networks.Edges.VsphereFoundationConfig schema contains configuration for enabling a vSphere Foundation Load Balancer to load balance Supervisor workload traffic.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug, Default)]
pub struct VsphereFoundationConfig {
    /// Customize the placement of the Load Balancer.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null`, the load balancer will be placed using its default configuration. See fields in *Vcenter.NamespaceManagement.Networks.Edges.Foundation.DeploymentTarget* for a description of each default configuration.
    pub deployment_target: Option<crate::api::vcenter::namespace_management::networks::edges::foundation::DeploymentTarget>,
    /// Customize the network interfaces of the Load Balancer. For details, see *Vcenter.NamespaceManagement.Networks.Edges.Foundation.Persona* 
    ///
    ///  Supported network interface/persona combinations currently include: 
    ///    - One interface with combined Frontend and Management Personas
    ///    - One interface with Management Persona, one interface with Frontend Persona
    ///    - One interface with Management Persona, one interface with Frontend Persona, one interface with Backend Persona
    ///
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If no interfaces are configured, then the load balancer will be attached to the Supervisor's management and workload networks when applicable. 
    ///
    ///  If a Supervisor is provisioned with two networks, the following interface configuration is created: <table> Interface IndexPersona(s)Network 1Management PersonaSupervisor Management Network 2Workload Persona, Frontend PersonaSupervisor Workload Network </table> In this context management traffic is isolated from workload and load balancer traffic. 
    ///
    ///  If a Supervisor is provisioned with one network, the following interface configuration is created. <table> Interface IndexPersona(s)Network 1Management Persona, Workload Persona, Frontend PersonaSupervisor Workload Network </table> In this context a single interface is used for management, workload, and load balancer traffic. 
    ///
    pub interfaces: Option<Vec<crate::api::vcenter::namespace_management::networks::edges::foundation::NetworkInterface>>,
    /// Configure network services for this load balancer. Network services increase the reliability of your load balancer. 
    ///
    ///  Network services must be accessible from a network interface with a Management Persona.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null`, and *Vcenter.NamespaceManagement.Networks.Edges.VsphereFoundationConfig.interfaces* is unset, the load balancer will inherit settings from the Supervisor. If the an interface configured with a Management Persona is connected to a DHCP network, it will attempt to obtain its settings from a DHCP server. Otherwise, no services will be configured. 
    ///
    ///  __Availability of your load balancer may be reduced if network services are not configured. Therefore, it is highly recommended you ensure that network services are configured for your load balancer.__
    pub network_services: Option<crate::api::vcenter::namespace_management::networks::edges::foundation::NetworkServices>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for VsphereFoundationConfig {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<VsphereFoundationConfig> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    deployment_target: ::core::option::Option::None,
                    interfaces: ::core::option::Option::None,
                    network_services: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<VsphereFoundationConfig>,
        deployment_target: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::namespace_management::networks::edges::foundation::DeploymentTarget,
            >,
        >,
        interfaces: ::core::option::Option<
            ::core::option::Option<
                Vec<
                    crate::api::vcenter::namespace_management::networks::edges::foundation::NetworkInterface,
                >,
            >,
        >,
        network_services: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::namespace_management::networks::edges::foundation::NetworkServices,
            >,
        >,
        additional_properties_: ::std::collections::BTreeMap<
            ::std::string::String,
            ::midiserde::json::Value,
        >,
        midiserde_pending: ::core::option::Option<
            (::std::string::String, ::core::option::Option<::midiserde::json::Value>),
        >,
    }
    impl<'midiserde_a> MidiserdeRead<'midiserde_a> {
        fn midiserde_flush(&mut self) -> ::midiserde::protocol::Result<()> {
            if let ::core::option::Option::Some((midiserde_k, midiserde_slot)) = self
                .midiserde_pending
                .take()
            {
                self.additional_properties_
                    .insert(
                        midiserde_k,
                        midiserde_slot.ok_or(::midiserde::protocol::Error)?,
                    );
            }
            ::core::result::Result::Ok(())
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "deployment_target" if self.deployment_target.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.deployment_target),
                    )
                }
                "deployment_target" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "interfaces" if self.interfaces.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.interfaces),
                    )
                }
                "interfaces" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "network_services" if self.network_services.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.network_services),
                    )
                }
                "network_services" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                _ => {
                    let (_, midiserde_slot1) = self
                        .midiserde_pending
                        .insert((
                            ::std::borrow::ToOwned::to_owned(midiserde_key),
                            ::core::option::Option::None,
                        ));
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(midiserde_slot1),
                    )
                }
            }
        }
    }
    impl<'midiserde_a> ::midiserde::protocol::de::Map for MidiserdeRead<'midiserde_a> {
        fn key(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            self.midiserde_flush()?;
            self.midiserde_keys(midiserde_key)
        }
        fn finish(&mut self) -> ::midiserde::protocol::Result<()> {
            self.midiserde_flush()?;
            *self.midiserde_out = ::core::option::Option::Some(VsphereFoundationConfig {
                deployment_target: self.deployment_target.take().flatten(),
                interfaces: self.interfaces.take().flatten(),
                network_services: self.network_services.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "deployment_target",
            "interfaces",
            "network_services",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b VsphereFoundationConfig,
        midiserde_step: ::core::primitive::usize,
        midiserde_extra: ::std::collections::btree_map::Iter<
            'midiserde_b,
            ::std::string::String,
            ::midiserde::json::Value,
        >,
    }
    impl<'midiserde_b> MidiserdeMap<'midiserde_b> {
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => self.midiserde_data.deployment_target.is_some(),
                1usize => self.midiserde_data.interfaces.is_some(),
                2usize => self.midiserde_data.network_services.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                0usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .deployment_target
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("deployment_target"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .interfaces
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("interfaces"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .network_services
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("network_services"),
                            midiserde_value5,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
    }
    impl<'midiserde_b> ::midiserde::protocol::ser::Map for MidiserdeMap<'midiserde_b> {
        fn next(
            &mut self,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            loop {
                let midiserde_index = self.midiserde_step;
                if midiserde_index >= 3usize {
                    break;
                }
                self.midiserde_step = midiserde_index + 1;
                if self.midiserde_ready(midiserde_index) {
                    return self.midiserde_steps(midiserde_index);
                }
            }
            for (midiserde_k1, midiserde_v) in ::core::iter::Iterator::by_ref(
                &mut self.midiserde_extra,
            ) {
                if !midiserde_reserved(midiserde_k1) {
                    return ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed(midiserde_k1),
                        midiserde_v,
                    ));
                }
            }
            ::core::option::Option::None
        }
    }
    impl ::midiserde::Serialize for VsphereFoundationConfig {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Map(
                ::std::boxed::Box::new(MidiserdeMap {
                    midiserde_data: self,
                    midiserde_step: 0,
                    midiserde_extra: self.additional_properties_.iter(),
                }),
            )
        }
    }
};

