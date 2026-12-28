// Auto-generated data structures

/// This schema is deprecated as of __vSphere API 9.1.0.0__.
///
/// The Vcenter.Namespaces.NamespaceSelfService.ActivateTemplateSpec schema contains the specification required to create or update namespace template. The create or update template operations are combined with service activation in a single operation.
///
/// This schema was added in __vSphere API 7.0.2.00100__.
#[derive(Debug)]
pub struct ActivateTemplateSpec {
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Identifier of the namespace template that is being activated.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.namespaces.NamespaceTemplate`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.namespaces.NamespaceTemplate`.
    pub template: String,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Namespace Self Service permission to subjects.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub permissions: Vec<crate::api::vcenter::namespaces::namespace_templates::Subject>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Resource quotas that the template defines. Resource quota on the namespace. Refer to *Vcenter.NamespaceManagement.NamespaceResourceOptions.Info.create_resource_quota_type* and use *GET /vcenter/namespace-management/clusters/{cluster}/workload-resource-options* for retrieving the type for the value for this field. For an example of this, see *Vcenter.Namespaces.ResourceQuotaOptionsV1*.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub resource_spec: ::std::collections::BTreeMap<String, midiserde::json::Value>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Storage associated with the self service namespace.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub storage_specs: Vec<crate::api::vcenter::namespaces::instances::StorageSpec>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// vSphere Namespaces network objects to be associated with the namespace. The values of this list need to reference names of pre-existing Vcenter.NamespaceManagement.Networks.Info schemas.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// The field must be left missing or `null` if the cluster hosting the namespace uses NSXT_CONTAINER_PLUGIN as the network provider, since the network(s) for this namespace will be managed by NSX Container Plugin. If field is missing or `null` when the cluster hosting the namespace uses VSPHERE_NETWORK as its network provider, the namespace will automatically be associated with the cluster's Supervisor Primary Workload Network. The field currently accepts at most only 1 vSphere Namespaces network object reference.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `ClusterComputeResource`.
    pub networks: Option<Vec<String>>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// VM Service specification to be associated with the namespace template. Namespaces created using this template will have access to the virtual machine classes and Content Libraries specified in this {ActivateTemplateSpec#vmServiceSpec} by default.
    ///
    /// This property was added in __vSphere API 7.0.3.2__.
    ///
    /// If missing or `null`, the namespaces created using this template will not have access to any virtual machine classes, and to any Content Libraries by default unless Content Libraries are specified in the {ActivateTemplateSpec#contentLibraries}.
    pub vm_service_spec: Option<crate::api::vcenter::namespaces::instances::VmServiceSpec>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Content Library specifications to be associated with the namespace template. Namespaces created using this template will have access to the Content Libraries specified in this {ActivateTemplateSpec#contentLibraries} by default.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// If missing or `null`, the namespaces created using this template will not have access to any Content Libraries by default unless Content Libraries are specified in the {ActivateTemplateSpec#vmServiceSpec}.
    pub content_libraries: Option<Vec<crate::api::vcenter::namespaces::instances::ContentLibrarySpec>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ActivateTemplateSpec {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ActivateTemplateSpec> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    template: ::core::option::Option::None,
                    permissions: ::core::option::Option::None,
                    resource_spec: ::core::option::Option::None,
                    storage_specs: ::core::option::Option::None,
                    networks: ::core::option::Option::None,
                    vm_service_spec: ::core::option::Option::None,
                    content_libraries: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ActivateTemplateSpec>,
        template: ::core::option::Option<String>,
        permissions: ::core::option::Option<
            Vec<crate::api::vcenter::namespaces::namespace_templates::Subject>,
        >,
        resource_spec: ::core::option::Option<
            ::std::collections::BTreeMap<String, midiserde::json::Value>,
        >,
        storage_specs: ::core::option::Option<
            Vec<crate::api::vcenter::namespaces::instances::StorageSpec>,
        >,
        networks: ::core::option::Option<::core::option::Option<Vec<String>>>,
        vm_service_spec: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::namespaces::instances::VmServiceSpec,
            >,
        >,
        content_libraries: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::vcenter::namespaces::instances::ContentLibrarySpec>,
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
                ("content_libraries", 6usize),
                ("networks", 4usize),
                ("permissions", 1usize),
                ("resource_spec", 2usize),
                ("storage_specs", 3usize),
                ("template", 0usize),
                ("vm_service_spec", 5usize),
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
                "template" if self.template.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.template),
                    )
                }
                "template" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "permissions" if self.permissions.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.permissions),
                    )
                }
                "permissions" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "resource_spec" if self.resource_spec.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.resource_spec),
                    )
                }
                "resource_spec" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "storage_specs" if self.storage_specs.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.storage_specs),
                    )
                }
                "storage_specs" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "networks" if self.networks.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.networks),
                    )
                }
                "networks" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "vm_service_spec" if self.vm_service_spec.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.vm_service_spec),
                    )
                }
                "vm_service_spec" => {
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
        fn midiserde_keys2(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "content_libraries" if self.content_libraries.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.content_libraries),
                    )
                }
                "content_libraries" => {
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
            *self.midiserde_out = ::core::option::Option::Some(ActivateTemplateSpec {
                template: self.template.take().ok_or(::midiserde::protocol::Error)?,
                permissions: self
                    .permissions
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                resource_spec: self
                    .resource_spec
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                storage_specs: self
                    .storage_specs
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                networks: self.networks.take().flatten(),
                vm_service_spec: self.vm_service_spec.take().flatten(),
                content_libraries: self.content_libraries.take().flatten(),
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
            "content_libraries",
            "networks",
            "permissions",
            "resource_spec",
            "storage_specs",
            "template",
            "vm_service_spec",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ActivateTemplateSpec,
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
                3usize => true,
                4usize => self.midiserde_data.networks.is_some(),
                5usize => self.midiserde_data.vm_service_spec.is_some(),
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
                        ::std::borrow::Cow::Borrowed("template"),
                        &self.midiserde_data.template,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("permissions"),
                        &self.midiserde_data.permissions,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("resource_spec"),
                        &self.midiserde_data.resource_spec,
                    ))
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("storage_specs"),
                        &self.midiserde_data.storage_specs,
                    ))
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .networks
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("networks"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .vm_service_spec
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("vm_service_spec"),
                            midiserde_value8,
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
                6usize => self.midiserde_data.content_libraries.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .content_libraries
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("content_libraries"),
                            midiserde_value9,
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
    impl ::midiserde::Serialize for ActivateTemplateSpec {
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

impl ActivateTemplateSpec {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        template: impl Into<String>,
        permissions: Vec<crate::api::vcenter::namespaces::namespace_templates::Subject>,
        resource_spec: ::std::collections::BTreeMap<String, midiserde::json::Value>,
        storage_specs: Vec<crate::api::vcenter::namespaces::instances::StorageSpec>,
    ) -> Self {
        Self {
            template: template.into(),
            permissions,
            resource_spec,
            storage_specs,
            networks: None,
            vm_service_spec: None,
            content_libraries: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This schema is deprecated as of __vSphere API 9.1.0.0__.
///
/// The Vcenter.Namespaces.NamespaceSelfService.Info schema contains detailed information about the namespace self service.
///
/// This schema was added in __vSphere API 7.0.2.00100__.
#[derive(Debug)]
pub struct Info {
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Identifier for the cluster to which namespace service is associated.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `ClusterComputeResource`.
    pub cluster: String,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// The self-service namespace capability of the cluster with vSphere Namespaces enabled.
    ///
    /// Possible values:
    ///   - `UNKNOWN`: The initial value that represents the in-progress activity of determining the cluster's self-service namespace capability.
    ///   - `SUPPORTED`: The value that indicates the cluster supports self-service namespace capability. The expected transition UNKNOWN --> SUPPORTED
    ///   - `NOTSUPPORTED`: The value that indicates the cluster doesn't support the self-service namespace capability. The expected transition UNKNOWN --> NOTSUPPORTED
    ///
    ///
    /// For more information see: *Vcenter.Namespaces.NamespaceSelfService.Capability*.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub capability: crate::api::vcenter::namespaces::namespace_self_service::Capability,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// The current status of the namespace-self-service.
    ///
    /// Possible values:
    ///   - `CONFIGURING`: The configuration is being applied to the service.
    ///   - `RUNNING`: The namespace self service is configured correctly. The expected transitions: 1. CONFIGURING --> RUNNING 2. RUNNING --> CONFIGURING. This transition occurs in the below scenarios: a. When different Dev Users/Groups are empowered with self-service namespace access. b. To reconcile the state of the cluster after the cluster upgrade.
    ///   - `REMOVING`: The configuration is being removed and service is being deleted. The expected transitions: 1. CONFIGURING --> RUNNING --> REMOVING 2. CONFIGURING --> REMOVING
    ///   - `DEACTIVATED`: The namespace self service is deactivated. This status also represents the initial status of the service before activation. The expected transitions after the service is activated: 1. CONFIGURING --> RUNNING --> REMOVING --> DEACTIVATED 2. CONFIGURING --> REMOVING --> DEACTIVATED
    ///   - `ERROR`: Failed to apply the configuration to the namespace self-service or unable to deactivate the namespace self-service, user intervention needed. The expected transitions: 1. CONFIGURING --> ERROR 2. CONFIGURING --> RUNNING --> ERROR 3. CONFIGURING --> RUNNING --> REMOVING --> ERROR 4. CONFIGURING --> REMOVING --> ERROR The *Vcenter.Namespaces.NamespaceSelfService.Info.messages* field captures the relevant error messages explaining this ERROR status.
    ///
    ///
    /// For more information see: *Vcenter.Namespaces.NamespaceSelfService.Status*.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub status: crate::api::vcenter::namespaces::namespace_self_service::Status,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Current set of messages associated with the object.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub messages: Vec<crate::api::vcenter::namespaces::instances::Message>,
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
                    cluster: ::core::option::Option::None,
                    capability: ::core::option::Option::None,
                    status: ::core::option::Option::None,
                    messages: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Info>,
        cluster: ::core::option::Option<String>,
        capability: ::core::option::Option<
            crate::api::vcenter::namespaces::namespace_self_service::Capability,
        >,
        status: ::core::option::Option<
            crate::api::vcenter::namespaces::namespace_self_service::Status,
        >,
        messages: ::core::option::Option<
            Vec<crate::api::vcenter::namespaces::instances::Message>,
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
                "cluster" if self.cluster.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cluster),
                    )
                }
                "cluster" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "capability" if self.capability.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.capability),
                    )
                }
                "capability" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "status" if self.status.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.status),
                    )
                }
                "status" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "messages" if self.messages.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.messages),
                    )
                }
                "messages" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                cluster: self.cluster.take().ok_or(::midiserde::protocol::Error)?,
                capability: self.capability.take().ok_or(::midiserde::protocol::Error)?,
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                messages: self.messages.take().ok_or(::midiserde::protocol::Error)?,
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
            "cluster",
            "messages",
            "status",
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
                        ::std::borrow::Cow::Borrowed("cluster"),
                        &self.midiserde_data.cluster,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("capability"),
                        &self.midiserde_data.capability,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("status"),
                        &self.midiserde_data.status,
                    ))
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("messages"),
                        &self.midiserde_data.messages,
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
    pub fn new(
        cluster: impl Into<String>,
        capability: crate::api::vcenter::namespaces::namespace_self_service::Capability,
        status: crate::api::vcenter::namespaces::namespace_self_service::Status,
        messages: Vec<crate::api::vcenter::namespaces::instances::Message>,
    ) -> Self {
        Self {
            cluster: cluster.into(),
            capability,
            status,
            messages,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This schema is deprecated as of __vSphere API 9.1.0.0__.
///
/// The Vcenter.Namespaces.NamespaceSelfService.Summary schema contains basic information about the namespace service.
///
/// This schema was added in __vSphere API 7.0.2.00100__.
#[derive(Debug)]
pub struct Summary {
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Identifier for the cluster to which namespace service is associated.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `ClusterComputeResource`.
    pub cluster: String,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// The self-service namespace capability of the cluster with vSphere Namespaces enabled.
    ///
    /// Possible values:
    ///   - `UNKNOWN`: The initial value that represents the in-progress activity of determining the cluster's self-service namespace capability.
    ///   - `SUPPORTED`: The value that indicates the cluster supports self-service namespace capability. The expected transition UNKNOWN --> SUPPORTED
    ///   - `NOTSUPPORTED`: The value that indicates the cluster doesn't support the self-service namespace capability. The expected transition UNKNOWN --> NOTSUPPORTED
    ///
    ///
    /// For more information see: *Vcenter.Namespaces.NamespaceSelfService.Capability*.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub capability: crate::api::vcenter::namespaces::namespace_self_service::Capability,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// The current status of the namespace-self-service.
    ///
    /// Possible values:
    ///   - `CONFIGURING`: The configuration is being applied to the service.
    ///   - `RUNNING`: The namespace self service is configured correctly. The expected transitions: 1. CONFIGURING --> RUNNING 2. RUNNING --> CONFIGURING. This transition occurs in the below scenarios: a. When different Dev Users/Groups are empowered with self-service namespace access. b. To reconcile the state of the cluster after the cluster upgrade.
    ///   - `REMOVING`: The configuration is being removed and service is being deleted. The expected transitions: 1. CONFIGURING --> RUNNING --> REMOVING 2. CONFIGURING --> REMOVING
    ///   - `DEACTIVATED`: The namespace self service is deactivated. This status also represents the initial status of the service before activation. The expected transitions after the service is activated: 1. CONFIGURING --> RUNNING --> REMOVING --> DEACTIVATED 2. CONFIGURING --> REMOVING --> DEACTIVATED
    ///   - `ERROR`: Failed to apply the configuration to the namespace self-service or unable to deactivate the namespace self-service, user intervention needed. The expected transitions: 1. CONFIGURING --> ERROR 2. CONFIGURING --> RUNNING --> ERROR 3. CONFIGURING --> RUNNING --> REMOVING --> ERROR 4. CONFIGURING --> REMOVING --> ERROR The *Vcenter.Namespaces.NamespaceSelfService.Info.messages* field captures the relevant error messages explaining this ERROR status.
    ///
    ///
    /// For more information see: *Vcenter.Namespaces.NamespaceSelfService.Status*.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub status: crate::api::vcenter::namespaces::namespace_self_service::Status,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Summary {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Summary> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    cluster: ::core::option::Option::None,
                    capability: ::core::option::Option::None,
                    status: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Summary>,
        cluster: ::core::option::Option<String>,
        capability: ::core::option::Option<
            crate::api::vcenter::namespaces::namespace_self_service::Capability,
        >,
        status: ::core::option::Option<
            crate::api::vcenter::namespaces::namespace_self_service::Status,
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
                "cluster" if self.cluster.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cluster),
                    )
                }
                "cluster" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "capability" if self.capability.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.capability),
                    )
                }
                "capability" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "status" if self.status.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.status),
                    )
                }
                "status" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(Summary {
                cluster: self.cluster.take().ok_or(::midiserde::protocol::Error)?,
                capability: self.capability.take().ok_or(::midiserde::protocol::Error)?,
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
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
        const KEYS: &[&::core::primitive::str] = &["capability", "cluster", "status"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Summary,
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
            ::core::matches!(midiserde_index, 0usize..= 2usize)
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
                        ::std::borrow::Cow::Borrowed("cluster"),
                        &self.midiserde_data.cluster,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("capability"),
                        &self.midiserde_data.capability,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("status"),
                        &self.midiserde_data.status,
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
    impl ::midiserde::Serialize for Summary {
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

impl Summary {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        cluster: impl Into<String>,
        capability: crate::api::vcenter::namespaces::namespace_self_service::Capability,
        status: crate::api::vcenter::namespaces::namespace_self_service::Status,
    ) -> Self {
        Self {
            cluster: cluster.into(),
            capability,
            status,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

