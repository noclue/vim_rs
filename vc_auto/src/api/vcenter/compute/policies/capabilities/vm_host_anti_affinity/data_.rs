// Auto-generated data structures

/// The Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.CreateSpec schema contains information used to create a new virtual machine to host anti-affinity policy, see *POST /vcenter/compute/policies*. Virtual machines that have the tag indicated by *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.CreateSpec.vm_tag* will be anti-affined to hosts that have the tag indicated by *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.CreateSpec.host_tag*.
///
/// This schema was added in __vSphere API 9.1.0.0__.
#[derive(Debug)]
pub struct CreateSpec {
    /// Identifier of the capability this policy is based on.
    ///
    /// This property was added in __vSphere API 7.0.3.0__.
    ///
    /// if missing or `null`, then the name of capability schema will be used to distinguish the policy type.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.compute.policies.Capability`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.compute.policies.Capability`.
    pub capability: String,
    /// Name of the policy. The name needs to be unique within this vCenter server.
    ///
    /// This property was added in __vSphere API 7.0.3.0__.
    pub name: String,
    /// Description of the policy.
    ///
    /// This property was added in __vSphere API 7.0.3.0__.
    pub description: String,
    /// Information about the entity that manages this policy. 
    ///
    ///  This property identifies which entity is responsible for managing the policy and can influence operations such as delete. If missing or `null`, the policy is not managed by any specific entity. Any user with ComputePolicy.Manage privilege can manage the policy.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    pub managed_by: Option<crate::api::vcenter::compute::policies::ManagedBy>,
    /// Identifier of a tag that can be associated with a virtual machine. Virtual machines with this tag will be anti-affined to the hosts indicated by *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.CreateSpec.host_tag*.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.cis.tagging.Tag:VirtualMachine`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.cis.tagging.Tag:VirtualMachine`.
    pub vm_tag: String,
    /// Identifier of a tag that can be associated with a host. Virtual machines indicated by *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.CreateSpec.vm_tag* will be anti-affined to hosts with this tag.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.cis.tagging.Tag:HostSystem`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.cis.tagging.Tag:HostSystem`.
    pub host_tag: String,
    /// Strictness of enforcement for the placement of virtual machines indicated by *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.CreateSpec.vm_tag*. The strictness behavior is described by *Vcenter.Compute.Policies.PolicyStrictness*. 
    ///
    ///  If the strictness specified is PREFERRED_DURING_PLACEMENT_PREFERRED_DURING_EXECUTION, and if the virtual machine associated with the policy is being powered-on or is being requested for placement, the policy will be enforced on a best-effort basis. The policy can be violated to generate a successful placement or power-on recommendation by placing the virtual machine on hosts tagged with *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.CreateSpec.host_tag*. If the virtual machine is being evacuated or failed over, the policy will be enforced on a best-effort basis. The policy can be violated to have a successful evacuation or failover by placing the virtual machine on hosts tagged with *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.CreateSpec.host_tag*. 
    ///
    ///  If the strictness specified is REQUIRED_DURING_PLACEMENT_PREFERRED_DURING_EXECUTION, and if the virtual machine associated with the policy is being powered-on or is being requested for placement, the policy will not be violated. If it cannot be placed on hosts not tagged with *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.CreateSpec.host_tag*, the placement will fail. If the virtual machine is being evacuated or failed over, the policy will be enforced on a best-effort basis. The policy can be violated to have a successful evacuation or failover by placing the virtual machine on hosts tagged with *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.CreateSpec.host_tag*. 
    ///
    ///
    ///
    /// Possible values:
    ///   - `PREFERRED_DURING_PLACEMENT_PREFERRED_DURING_EXECUTION`: If a virtual machine is associated with a compute policy configured with this strictness and a client is either powering on this VM or explicitly requesting placement for this VM, the policy will be enforced on a best-effort basis. The policy can be violated to generate a successful placement or power-on recommendation. If a virtual machine associated with a compute policy configured with this strictness is being evacuated or failed over, the policy will be enforced on a best-effort basis. The policy can be violated to enable successful evacuation or failover.
    ///   - `REQUIRED_DURING_PLACEMENT_PREFERRED_DURING_EXECUTION`: If a virtual machine is associated with a compute policy configured with this strictness and a client is either powering on this VM or explicitly requesting placement for this VM, the policy will be enforced and will not be violated to generate a successful placement or power-on recommendation. If a virtual machine associated with a compute policy configured with this strictness is being evacuated or failed over, the policy will be enforced on a best-effort basis. The policy can be violated to enable successful evacuation or failover.
    ///
    ///
    /// For more information see: *Vcenter.Compute.Policies.PolicyStrictness*.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, the strictness defaults to PREFERRED_DURING_PLACEMENT_PREFERRED_DURING_EXECUTION.
    pub strictness: Option<crate::api::vcenter::compute::policies::PolicyStrictness>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for CreateSpec {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<CreateSpec> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    capability: ::core::option::Option::None,
                    name: ::core::option::Option::None,
                    description: ::core::option::Option::None,
                    managed_by: ::core::option::Option::None,
                    vm_tag: ::core::option::Option::None,
                    host_tag: ::core::option::Option::None,
                    strictness: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<CreateSpec>,
        capability: ::core::option::Option<String>,
        name: ::core::option::Option<String>,
        description: ::core::option::Option<String>,
        managed_by: ::core::option::Option<
            ::core::option::Option<crate::api::vcenter::compute::policies::ManagedBy>,
        >,
        vm_tag: ::core::option::Option<String>,
        host_tag: ::core::option::Option<String>,
        strictness: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::compute::policies::PolicyStrictness,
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
                ("capability", 0usize),
                ("description", 2usize),
                ("host_tag", 5usize),
                ("managed_by", 3usize),
                ("name", 1usize),
                ("strictness", 6usize),
                ("vm_tag", 4usize),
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
                "capability" if self.capability.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.capability),
                    )
                }
                "capability" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "name" if self.name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.name),
                    )
                }
                "name" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "description" if self.description.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.description),
                    )
                }
                "description" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "managed_by" if self.managed_by.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.managed_by),
                    )
                }
                "managed_by" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "vm_tag" if self.vm_tag.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.vm_tag),
                    )
                }
                "vm_tag" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "host_tag" if self.host_tag.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host_tag),
                    )
                }
                "host_tag" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "strictness" if self.strictness.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.strictness),
                    )
                }
                "strictness" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(CreateSpec {
                capability: self.capability.take().ok_or(::midiserde::protocol::Error)?,
                name: self.name.take().ok_or(::midiserde::protocol::Error)?,
                description: self
                    .description
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                managed_by: self.managed_by.take().flatten(),
                vm_tag: self.vm_tag.take().ok_or(::midiserde::protocol::Error)?,
                host_tag: self.host_tag.take().ok_or(::midiserde::protocol::Error)?,
                strictness: self.strictness.take().flatten(),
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
            "capability",
            "description",
            "host_tag",
            "managed_by",
            "name",
            "strictness",
            "vm_tag",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b CreateSpec,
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
                0usize => true,
                1usize => true,
                2usize => true,
                3usize => self.midiserde_data.managed_by.is_some(),
                4usize => true,
                5usize => true,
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
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("capability"),
                        &self.midiserde_data.capability,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("name"),
                        &self.midiserde_data.name,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("description"),
                        &self.midiserde_data.description,
                    ))
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .managed_by
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("managed_by"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("vm_tag"),
                        &self.midiserde_data.vm_tag,
                    ))
                }
                5usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("host_tag"),
                        &self.midiserde_data.host_tag,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                6usize => self.midiserde_data.strictness.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .strictness
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("strictness"),
                            midiserde_value8,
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
    impl ::midiserde::Serialize for CreateSpec {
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

impl CreateSpec {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `capability` is `com.vmware.vcenter.compute.policies.capabilities.vm_host_anti_affinity`.
    pub fn new(
        capability: impl Into<String>,
        name: impl Into<String>,
        description: impl Into<String>,
        vm_tag: impl Into<String>,
        host_tag: impl Into<String>,
    ) -> Self {
        Self {
            capability: capability.into(),
            name: name.into(),
            description: description.into(),
            managed_by: None,
            vm_tag: vm_tag.into(),
            host_tag: host_tag.into(),
            strictness: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.Info schema contains information about a virtual machine to host anti-affinity policy, see *GET /vcenter/compute/policies/{policy}*. Virtual machines that have the tag indicated by *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.Info.vm_tag* will be anti-affined to hosts that have the tag indicated by *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.Info.host_tag*.
///
/// This schema was added in __vSphere API 9.1.0.0__.
#[derive(Debug)]
pub struct Info {
    /// Name of the policy.
    ///
    /// This property was added in __vSphere API 7.0.3.0__.
    pub name: String,
    /// Description of the policy.
    ///
    /// This property was added in __vSphere API 7.0.3.0__.
    pub description: String,
    /// Identifier of the capability this policy is based on.
    ///
    /// This property was added in __vSphere API 7.0.3.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.compute.policies.Capability`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.compute.policies.Capability`.
    pub capability: String,
    /// Information about the entity that manages this policy. 
    ///
    ///  This property identifies which entity is responsible for managing the policy and can influence operations such as delete. If missing or `null`, the policy is not managed by any specific entity. Any user with ComputePolicy.Manage privilege can manage the policy.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    pub managed_by: Option<crate::api::vcenter::compute::policies::ManagedBy>,
    /// Identifier of a tag that can be associated with a virtual machine. Virtual machines with this tag will be anti-affined to the hosts indicated by *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.Info.host_tag*.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.cis.tagging.Tag:VirtualMachine`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.cis.tagging.Tag:VirtualMachine`.
    pub vm_tag: String,
    /// Identifier of a tag that can be associated with a host. Virtual machines indicated by *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.Info.vm_tag* will be anti-affined to hosts with this tag.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.cis.tagging.Tag:HostSystem`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.cis.tagging.Tag:HostSystem`.
    pub host_tag: String,
    /// Strictness of enforcement for the placement of virtual machines indicated by *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.Info.vm_tag*. The strictness behavior is described by *Vcenter.Compute.Policies.PolicyStrictness*. 
    ///
    ///  If the strictness specified is PREFERRED_DURING_PLACEMENT_PREFERRED_DURING_EXECUTION, and if the virtual machine associated with the policy is being powered-on or is being requested for placement, the policy will be enforced on a best-effort basis. The policy can be violated to generate a successful placement or power-on recommendation by placing the virtual machine on hosts tagged with *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.Info.host_tag*. If the virtual machine is being evacuated or failed over, the policy will be enforced on a best-effort basis. The policy can be violated to have a successful evacuation or failover by placing the virtual machine on hosts tagged with *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.Info.host_tag*. 
    ///
    ///  If the strictness specified is REQUIRED_DURING_PLACEMENT_PREFERRED_DURING_EXECUTION, and if the virtual machine associated with the policy is being powered-on or is being requested for placement, the policy will not be violated. If it cannot be placed on hosts not tagged with *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.Info.host_tag*, the placement will fail. If the virtual machine is being evacuated or failed over, the policy will be enforced on a best-effort basis. The policy can be violated to have a successful evacuation or failover by placing the virtual machine on hosts tagged with *Vcenter.Compute.Policies.Capabilities.VmHostAntiAffinity.Info.host_tag*. 
    ///
    ///
    ///
    /// Possible values:
    ///   - `PREFERRED_DURING_PLACEMENT_PREFERRED_DURING_EXECUTION`: If a virtual machine is associated with a compute policy configured with this strictness and a client is either powering on this VM or explicitly requesting placement for this VM, the policy will be enforced on a best-effort basis. The policy can be violated to generate a successful placement or power-on recommendation. If a virtual machine associated with a compute policy configured with this strictness is being evacuated or failed over, the policy will be enforced on a best-effort basis. The policy can be violated to enable successful evacuation or failover.
    ///   - `REQUIRED_DURING_PLACEMENT_PREFERRED_DURING_EXECUTION`: If a virtual machine is associated with a compute policy configured with this strictness and a client is either powering on this VM or explicitly requesting placement for this VM, the policy will be enforced and will not be violated to generate a successful placement or power-on recommendation. If a virtual machine associated with a compute policy configured with this strictness is being evacuated or failed over, the policy will be enforced on a best-effort basis. The policy can be violated to enable successful evacuation or failover.
    ///
    ///
    /// For more information see: *Vcenter.Compute.Policies.PolicyStrictness*.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, the strictness defaults to PREFERRED_DURING_PLACEMENT_PREFERRED_DURING_EXECUTION.
    pub strictness: Option<crate::api::vcenter::compute::policies::PolicyStrictness>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Info {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Info> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    name: ::core::option::Option::None,
                    description: ::core::option::Option::None,
                    capability: ::core::option::Option::None,
                    managed_by: ::core::option::Option::None,
                    vm_tag: ::core::option::Option::None,
                    host_tag: ::core::option::Option::None,
                    strictness: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Info>,
        name: ::core::option::Option<String>,
        description: ::core::option::Option<String>,
        capability: ::core::option::Option<String>,
        managed_by: ::core::option::Option<
            ::core::option::Option<crate::api::vcenter::compute::policies::ManagedBy>,
        >,
        vm_tag: ::core::option::Option<String>,
        host_tag: ::core::option::Option<String>,
        strictness: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::compute::policies::PolicyStrictness,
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
                ("capability", 2usize),
                ("description", 1usize),
                ("host_tag", 5usize),
                ("managed_by", 3usize),
                ("name", 0usize),
                ("strictness", 6usize),
                ("vm_tag", 4usize),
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
                "name" if self.name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.name),
                    )
                }
                "name" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "description" if self.description.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.description),
                    )
                }
                "description" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "capability" if self.capability.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.capability),
                    )
                }
                "capability" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "managed_by" if self.managed_by.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.managed_by),
                    )
                }
                "managed_by" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "vm_tag" if self.vm_tag.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.vm_tag),
                    )
                }
                "vm_tag" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "host_tag" if self.host_tag.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host_tag),
                    )
                }
                "host_tag" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "strictness" if self.strictness.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.strictness),
                    )
                }
                "strictness" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(Info {
                name: self.name.take().ok_or(::midiserde::protocol::Error)?,
                description: self
                    .description
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                capability: self.capability.take().ok_or(::midiserde::protocol::Error)?,
                managed_by: self.managed_by.take().flatten(),
                vm_tag: self.vm_tag.take().ok_or(::midiserde::protocol::Error)?,
                host_tag: self.host_tag.take().ok_or(::midiserde::protocol::Error)?,
                strictness: self.strictness.take().flatten(),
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
            "capability",
            "description",
            "host_tag",
            "managed_by",
            "name",
            "strictness",
            "vm_tag",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Info,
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
                0usize => true,
                1usize => true,
                2usize => true,
                3usize => self.midiserde_data.managed_by.is_some(),
                4usize => true,
                5usize => true,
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
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("name"),
                        &self.midiserde_data.name,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("description"),
                        &self.midiserde_data.description,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("capability"),
                        &self.midiserde_data.capability,
                    ))
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .managed_by
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("managed_by"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("vm_tag"),
                        &self.midiserde_data.vm_tag,
                    ))
                }
                5usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("host_tag"),
                        &self.midiserde_data.host_tag,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                6usize => self.midiserde_data.strictness.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .strictness
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("strictness"),
                            midiserde_value8,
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
    impl ::midiserde::Serialize for Info {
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

impl Info {
    /// Sets the required fields. Optional fields are unset.
    ///
    /// `capability` is `com.vmware.vcenter.compute.policies.capabilities.vm_host_anti_affinity`.
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        capability: impl Into<String>,
        vm_tag: impl Into<String>,
        host_tag: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            capability: capability.into(),
            managed_by: None,
            vm_tag: vm_tag.into(),
            host_tag: host_tag.into(),
            strictness: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

