// Auto-generated data structures

/// The Vcenter.Compute.Policies.Capabilities.ClusterScaleInIgnoreVmCapabilities.CreateSpec schema contains information used to create a new policy to ignore virtual machine capabilities when scaling-in a cluster, see *POST /vcenter/compute/policies*. When considering scaling-in a cluster, policies that have been created with one of the listed *Vcenter.Compute.Policies.Capabilities.ClusterScaleInIgnoreVmCapabilities.CreateSpec.vm_capabilities* are ignored for virtual machines that have the tag indicated by *Vcenter.Compute.Policies.Capabilities.ClusterScaleInIgnoreVmCapabilities.CreateSpec.vm_tag* in VMware Cloud on AWS. Usage beyond VMware Cloud on AWS is not supported.
///
/// __Warning:__ this schema is available as Technology Preview. These are early access APIs provided to test, automate and provide feedback on the feature. Since this can change based on feedback, VMware does not guarantee backwards compatibility and recommends against using them in production environments. Some Technology Preview APIs might only be applicable to specific environments.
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
    /// When considering scaling-in a cluster, policies that have been created with one of the listed *Vcenter.Compute.Policies.Capabilities.ClusterScaleInIgnoreVmCapabilities.CreateSpec.vm_capabilities* are ignored for virtual machines that have this tag.
    ///
    /// __Warning:__ this property is available as Technology Preview. These are early access APIs provided to test, automate and provide feedback on the feature. Since this can change based on feedback, VMware does not guarantee backwards compatibility and recommends against using them in production environments. Some Technology Preview APIs might only be applicable to specific environments.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.cis.tagging.Tag:VirtualMachine`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.cis.tagging.Tag:VirtualMachine`.
    pub vm_tag: String,
    /// When considering scaling-in a cluster, policies that have been created with one of these capabilities are ignored for virtual machines that have the tag indicated by *Vcenter.Compute.Policies.Capabilities.ClusterScaleInIgnoreVmCapabilities.CreateSpec.vm_tag*. This set must contain at least one item. Currently, the only allowed capability identifier is com.vmware.vcenter.compute.policies.capabilities.disable_drs_vmotion. In the future, other capabilities may be specified.
    ///
    /// __Warning:__ this property is available as Technology Preview. These are early access APIs provided to test, automate and provide feedback on the feature. Since this can change based on feedback, VMware does not guarantee backwards compatibility and recommends against using them in production environments. Some Technology Preview APIs might only be applicable to specific environments.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.compute.policies.Capability:VirtualMachine`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.compute.policies.Capability:VirtualMachine`.
    pub vm_capabilities: Vec<String>,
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
                    vm_capabilities: ::core::option::Option::None,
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
        vm_capabilities: ::core::option::Option<Vec<String>>,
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
                "vm_capabilities" if self.vm_capabilities.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.vm_capabilities),
                    )
                }
                "vm_capabilities" => {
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
            *self.midiserde_out = ::core::option::Option::Some(CreateSpec {
                capability: self.capability.take().ok_or(::midiserde::protocol::Error)?,
                name: self.name.take().ok_or(::midiserde::protocol::Error)?,
                description: self
                    .description
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                managed_by: self.managed_by.take().flatten(),
                vm_tag: self.vm_tag.take().ok_or(::midiserde::protocol::Error)?,
                vm_capabilities: self
                    .vm_capabilities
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
            "capability",
            "description",
            "managed_by",
            "name",
            "vm_capabilities",
            "vm_tag",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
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
        fn midiserde_ready(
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
        fn midiserde_steps(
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
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .managed_by
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("managed_by"),
                            midiserde_value6,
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
                        ::std::borrow::Cow::Borrowed("vm_capabilities"),
                        &self.midiserde_data.vm_capabilities,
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
    /// `capability` is `com.vmware.vcenter.compute.policies.capabilities.cluster_scale_in_ignore_vm_capabilities`.
    pub fn new(
        capability: impl Into<String>,
        name: impl Into<String>,
        description: impl Into<String>,
        vm_tag: impl Into<String>,
        vm_capabilities: Vec<String>,
    ) -> Self {
        Self {
            capability: capability.into(),
            name: name.into(),
            description: description.into(),
            managed_by: None,
            vm_tag: vm_tag.into(),
            vm_capabilities,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.Compute.Policies.Capabilities.ClusterScaleInIgnoreVmCapabilities.Info schema contains information about a policy to ignore virtual machine capabilities when scaling-in a cluster, see *GET /vcenter/compute/policies/{policy}*. When considering scaling-in a cluster, policies that have been created with one of the listed *Vcenter.Compute.Policies.Capabilities.ClusterScaleInIgnoreVmCapabilities.Info.vm_capabilities* are ignored for virtual machines that have the tag indicated by *Vcenter.Compute.Policies.Capabilities.ClusterScaleInIgnoreVmCapabilities.Info.vm_tag* in VMware Cloud on AWS. Usage beyond VMware Cloud on AWS is not supported.
///
/// __Warning:__ this schema is available as Technology Preview. These are early access APIs provided to test, automate and provide feedback on the feature. Since this can change based on feedback, VMware does not guarantee backwards compatibility and recommends against using them in production environments. Some Technology Preview APIs might only be applicable to specific environments.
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
    /// When considering scaling-in a cluster, policies that have been created with one of the listed *Vcenter.Compute.Policies.Capabilities.ClusterScaleInIgnoreVmCapabilities.Info.vm_capabilities* are ignored for virtual machines that have this tag.
    ///
    /// __Warning:__ this property is available as Technology Preview. These are early access APIs provided to test, automate and provide feedback on the feature. Since this can change based on feedback, VMware does not guarantee backwards compatibility and recommends against using them in production environments. Some Technology Preview APIs might only be applicable to specific environments.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.cis.tagging.Tag:VirtualMachine`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.cis.tagging.Tag:VirtualMachine`.
    pub vm_tag: String,
    /// When considering scaling-in a cluster, policies that have been created with one of these capabilities are ignored for virtual machines that have the tag indicated by *Vcenter.Compute.Policies.Capabilities.ClusterScaleInIgnoreVmCapabilities.Info.vm_tag*.
    ///
    /// __Warning:__ this property is available as Technology Preview. These are early access APIs provided to test, automate and provide feedback on the feature. Since this can change based on feedback, VMware does not guarantee backwards compatibility and recommends against using them in production environments. Some Technology Preview APIs might only be applicable to specific environments.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.compute.policies.Capability:VirtualMachine`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.compute.policies.Capability:VirtualMachine`.
    pub vm_capabilities: Vec<String>,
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
                    vm_capabilities: ::core::option::Option::None,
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
        vm_capabilities: ::core::option::Option<Vec<String>>,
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
                "vm_capabilities" if self.vm_capabilities.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.vm_capabilities),
                    )
                }
                "vm_capabilities" => {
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
            *self.midiserde_out = ::core::option::Option::Some(Info {
                name: self.name.take().ok_or(::midiserde::protocol::Error)?,
                description: self
                    .description
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                capability: self.capability.take().ok_or(::midiserde::protocol::Error)?,
                managed_by: self.managed_by.take().flatten(),
                vm_tag: self.vm_tag.take().ok_or(::midiserde::protocol::Error)?,
                vm_capabilities: self
                    .vm_capabilities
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
            "capability",
            "description",
            "managed_by",
            "name",
            "vm_capabilities",
            "vm_tag",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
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
        fn midiserde_ready(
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
        fn midiserde_steps(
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
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .managed_by
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("managed_by"),
                            midiserde_value6,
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
                        ::std::borrow::Cow::Borrowed("vm_capabilities"),
                        &self.midiserde_data.vm_capabilities,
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
    /// `capability` is `com.vmware.vcenter.compute.policies.capabilities.cluster_scale_in_ignore_vm_capabilities`.
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        capability: impl Into<String>,
        vm_tag: impl Into<String>,
        vm_capabilities: Vec<String>,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            capability: capability.into(),
            managed_by: None,
            vm_tag: vm_tag.into(),
            vm_capabilities,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

