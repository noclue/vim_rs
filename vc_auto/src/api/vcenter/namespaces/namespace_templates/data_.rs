// Auto-generated data structures

/// This schema is deprecated as of __vSphere API 9.1.0.0__.
///
/// The Vcenter.Namespaces.NamespaceTemplates.CreateSpec schema contains the specification required to create namespace template.
///
/// This schema was added in __vSphere API 7.0.2.00100__.
#[derive(Debug)]
pub struct CreateSpec {
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Identifier of the namespace template. This has DNS_LABEL restrictions as specified in [](https://tools.ietf.org/html/rfc1123). This name is unique across all namespaces templates in this vCenter server.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `ClusterComputeResource`.
    pub template: String,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Resource quotas that this template defines. Resource quota on the namespace. Refer to *Vcenter.NamespaceManagement.NamespaceResourceOptions.Info.create_resource_quota_type* and use *GET /vcenter/namespace-management/clusters/{cluster}/workload-resource-options* for retrieving the type for the value for this field. For an example of this, see *Vcenter.Namespaces.ResourceQuotaOptionsV1*.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub resource_spec: ::std::collections::BTreeMap<String, midiserde::json::Value>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Storage that this template defines and will be associated with a namespace after namespace realization. This field should not be empty and at least one policy should be supplied. The {link create} throws {term InvalidArgument} exception if this field is set empty.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub storage_specs: Vec<crate::api::vcenter::namespaces::instances::StorageSpec>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// vSphere Networks that this template captures and are associated with the namespace after namespace realization. vSphere Namespaces network objects to be associated with the namespace. The values of this list need to reference names of pre-existing Vcenter.NamespaceManagement.Networks.Info schemas.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// The field must be left missing or `null` if the cluster hosting the namespace uses NSXT_CONTAINER_PLUGIN or NSX_VPC as the network provider, since the network(s) for this namespace will be managed by NSX Container Plugin. If field is missing or `null` when the cluster hosting the namespace uses VSPHERE_NETWORK as its network provider, the namespace will automatically be associated with the cluster's Supervisor Primary Workload Network. The field currently accepts at most only 1 vSphere Namespaces network object reference.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.namespace_management.Network`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.namespace_management.Network`.
    pub networks: Option<Vec<String>>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Permissions associated with namespace template.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// If missing or `null`, only users with the Administrator role can use this template; for example, this template is applied to the namespace created by self-service-users with the Administrator role.
    pub permissions: Option<Vec<crate::api::vcenter::namespaces::namespace_templates::Subject>>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// VM Service specification to be associated with the namespace template. Namespaces created using this template will have access to the virtual machine classes and Content Libraries specified in this {CreateSpec#vmServiceSpec} by default.
    ///
    /// This property was added in __vSphere API 7.0.3.2__.
    ///
    /// If missing or `null`, the namespaces created using this template will not have access to any virtual machine classes by default, and to any Content Libraries by default unless Content Libraries are specified in the {CreateSpec#contentLibraries}.
    pub vm_service_spec: Option<crate::api::vcenter::namespaces::instances::VmServiceSpec>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Content Library specifications to be associated with the namespace template. Namespaces created using this template will have access to the Content Libraries specified in this {CreateSpec#contentLibraries} by default.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// If missing or `null`, the namespaces created using this template will not have access to any Content Libraries by default unless Content Libraries are specified in the {CreateSpec#vmServiceSpec}.
    pub content_libraries: Option<Vec<crate::api::vcenter::namespaces::instances::ContentLibrarySpec>>,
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
                    template: ::core::option::Option::None,
                    resource_spec: ::core::option::Option::None,
                    storage_specs: ::core::option::Option::None,
                    networks: ::core::option::Option::None,
                    permissions: ::core::option::Option::None,
                    vm_service_spec: ::core::option::Option::None,
                    content_libraries: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<CreateSpec>,
        template: ::core::option::Option<String>,
        resource_spec: ::core::option::Option<
            ::std::collections::BTreeMap<String, midiserde::json::Value>,
        >,
        storage_specs: ::core::option::Option<
            Vec<crate::api::vcenter::namespaces::instances::StorageSpec>,
        >,
        networks: ::core::option::Option<::core::option::Option<Vec<String>>>,
        permissions: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::vcenter::namespaces::namespace_templates::Subject>,
            >,
        >,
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
                ("networks", 3usize),
                ("permissions", 4usize),
                ("resource_spec", 1usize),
                ("storage_specs", 2usize),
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
                "permissions" if self.permissions.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.permissions),
                    )
                }
                "permissions" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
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
            *self.midiserde_out = ::core::option::Option::Some(CreateSpec {
                template: self.template.take().ok_or(::midiserde::protocol::Error)?,
                resource_spec: self
                    .resource_spec
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                storage_specs: self
                    .storage_specs
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                networks: self.networks.take().flatten(),
                permissions: self.permissions.take().flatten(),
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
                3usize => self.midiserde_data.networks.is_some(),
                4usize => self.midiserde_data.permissions.is_some(),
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
                        ::std::borrow::Cow::Borrowed("resource_spec"),
                        &self.midiserde_data.resource_spec,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("storage_specs"),
                        &self.midiserde_data.storage_specs,
                    ))
                }
                3usize => {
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
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .permissions
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("permissions"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .vm_service_spec
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("vm_service_spec"),
                            midiserde_value9,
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
                    if let ::core::option::Option::Some(ref midiserde_value10) = self
                        .midiserde_data
                        .content_libraries
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("content_libraries"),
                            midiserde_value10,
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
    pub fn new(
        template: impl Into<String>,
        resource_spec: ::std::collections::BTreeMap<String, midiserde::json::Value>,
        storage_specs: Vec<crate::api::vcenter::namespaces::instances::StorageSpec>,
    ) -> Self {
        Self {
            template: template.into(),
            resource_spec,
            storage_specs,
            networks: None,
            permissions: None,
            vm_service_spec: None,
            content_libraries: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This schema is deprecated as of __vSphere API 9.1.0.0__.
///
/// The Vcenter.Namespaces.NamespaceTemplates.Info schema contains the detailed information about the namespace template.
///
/// This schema was added in __vSphere API 7.0.2.00100__.
#[derive(Debug)]
pub struct Info {
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Identifier for the vSphere cluster associated with namespace template.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `ClusterComputeResource`.
    pub cluster: String,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Name of the namespace template.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.namespaces.NamespaceTemplate`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.namespaces.NamespaceTemplate`.
    pub template: String,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Resource quotas that this template defines. Quotas on the namespace resources. Refer to *GET /vcenter/namespace-management/clusters/{cluster}/workload-resource-options* for the type of the value for this field.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// If missing or `null`, no resource constraints are defined in the namespace template.
    pub resource_spec: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Storage that this template defines and will be associated with a namespace after namespace realization.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub storage_specs: Vec<crate::api::vcenter::namespaces::instances::StorageSpec>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// vSphere Networks that this template captures and are associated with the namespace after namespace realization.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// This field is missing or `null` if the cluster hosting this namespace uses NSXT_CONTAINER_PLUGIN or NSX_VPC as its network provider.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.namespace_management.Network`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.namespace_management.Network`.
    pub networks: Option<Vec<String>>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Permissions associated with namespace template.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// If missing or `null`, only users with the Administrator role can use this template; for example, this template is applied to the namespace created by self-service-users with the Administrator role.
    pub permissions: Option<Vec<crate::api::vcenter::namespaces::namespace_templates::Subject>>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Current set of virtual machine classes and Content Libraries associated with the template.
    ///
    /// This property was added in __vSphere API 7.0.3.2__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    pub vm_service_spec: Option<crate::api::vcenter::namespaces::instances::VmServiceSpec>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Current set of Content Library specifications associated with the template.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    pub content_libraries: Option<Vec<crate::api::vcenter::namespaces::instances::ContentLibrarySpec>>,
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
                    template: ::core::option::Option::None,
                    resource_spec: ::core::option::Option::None,
                    storage_specs: ::core::option::Option::None,
                    networks: ::core::option::Option::None,
                    permissions: ::core::option::Option::None,
                    vm_service_spec: ::core::option::Option::None,
                    content_libraries: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Info>,
        cluster: ::core::option::Option<String>,
        template: ::core::option::Option<String>,
        resource_spec: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        storage_specs: ::core::option::Option<
            Vec<crate::api::vcenter::namespaces::instances::StorageSpec>,
        >,
        networks: ::core::option::Option<::core::option::Option<Vec<String>>>,
        permissions: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::vcenter::namespaces::namespace_templates::Subject>,
            >,
        >,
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
                ("cluster", 0usize),
                ("content_libraries", 7usize),
                ("networks", 4usize),
                ("permissions", 5usize),
                ("resource_spec", 2usize),
                ("storage_specs", 3usize),
                ("template", 1usize),
                ("vm_service_spec", 6usize),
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
                "cluster" if self.cluster.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cluster),
                    )
                }
                "cluster" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "template" if self.template.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.template),
                    )
                }
                "template" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "permissions" if self.permissions.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.permissions),
                    )
                }
                "permissions" => {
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
                "vm_service_spec" if self.vm_service_spec.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.vm_service_spec),
                    )
                }
                "vm_service_spec" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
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
            *self.midiserde_out = ::core::option::Option::Some(Info {
                cluster: self.cluster.take().ok_or(::midiserde::protocol::Error)?,
                template: self.template.take().ok_or(::midiserde::protocol::Error)?,
                resource_spec: self.resource_spec.take().flatten(),
                storage_specs: self
                    .storage_specs
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                networks: self.networks.take().flatten(),
                permissions: self.permissions.take().flatten(),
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
            "cluster",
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
                2usize => self.midiserde_data.resource_spec.is_some(),
                3usize => true,
                4usize => self.midiserde_data.networks.is_some(),
                5usize => self.midiserde_data.permissions.is_some(),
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
                        ::std::borrow::Cow::Borrowed("cluster"),
                        &self.midiserde_data.cluster,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("template"),
                        &self.midiserde_data.template,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .resource_spec
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("resource_spec"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("storage_specs"),
                        &self.midiserde_data.storage_specs,
                    ))
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .networks
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("networks"),
                            midiserde_value9,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value10) = self
                        .midiserde_data
                        .permissions
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("permissions"),
                            midiserde_value10,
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
                6usize => self.midiserde_data.vm_service_spec.is_some(),
                7usize => self.midiserde_data.content_libraries.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value11) = self
                        .midiserde_data
                        .vm_service_spec
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("vm_service_spec"),
                            midiserde_value11,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .content_libraries
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("content_libraries"),
                            midiserde_value12,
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
                if midiserde_index >= 8usize {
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
        template: impl Into<String>,
        storage_specs: Vec<crate::api::vcenter::namespaces::instances::StorageSpec>,
    ) -> Self {
        Self {
            cluster: cluster.into(),
            template: template.into(),
            resource_spec: None,
            storage_specs,
            networks: None,
            permissions: None,
            vm_service_spec: None,
            content_libraries: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This schema is deprecated as of __vSphere API 9.1.0.0__.
///
/// The Vcenter.Namespaces.NamespaceTemplates.InfoV2 schema contains the detailed information about the namespace template on a Supervisor.
///
/// This schema was added in __vSphere API 8.0.0.1__.
#[derive(Debug)]
pub struct InfoV2 {
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Identifier for the Supervisor associated with namespace template.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    pub supervisor: String,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Name of the namespace template.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.namespaces.NamespaceTemplate`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.namespaces.NamespaceTemplate`.
    pub template: String,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Resource quotas that this template defines. Quotas on the namespace resources. Refer to *GET /vcenter/namespace-management/clusters/{cluster}/workload-resource-options* for the type of the value for this field.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// If missing or `null`, no resource constraints are defined in the namespace template.
    pub resource_spec: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Storage that this template defines and will be associated with a namespace after namespace realization.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub storage_specs: Vec<crate::api::vcenter::namespaces::instances::StorageSpec>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// vSphere Networks that this template captures and are associated with the namespace after namespace realization.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// This field is missing or `null` if the cluster hosting this namespace uses NSXT_CONTAINER_PLUGIN or NSX_VPC as its network provider.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.namespace_management.Network`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.namespace_management.Network`.
    pub networks: Option<Vec<String>>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Permissions associated with namespace template.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// If missing or `null`, only users with the Administrator role can use this template; for example, this template is applied to the namespace created by self-service-users with the Administrator role.
    pub permissions: Option<Vec<crate::api::vcenter::namespaces::namespace_templates::Subject>>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Current set of virtual machine classes and Content Libraries associated with the template.
    ///
    /// This property was added in __vSphere API 7.0.3.2__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    pub vm_service_spec: Option<crate::api::vcenter::namespaces::instances::VmServiceSpec>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Current set of Content Library specifications associated with the template.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    pub content_libraries: Option<Vec<crate::api::vcenter::namespaces::instances::ContentLibrarySpec>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for InfoV2 {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<InfoV2> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    supervisor: ::core::option::Option::None,
                    template: ::core::option::Option::None,
                    resource_spec: ::core::option::Option::None,
                    storage_specs: ::core::option::Option::None,
                    networks: ::core::option::Option::None,
                    permissions: ::core::option::Option::None,
                    vm_service_spec: ::core::option::Option::None,
                    content_libraries: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<InfoV2>,
        supervisor: ::core::option::Option<String>,
        template: ::core::option::Option<String>,
        resource_spec: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        storage_specs: ::core::option::Option<
            Vec<crate::api::vcenter::namespaces::instances::StorageSpec>,
        >,
        networks: ::core::option::Option<::core::option::Option<Vec<String>>>,
        permissions: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::vcenter::namespaces::namespace_templates::Subject>,
            >,
        >,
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
                ("content_libraries", 7usize),
                ("networks", 4usize),
                ("permissions", 5usize),
                ("resource_spec", 2usize),
                ("storage_specs", 3usize),
                ("supervisor", 0usize),
                ("template", 1usize),
                ("vm_service_spec", 6usize),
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
                "supervisor" if self.supervisor.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.supervisor),
                    )
                }
                "supervisor" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "template" if self.template.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.template),
                    )
                }
                "template" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "permissions" if self.permissions.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.permissions),
                    )
                }
                "permissions" => {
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
                "vm_service_spec" if self.vm_service_spec.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.vm_service_spec),
                    )
                }
                "vm_service_spec" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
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
            *self.midiserde_out = ::core::option::Option::Some(InfoV2 {
                supervisor: self.supervisor.take().ok_or(::midiserde::protocol::Error)?,
                template: self.template.take().ok_or(::midiserde::protocol::Error)?,
                resource_spec: self.resource_spec.take().flatten(),
                storage_specs: self
                    .storage_specs
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                networks: self.networks.take().flatten(),
                permissions: self.permissions.take().flatten(),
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
            "supervisor",
            "template",
            "vm_service_spec",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b InfoV2,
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
                2usize => self.midiserde_data.resource_spec.is_some(),
                3usize => true,
                4usize => self.midiserde_data.networks.is_some(),
                5usize => self.midiserde_data.permissions.is_some(),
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
                        ::std::borrow::Cow::Borrowed("supervisor"),
                        &self.midiserde_data.supervisor,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("template"),
                        &self.midiserde_data.template,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .resource_spec
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("resource_spec"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("storage_specs"),
                        &self.midiserde_data.storage_specs,
                    ))
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .networks
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("networks"),
                            midiserde_value9,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value10) = self
                        .midiserde_data
                        .permissions
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("permissions"),
                            midiserde_value10,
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
                6usize => self.midiserde_data.vm_service_spec.is_some(),
                7usize => self.midiserde_data.content_libraries.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value11) = self
                        .midiserde_data
                        .vm_service_spec
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("vm_service_spec"),
                            midiserde_value11,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .content_libraries
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("content_libraries"),
                            midiserde_value12,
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
                if midiserde_index >= 8usize {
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
    impl ::midiserde::Serialize for InfoV2 {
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

impl InfoV2 {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        supervisor: impl Into<String>,
        template: impl Into<String>,
        storage_specs: Vec<crate::api::vcenter::namespaces::instances::StorageSpec>,
    ) -> Self {
        Self {
            supervisor: supervisor.into(),
            template: template.into(),
            resource_spec: None,
            storage_specs,
            networks: None,
            permissions: None,
            vm_service_spec: None,
            content_libraries: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This schema is deprecated as of __vSphere API 9.1.0.0__.
///
/// The Vcenter.Namespaces.NamespaceTemplates.Subject schema contains the user or group information granted for namespace self service.
///
/// This schema was added in __vSphere API 7.0.2.00100__.
#[derive(Debug)]
pub struct Subject {
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Type of the subject.
    ///
    /// Possible values:
    ///   - `USER`: Single user.
    ///   - `GROUP`: Group of users.
    ///
    ///
    /// For more information see: *Vcenter.Namespaces.Access.SubjectType*.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub subject_type: crate::api::vcenter::namespaces::access::SubjectType,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Name of the subject.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub subject: String,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Domain of the subject.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    pub domain: String,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Subject {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Subject> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    subject_type: ::core::option::Option::None,
                    subject: ::core::option::Option::None,
                    domain: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Subject>,
        subject_type: ::core::option::Option<
            crate::api::vcenter::namespaces::access::SubjectType,
        >,
        subject: ::core::option::Option<String>,
        domain: ::core::option::Option<String>,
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
                "subject_type" if self.subject_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.subject_type),
                    )
                }
                "subject_type" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "subject" if self.subject.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.subject),
                    )
                }
                "subject" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "domain" if self.domain.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.domain),
                    )
                }
                "domain" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(Subject {
                subject_type: self
                    .subject_type
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                subject: self.subject.take().ok_or(::midiserde::protocol::Error)?,
                domain: self.domain.take().ok_or(::midiserde::protocol::Error)?,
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
        const KEYS: &[&::core::primitive::str] = &["domain", "subject", "subject_type"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Subject,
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
                        ::std::borrow::Cow::Borrowed("subject_type"),
                        &self.midiserde_data.subject_type,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("subject"),
                        &self.midiserde_data.subject,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("domain"),
                        &self.midiserde_data.domain,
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
    impl ::midiserde::Serialize for Subject {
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

impl Subject {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        subject_type: crate::api::vcenter::namespaces::access::SubjectType,
        subject: impl Into<String>,
        domain: impl Into<String>,
    ) -> Self {
        Self {
            subject_type,
            subject: subject.into(),
            domain: domain.into(),
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This schema is deprecated as of __vSphere API 9.1.0.0__.
///
/// The Vcenter.Namespaces.NamespaceTemplates.Summary schema contains the basic information about the namespace template.
///
/// This schema was added in __vSphere API 7.0.2.00100__.
#[derive(Debug)]
pub struct Summary {
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Identifier for the vSphere cluster associated with namespace template.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `ClusterComputeResource`.
    pub cluster: String,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Name of the namespace template.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.namespaces.NamespaceTemplate`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.namespaces.NamespaceTemplate`.
    pub template: String,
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
                    template: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Summary>,
        cluster: ::core::option::Option<String>,
        template: ::core::option::Option<String>,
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
                "template" if self.template.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.template),
                    )
                }
                "template" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                template: self.template.take().ok_or(::midiserde::protocol::Error)?,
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
        const KEYS: &[&::core::primitive::str] = &["cluster", "template"];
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
                        ::std::borrow::Cow::Borrowed("cluster"),
                        &self.midiserde_data.cluster,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("template"),
                        &self.midiserde_data.template,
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
    pub fn new(cluster: impl Into<String>, template: impl Into<String>) -> Self {
        Self {
            cluster: cluster.into(),
            template: template.into(),
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This schema is deprecated as of __vSphere API 9.1.0.0__.
///
/// The Vcenter.Namespaces.NamespaceTemplates.SummaryV2 schema contains the basic information about the namespace template on a Supervisor.
///
/// This schema was added in __vSphere API 8.0.0.1__.
#[derive(Debug)]
pub struct SummaryV2 {
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Identifier for the Supervisor associated with namespace template.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    pub supervisor: String,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Name of the namespace template.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.namespaces.NamespaceTemplate`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.namespaces.NamespaceTemplate`.
    pub template: String,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for SummaryV2 {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<SummaryV2> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    supervisor: ::core::option::Option::None,
                    template: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<SummaryV2>,
        supervisor: ::core::option::Option<String>,
        template: ::core::option::Option<String>,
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
                "supervisor" if self.supervisor.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.supervisor),
                    )
                }
                "supervisor" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "template" if self.template.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.template),
                    )
                }
                "template" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(SummaryV2 {
                supervisor: self.supervisor.take().ok_or(::midiserde::protocol::Error)?,
                template: self.template.take().ok_or(::midiserde::protocol::Error)?,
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
        const KEYS: &[&::core::primitive::str] = &["supervisor", "template"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b SummaryV2,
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
                        ::std::borrow::Cow::Borrowed("supervisor"),
                        &self.midiserde_data.supervisor,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("template"),
                        &self.midiserde_data.template,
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
    impl ::midiserde::Serialize for SummaryV2 {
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

impl SummaryV2 {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(supervisor: impl Into<String>, template: impl Into<String>) -> Self {
        Self {
            supervisor: supervisor.into(),
            template: template.into(),
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This schema is deprecated as of __vSphere API 9.1.0.0__.
///
/// The Vcenter.Namespaces.NamespaceTemplates.UpdateSpec schema contains the specification required to update a namespace namespace template.
///
/// This schema was added in __vSphere API 7.0.2.00100__.
#[derive(Debug, Default)]
pub struct UpdateSpec {
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Resource quota on the namespace. Refer to *Vcenter.NamespaceManagement.NamespaceResourceOptions.Info.create_resource_quota_type* and use *GET /vcenter/namespace-management/clusters/{cluster}/workload-resource-options* for retrieving the type for the value for this field. For an example of this, see *Vcenter.Namespaces.ResourceQuotaOptionsV1*.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// If missing or `null`, no resource limits will be set on the namespace.
    pub resource_spec: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Storage that this template defines and will be associated with a namespace after namespace realization.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// If missing or `null` then no update will be made.
    pub storage_specs: Option<Vec<crate::api::vcenter::namespaces::instances::StorageSpec>>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// vSphere Namespaces network objects to be associated with the namespace. The values of this list need to reference names of pre-existing Vcenter.NamespaceManagement.Networks.Info schemas.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// The field must be left missing or `null` if the cluster hosting the namespace uses NSXT_CONTAINER_PLUGIN or NSX_VPC as the network provider, since the network(s) for this namespace will be managed by NSX Container Plugin. If field is missing or `null` when the cluster hosting the namespace uses VSPHERE_NETWORK as its network provider, the namespace will automatically be associated with the cluster's Supervisor Primary Workload Network. The field currently accepts at most only 1 vSphere Namespaces network object reference.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.namespace_management.Network`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.namespace_management.Network`.
    pub networks: Option<Vec<String>>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Permissions associated with namespace template.
    ///
    /// This property was added in __vSphere API 7.0.2.00100__.
    ///
    /// If missing or `null`, only users with the Administrator role can use this template; for example, this template is applied to the namespace created by self-service-users with the Administrator role.
    pub permissions: Option<Vec<crate::api::vcenter::namespaces::namespace_templates::Subject>>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// VM Service specification to be associated with the namespace template. The virtual machine classes and Content Library associations of the template will be updated according to this {UpdateSpec#vmServiceSpec}.
    ///
    /// This property was added in __vSphere API 7.0.3.2__.
    ///
    /// If missing or `null`, the namespaces created using this template will not have access to any virtual machine classes by default, and to any Content Libraries by default unless Content Libraries are specified in the {UpdateSpec#contentLibraries}.
    pub vm_service_spec: Option<crate::api::vcenter::namespaces::instances::VmServiceSpec>,
    /// This property is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Content Library specifications to be associated with the namespace template. Namespaces created using this template will have access to the Content Libraries specified in this {UpdateSpec#contentLibraries} by default.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// If missing or `null`, the namespaces created using this template will not have access to any Content Libraries by default unless Content Libraries are specified in the {UpdateSpec#vmServiceSpec}.
    pub content_libraries: Option<Vec<crate::api::vcenter::namespaces::instances::ContentLibrarySpec>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for UpdateSpec {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<UpdateSpec> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    resource_spec: ::core::option::Option::None,
                    storage_specs: ::core::option::Option::None,
                    networks: ::core::option::Option::None,
                    permissions: ::core::option::Option::None,
                    vm_service_spec: ::core::option::Option::None,
                    content_libraries: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<UpdateSpec>,
        resource_spec: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        storage_specs: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::vcenter::namespaces::instances::StorageSpec>,
            >,
        >,
        networks: ::core::option::Option<::core::option::Option<Vec<String>>>,
        permissions: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::vcenter::namespaces::namespace_templates::Subject>,
            >,
        >,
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
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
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
                "permissions" if self.permissions.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.permissions),
                    )
                }
                "permissions" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "vm_service_spec" if self.vm_service_spec.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.vm_service_spec),
                    )
                }
                "vm_service_spec" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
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
            *self.midiserde_out = ::core::option::Option::Some(UpdateSpec {
                resource_spec: self.resource_spec.take().flatten(),
                storage_specs: self.storage_specs.take().flatten(),
                networks: self.networks.take().flatten(),
                permissions: self.permissions.take().flatten(),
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
        midiserde_key1: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "content_libraries",
            "networks",
            "permissions",
            "resource_spec",
            "storage_specs",
            "vm_service_spec",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b UpdateSpec,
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
                0usize => self.midiserde_data.resource_spec.is_some(),
                1usize => self.midiserde_data.storage_specs.is_some(),
                2usize => self.midiserde_data.networks.is_some(),
                3usize => self.midiserde_data.permissions.is_some(),
                4usize => self.midiserde_data.vm_service_spec.is_some(),
                5usize => self.midiserde_data.content_libraries.is_some(),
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
                        .resource_spec
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("resource_spec"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .storage_specs
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("storage_specs"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .networks
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("networks"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .permissions
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("permissions"),
                            midiserde_value9,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value10) = self
                        .midiserde_data
                        .vm_service_spec
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("vm_service_spec"),
                            midiserde_value10,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value11) = self
                        .midiserde_data
                        .content_libraries
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("content_libraries"),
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
    impl ::midiserde::Serialize for UpdateSpec {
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

