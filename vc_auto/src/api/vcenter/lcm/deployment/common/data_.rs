// Auto-generated data structures

/// The Vcenter.Lcm.Deployment.Common.ApplianceDeployment schema describes the new appliance deployment configuration.
///
/// This schema was added in __vSphere API 9.0.0.0__.
pub struct ApplianceDeployment {
    /// The VM name of the appliance to deploy.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If name is not specified, default VM name will be used with following format: vcenter-upgrade-[upgrade-uuid].
    pub name: Option<String>,
    /// A size descriptor based on the number of virtual machines which will be managed by the new vCenter appliance.
    ///
    /// Possible values:
    ///   - `TINY`: Appliance size of 'tiny'.
    ///   - `SMALL`: Appliance size of 'small'.
    ///   - `MEDIUM`: Appliance size of 'medium'.
    ///   - `LARGE`: Appliance size of 'large',
    ///   - `XLARGE`: Appliance size of 'extra large'.
    ///
    ///
    /// For more information see: *Vcenter.Lcm.Deployment.Common.ApplianceSize*.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If size is not provided, will use the size of the source VCSA
    pub size: Option<crate::api::vcenter::lcm::deployment::common::ApplianceSize>,
    /// Whether to deploy the appliance with thin mode virtual disks.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null`, the source vCenter disk deployment will be tried. If there is no information provided for the source container a default value of thin deployment will be set.
    pub thin_disk_mode: Option<bool>,
    /// The disk size of the new vCenter appliance.
    ///
    /// Possible values:
    ///   - `REGULAR`: Regular storage
    ///   - `LARGE`: Large storage
    ///   - `XLARGE`: Extra large storage
    ///
    ///
    /// For more information see: *Vcenter.Lcm.Deployment.Common.StorageSize*.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If disk_size is not provided, will use the diskSize of the source VCSA.
    pub disk_size: Option<crate::api::vcenter::lcm::deployment::common::StorageSize>,
    /// A root password to be used for that appliance. During migration upgrade it is only temporary passwords. It must conform to the following requirements: 
    ///    -  At least 8 characters.
    ///    -  No more than 20 characters.
    ///    -  At least 1 uppercase character.
    ///    -  At least 1 lowercase character.
    ///    -  At least 1 number.
    ///    -  At least 1 special character (e.g., '!', '(', '@', etc.).
    ///    -  Only visible A-Z, a-z, 0-9 and punctuation (spaces are not allowed)
    ///
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub root_password: String,
    /// The network settings of the appliance to be deployed.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` the appliance will be deployed with an automatically selected link-local address.
    pub network_settings: Option<crate::api::vcenter::lcm::deployment::common::Network>,
    /// Custom location of the OVA for deployment.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` use the OVA file for the desired version in the configured repository.
    pub ova_info: Option<crate::api::vcenter::lcm::deployment::common::OvaInfo>,
    /// This key describes the enabling option for the VMware's Customer Experience Improvement Program (CEIP).
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null`, defaults to True
    pub ceip_enabled: Option<bool>,
    /// Resource allocation information of CPU.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` will deploy the appliance with no cpu reservation.
    pub cpu_allocation: Option<crate::api::vcenter::lcm::deployment::common::ResourceAllocationInfo>,
    /// Resource allocation information of Memory
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` will deploy the appliance with no memory reservation.
    pub memory_allocation: Option<crate::api::vcenter::lcm::deployment::common::ResourceAllocationInfo>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

impl std::fmt::Debug for ApplianceDeployment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ApplianceDeployment")
            .field("name", &self.name)
            .field("size", &self.size)
            .field("thin_disk_mode", &self.thin_disk_mode)
            .field("disk_size", &self.disk_size)
            .field("root_password", &"<redacted>")
            .field("network_settings", &self.network_settings)
            .field("ova_info", &self.ova_info)
            .field("ceip_enabled", &self.ceip_enabled)
            .field("cpu_allocation", &self.cpu_allocation)
            .field("memory_allocation", &self.memory_allocation)
            .finish_non_exhaustive()
    }
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ApplianceDeployment {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ApplianceDeployment> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    name: ::core::option::Option::None,
                    size: ::core::option::Option::None,
                    thin_disk_mode: ::core::option::Option::None,
                    disk_size: ::core::option::Option::None,
                    root_password: ::core::option::Option::None,
                    network_settings: ::core::option::Option::None,
                    ova_info: ::core::option::Option::None,
                    ceip_enabled: ::core::option::Option::None,
                    cpu_allocation: ::core::option::Option::None,
                    memory_allocation: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ApplianceDeployment>,
        name: ::core::option::Option<::core::option::Option<String>>,
        size: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::lcm::deployment::common::ApplianceSize,
            >,
        >,
        thin_disk_mode: ::core::option::Option<::core::option::Option<bool>>,
        disk_size: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::lcm::deployment::common::StorageSize,
            >,
        >,
        root_password: ::core::option::Option<String>,
        network_settings: ::core::option::Option<
            ::core::option::Option<crate::api::vcenter::lcm::deployment::common::Network>,
        >,
        ova_info: ::core::option::Option<
            ::core::option::Option<crate::api::vcenter::lcm::deployment::common::OvaInfo>,
        >,
        ceip_enabled: ::core::option::Option<::core::option::Option<bool>>,
        cpu_allocation: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::lcm::deployment::common::ResourceAllocationInfo,
            >,
        >,
        memory_allocation: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::lcm::deployment::common::ResourceAllocationInfo,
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
                ("ceip_enabled", 7usize),
                ("cpu_allocation", 8usize),
                ("disk_size", 3usize),
                ("memory_allocation", 9usize),
                ("name", 0usize),
                ("network_settings", 5usize),
                ("ova_info", 6usize),
                ("root_password", 4usize),
                ("size", 1usize),
                ("thin_disk_mode", 2usize),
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
                "size" if self.size.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.size),
                    )
                }
                "size" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "thin_disk_mode" if self.thin_disk_mode.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.thin_disk_mode),
                    )
                }
                "thin_disk_mode" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "disk_size" if self.disk_size.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.disk_size),
                    )
                }
                "disk_size" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "root_password" if self.root_password.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.root_password),
                    )
                }
                "root_password" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "network_settings" if self.network_settings.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.network_settings),
                    )
                }
                "network_settings" => {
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
                "ova_info" if self.ova_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.ova_info),
                    )
                }
                "ova_info" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "ceip_enabled" if self.ceip_enabled.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.ceip_enabled),
                    )
                }
                "ceip_enabled" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "cpu_allocation" if self.cpu_allocation.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cpu_allocation),
                    )
                }
                "cpu_allocation" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "memory_allocation" if self.memory_allocation.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.memory_allocation),
                    )
                }
                "memory_allocation" => {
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
            *self.midiserde_out = ::core::option::Option::Some(ApplianceDeployment {
                name: self.name.take().flatten(),
                size: self.size.take().flatten(),
                thin_disk_mode: self.thin_disk_mode.take().flatten(),
                disk_size: self.disk_size.take().flatten(),
                root_password: self
                    .root_password
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                network_settings: self.network_settings.take().flatten(),
                ova_info: self.ova_info.take().flatten(),
                ceip_enabled: self.ceip_enabled.take().flatten(),
                cpu_allocation: self.cpu_allocation.take().flatten(),
                memory_allocation: self.memory_allocation.take().flatten(),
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
            "ceip_enabled",
            "cpu_allocation",
            "disk_size",
            "memory_allocation",
            "name",
            "network_settings",
            "ova_info",
            "root_password",
            "size",
            "thin_disk_mode",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ApplianceDeployment,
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
                0usize => self.midiserde_data.name.is_some(),
                1usize => self.midiserde_data.size.is_some(),
                2usize => self.midiserde_data.thin_disk_mode.is_some(),
                3usize => self.midiserde_data.disk_size.is_some(),
                4usize => true,
                5usize => self.midiserde_data.network_settings.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value10) = self
                        .midiserde_data
                        .name
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("name"),
                            midiserde_value10,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value11) = self
                        .midiserde_data
                        .size
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("size"),
                            midiserde_value11,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .thin_disk_mode
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("thin_disk_mode"),
                            midiserde_value12,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value13) = self
                        .midiserde_data
                        .disk_size
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("disk_size"),
                            midiserde_value13,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("root_password"),
                        &self.midiserde_data.root_password,
                    ))
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value14) = self
                        .midiserde_data
                        .network_settings
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("network_settings"),
                            midiserde_value14,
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
                6usize => self.midiserde_data.ova_info.is_some(),
                7usize => self.midiserde_data.ceip_enabled.is_some(),
                8usize => self.midiserde_data.cpu_allocation.is_some(),
                9usize => self.midiserde_data.memory_allocation.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value15) = self
                        .midiserde_data
                        .ova_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("ova_info"),
                            midiserde_value15,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value16) = self
                        .midiserde_data
                        .ceip_enabled
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("ceip_enabled"),
                            midiserde_value16,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    if let ::core::option::Option::Some(ref midiserde_value17) = self
                        .midiserde_data
                        .cpu_allocation
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("cpu_allocation"),
                            midiserde_value17,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                9usize => {
                    if let ::core::option::Option::Some(ref midiserde_value18) = self
                        .midiserde_data
                        .memory_allocation
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("memory_allocation"),
                            midiserde_value18,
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
                if midiserde_index >= 10usize {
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
    impl ::midiserde::Serialize for ApplianceDeployment {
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

impl ApplianceDeployment {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(root_password: impl Into<String>) -> Self {
        Self {
            name: None,
            size: None,
            thin_disk_mode: None,
            disk_size: None,
            root_password: root_password.into(),
            network_settings: None,
            ova_info: None,
            ceip_enabled: None,
            cpu_allocation: None,
            memory_allocation: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.Lcm.Deployment.Common.ApplianceDeploymentConfig schema contains the new appliance deployment configuration.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug)]
pub struct ApplianceDeploymentConfig {
    /// A connection to container, which hosts the source appliance. This connection information is required for automatically extracting and preserving VM configuration during deployment, e.g. Virtual Ethernet Cards. If either the current vCenter is self managed or the VM configuration is not necessary to be preserved during deployment this field might be omitted.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// Not required if the current VCenter is self managed. Otherwise if not set VM configuration won't be preserved.
    pub source_container: Option<crate::api::vcenter::lcm::deployment::common::Connection>,
    /// Description of the new appliance configuration.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub appliance: crate::api::vcenter::lcm::deployment::common::ApplianceDeployment,
    /// ESX or VC on which to deploy the appliance.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` the target appliance will be deployed on the same location as current vCenter. If current vCenter is not self managed and source container is not specified, upgrade initialization will fail.
    pub location: Option<crate::api::vcenter::lcm::deployment::common::Location>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ApplianceDeploymentConfig {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor
    for MidiserdePlace<ApplianceDeploymentConfig> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    source_container: ::core::option::Option::None,
                    appliance: ::core::option::Option::None,
                    location: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<
            ApplianceDeploymentConfig,
        >,
        source_container: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::lcm::deployment::common::Connection,
            >,
        >,
        appliance: ::core::option::Option<
            crate::api::vcenter::lcm::deployment::common::ApplianceDeployment,
        >,
        location: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::lcm::deployment::common::Location,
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
                "source_container" if self.source_container.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.source_container),
                    )
                }
                "source_container" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "appliance" if self.appliance.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.appliance),
                    )
                }
                "appliance" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "location" if self.location.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.location),
                    )
                }
                "location" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(ApplianceDeploymentConfig {
                source_container: self.source_container.take().flatten(),
                appliance: self.appliance.take().ok_or(::midiserde::protocol::Error)?,
                location: self.location.take().flatten(),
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
            "appliance",
            "location",
            "source_container",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ApplianceDeploymentConfig,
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
                0usize => self.midiserde_data.source_container.is_some(),
                1usize => true,
                2usize => self.midiserde_data.location.is_some(),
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
                        .source_container
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("source_container"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("appliance"),
                        &self.midiserde_data.appliance,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .location
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("location"),
                            midiserde_value4,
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
    impl ::midiserde::Serialize for ApplianceDeploymentConfig {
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

impl ApplianceDeploymentConfig {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(appliance: crate::api::vcenter::lcm::deployment::common::ApplianceDeployment) -> Self {
        Self {
            source_container: None,
            appliance,
            location: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.Lcm.Deployment.Common.CommonInfo schema contains information common to all tasks.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug)]
pub struct CommonInfo {
    /// Description of the operation associated with the task.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub description: crate::api::vapi::std::LocalizableMessage,
    /// Status of the operation associated with the task.
    ///
    /// Possible values:
    ///   - `PENDING`: The operation is in pending state.
    ///   - `RUNNING`: The operation is in progress.
    ///   - `BLOCKED`: The operation is blocked.
    ///   - `SUCCEEDED`: The operation completed successfully.
    ///   - `FAILED`: The operation failed.
    ///   - `CANCELED`: The operation was canceled.
    ///
    ///
    /// For more information see: *Vcenter.Lcm.Deployment.Common.Status*.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub status: crate::api::vcenter::lcm::deployment::common::Status,
    /// Flag to indicate whether or not the operation can be cancelled. The value may change as the operation progresses.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub cancelable: bool,
    /// Description of the error if the operation status is "FAILED" or the upgrade has been canceled.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` there is no error raised by the upgrade
    pub error: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Time when the operation is started.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of status is one of *Vcenter.Lcm.Deployment.Common.Status.RUNNING*, *Vcenter.Lcm.Deployment.Common.Status.BLOCKED*, *Vcenter.Lcm.Deployment.Common.Status.SUCCEEDED*, *Vcenter.Lcm.Deployment.Common.Status.FAILED*, or *Vcenter.Lcm.Deployment.Common.Status.CANCELED*.
    pub start_time: Option<String>,
    /// Time when the operation is completed.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of status is one of *Vcenter.Lcm.Deployment.Common.Status.SUCCEEDED*, *Vcenter.Lcm.Deployment.Common.Status.FAILED*, or *Vcenter.Lcm.Deployment.Common.Status.CANCELED*.
    pub end_time: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for CommonInfo {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<CommonInfo> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    description: ::core::option::Option::None,
                    status: ::core::option::Option::None,
                    cancelable: ::core::option::Option::None,
                    error: ::core::option::Option::None,
                    start_time: ::core::option::Option::None,
                    end_time: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<CommonInfo>,
        description: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        status: ::core::option::Option<
            crate::api::vcenter::lcm::deployment::common::Status,
        >,
        cancelable: ::core::option::Option<bool>,
        error: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        start_time: ::core::option::Option<::core::option::Option<String>>,
        end_time: ::core::option::Option<::core::option::Option<String>>,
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
                "description" if self.description.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.description),
                    )
                }
                "description" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "status" if self.status.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.status),
                    )
                }
                "status" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "cancelable" if self.cancelable.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cancelable),
                    )
                }
                "cancelable" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error" if self.error.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error),
                    )
                }
                "error" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "start_time" if self.start_time.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.start_time),
                    )
                }
                "start_time" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "end_time" if self.end_time.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.end_time),
                    )
                }
                "end_time" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(CommonInfo {
                description: self
                    .description
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                cancelable: self.cancelable.take().ok_or(::midiserde::protocol::Error)?,
                error: self.error.take().flatten(),
                start_time: self.start_time.take().flatten(),
                end_time: self.end_time.take().flatten(),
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
            "cancelable",
            "description",
            "end_time",
            "error",
            "start_time",
            "status",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b CommonInfo,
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
                3usize => self.midiserde_data.error.is_some(),
                4usize => self.midiserde_data.start_time.is_some(),
                5usize => self.midiserde_data.end_time.is_some(),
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
                        ::std::borrow::Cow::Borrowed("description"),
                        &self.midiserde_data.description,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("status"),
                        &self.midiserde_data.status,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("cancelable"),
                        &self.midiserde_data.cancelable,
                    ))
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .error
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .start_time
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("start_time"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .end_time
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("end_time"),
                            midiserde_value8,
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
    impl ::midiserde::Serialize for CommonInfo {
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

impl CommonInfo {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        description: crate::api::vapi::std::LocalizableMessage,
        status: crate::api::vcenter::lcm::deployment::common::Status,
        cancelable: bool,
    ) -> Self {
        Self {
            description,
            status,
            cancelable,
            error: None,
            start_time: None,
            end_time: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.Lcm.Deployment.Common.CommonPrecheckResult schema describes the common between different frameworks result of a single precheck execution.
///
/// This schema was added in __vSphere API 9.1.0.0__.
#[derive(Debug)]
pub struct CommonPrecheckResult {
    /// Id of the precheck
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub id: String,
    /// *Vcenter.Lcm.Deployment.Common.PrecheckState* PrecheckState of precheck at the time of getting the status.
    ///
    /// Possible values:
    ///   - `NOT_EXECUTED`: Precheck is not executed yet
    ///   - `EXECUTED`: Precheck is executed
    ///   - `SKIPPED`: Precheck is skipped
    ///   - `DISABLED`: Precheck is disabled
    ///
    ///
    /// For more information see: *Vcenter.Lcm.Deployment.Common.PrecheckState*.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub state: crate::api::vcenter::lcm::deployment::common::PrecheckState,
    /// Notifications - List of Info, Errors and Warnings message encountered while running precheck.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null` there was no notification generated while executing precheck.
    pub notifications: Option<crate::api::vcenter::lcm::Notifications>,
    /// Description of the fatal error which occurred during precheck (with id) execution which prevented the precheck process to continue. For example: "Failed to load a library" "Service crash" etc.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null` there was no error that prevented the execution of the checks.
    pub error: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for CommonPrecheckResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<CommonPrecheckResult> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    id: ::core::option::Option::None,
                    state: ::core::option::Option::None,
                    notifications: ::core::option::Option::None,
                    error: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<CommonPrecheckResult>,
        id: ::core::option::Option<String>,
        state: ::core::option::Option<
            crate::api::vcenter::lcm::deployment::common::PrecheckState,
        >,
        notifications: ::core::option::Option<
            ::core::option::Option<crate::api::vcenter::lcm::Notifications>,
        >,
        error: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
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
                "id" if self.id.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.id),
                    )
                }
                "id" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "state" if self.state.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.state),
                    )
                }
                "state" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "notifications" if self.notifications.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.notifications),
                    )
                }
                "notifications" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "error" if self.error.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error),
                    )
                }
                "error" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(CommonPrecheckResult {
                id: self.id.take().ok_or(::midiserde::protocol::Error)?,
                state: self.state.take().ok_or(::midiserde::protocol::Error)?,
                notifications: self.notifications.take().flatten(),
                error: self.error.take().flatten(),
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
            "error",
            "id",
            "notifications",
            "state",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b CommonPrecheckResult,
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
                2usize => self.midiserde_data.notifications.is_some(),
                3usize => self.midiserde_data.error.is_some(),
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
                        ::std::borrow::Cow::Borrowed("id"),
                        &self.midiserde_data.id,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("state"),
                        &self.midiserde_data.state,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .notifications
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("notifications"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .error
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error"),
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
    impl ::midiserde::Serialize for CommonPrecheckResult {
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

impl CommonPrecheckResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(id: impl Into<String>, state: crate::api::vcenter::lcm::deployment::common::PrecheckState) -> Self {
        Self {
            id: id.into(),
            state,
            notifications: None,
            error: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.Lcm.Deployment.Common.Connection schema contains information used to connect to a vCenter or ESXi.
///
/// This schema was added in __vSphere API 9.0.0.0__.
pub struct Connection {
    /// The IP address or DNS resolvable name of the ESX/VC host. If a DNS resolvable name is provided, it must be resolvable from the source appliance.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub hostname: String,
    /// A username with administrative privileges on the ESX/VC host.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub username: String,
    /// The password of the *Vcenter.Lcm.Deployment.Common.Connection.username* on the ESX/VC host.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub password: String,
    /// The port number for the ESX/VC.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null`, defaults to 443
    pub https_port: Option<i64>,
    /// A flag to indicate whether the ssl verification is required.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null`, defaults to True
    pub ssl_verify: Option<bool>,
    /// Certificate to verify the target host location. The value should be the x509 leaf certificate encoded in PEM format. Only if ssl_verify is true and this field is provided will be used for SSL validation.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If set will be used for SSL validation.
    pub certificate: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

impl std::fmt::Debug for Connection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Connection")
            .field("hostname", &self.hostname)
            .field("username", &self.username)
            .field("password", &"<redacted>")
            .field("https_port", &self.https_port)
            .field("ssl_verify", &self.ssl_verify)
            .field("certificate", &self.certificate)
            .finish_non_exhaustive()
    }
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Connection {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Connection> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    hostname: ::core::option::Option::None,
                    username: ::core::option::Option::None,
                    password: ::core::option::Option::None,
                    https_port: ::core::option::Option::None,
                    ssl_verify: ::core::option::Option::None,
                    certificate: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Connection>,
        hostname: ::core::option::Option<String>,
        username: ::core::option::Option<String>,
        password: ::core::option::Option<String>,
        https_port: ::core::option::Option<::core::option::Option<i64>>,
        ssl_verify: ::core::option::Option<::core::option::Option<bool>>,
        certificate: ::core::option::Option<::core::option::Option<String>>,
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
                "hostname" if self.hostname.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.hostname),
                    )
                }
                "hostname" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "https_port" if self.https_port.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.https_port),
                    )
                }
                "https_port" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "ssl_verify" if self.ssl_verify.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.ssl_verify),
                    )
                }
                "ssl_verify" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "certificate" if self.certificate.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.certificate),
                    )
                }
                "certificate" => {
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
            *self.midiserde_out = ::core::option::Option::Some(Connection {
                hostname: self.hostname.take().ok_or(::midiserde::protocol::Error)?,
                username: self.username.take().ok_or(::midiserde::protocol::Error)?,
                password: self.password.take().ok_or(::midiserde::protocol::Error)?,
                https_port: self.https_port.take().flatten(),
                ssl_verify: self.ssl_verify.take().flatten(),
                certificate: self.certificate.take().flatten(),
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
            "certificate",
            "hostname",
            "https_port",
            "password",
            "ssl_verify",
            "username",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Connection,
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
                3usize => self.midiserde_data.https_port.is_some(),
                4usize => self.midiserde_data.ssl_verify.is_some(),
                5usize => self.midiserde_data.certificate.is_some(),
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
                        ::std::borrow::Cow::Borrowed("hostname"),
                        &self.midiserde_data.hostname,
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
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .https_port
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("https_port"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .ssl_verify
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("ssl_verify"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .certificate
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("certificate"),
                            midiserde_value8,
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
    impl ::midiserde::Serialize for Connection {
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

impl Connection {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        hostname: impl Into<String>,
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> Self {
        Self {
            hostname: hostname.into(),
            username: username.into(),
            password: password.into(),
            https_port: None,
            ssl_verify: None,
            certificate: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.Lcm.Deployment.Common.Esx schema contains ESX configuration that should be used for deployment.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug)]
pub struct Esx {
    /// The configuration to connect to an ESX/VC.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub connection: crate::api::vcenter::lcm::deployment::common::Connection,
    /// The location of the new version of the vCSA on the desired ESX.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub placement_config: crate::api::vcenter::lcm::deployment::common::EsxPlacementConfig,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Esx {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Esx> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    connection: ::core::option::Option::None,
                    placement_config: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Esx>,
        connection: ::core::option::Option<
            crate::api::vcenter::lcm::deployment::common::Connection,
        >,
        placement_config: ::core::option::Option<
            crate::api::vcenter::lcm::deployment::common::EsxPlacementConfig,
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
                "connection" if self.connection.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.connection),
                    )
                }
                "connection" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "placement_config" if self.placement_config.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.placement_config),
                    )
                }
                "placement_config" => {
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
            *self.midiserde_out = ::core::option::Option::Some(Esx {
                connection: self.connection.take().ok_or(::midiserde::protocol::Error)?,
                placement_config: self
                    .placement_config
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
        const KEYS: &[&::core::primitive::str] = &["connection", "placement_config"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Esx,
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
                        ::std::borrow::Cow::Borrowed("connection"),
                        &self.midiserde_data.connection,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("placement_config"),
                        &self.midiserde_data.placement_config,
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
    impl ::midiserde::Serialize for Esx {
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

impl Esx {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(connection: crate::api::vcenter::lcm::deployment::common::Connection, placement_config: crate::api::vcenter::lcm::deployment::common::EsxPlacementConfig) -> Self {
        Self {
            connection,
            placement_config,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.Lcm.Deployment.Common.EsxPlacementConfig schema contains configuration of ESX placement of the target appliance.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug)]
pub struct EsxPlacementConfig {
    /// The datastore on which to store the files of the appliance. This value has to be either a specific datastore name, or a specific datastore in a datastore cluster. The datastore must be accessible from the ESX host.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub datastore_name: String,
    /// The network of the ESX host to which the new appliance should connect. Omit this parameter if the ESX host has one network.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` and there is only one network configured, it will be used.
    pub network_name: Option<String>,
    /// The path to the resource pool on the ESX host in which the appliance will be deployed.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// Not applicable when not in resource pool
    pub resource_pool_path: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for EsxPlacementConfig {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<EsxPlacementConfig> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    datastore_name: ::core::option::Option::None,
                    network_name: ::core::option::Option::None,
                    resource_pool_path: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<EsxPlacementConfig>,
        datastore_name: ::core::option::Option<String>,
        network_name: ::core::option::Option<::core::option::Option<String>>,
        resource_pool_path: ::core::option::Option<::core::option::Option<String>>,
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
                "datastore_name" if self.datastore_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.datastore_name),
                    )
                }
                "datastore_name" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "network_name" if self.network_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.network_name),
                    )
                }
                "network_name" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "resource_pool_path" if self.resource_pool_path.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.resource_pool_path),
                    )
                }
                "resource_pool_path" => {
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
            *self.midiserde_out = ::core::option::Option::Some(EsxPlacementConfig {
                datastore_name: self
                    .datastore_name
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                network_name: self.network_name.take().flatten(),
                resource_pool_path: self.resource_pool_path.take().flatten(),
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
            "datastore_name",
            "network_name",
            "resource_pool_path",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b EsxPlacementConfig,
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
                1usize => self.midiserde_data.network_name.is_some(),
                2usize => self.midiserde_data.resource_pool_path.is_some(),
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
                        ::std::borrow::Cow::Borrowed("datastore_name"),
                        &self.midiserde_data.datastore_name,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .network_name
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("network_name"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .resource_pool_path
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("resource_pool_path"),
                            midiserde_value4,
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
    impl ::midiserde::Serialize for EsxPlacementConfig {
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

impl EsxPlacementConfig {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(datastore_name: impl Into<String>) -> Self {
        Self {
            datastore_name: datastore_name.into(),
            network_name: None,
            resource_pool_path: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.Lcm.Deployment.Common.Location schema contains configuration of appliance location.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug, Default)]
pub struct Location {
    /// This section describes the ESX host on which to deploy the appliance. Required if you are deploying the appliance directly on an ESX host.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// Mutual exclusive between esx and vcenter
    pub esx: Option<crate::api::vcenter::lcm::deployment::common::Esx>,
    /// This subsection describes the vCenter on which to deploy the appliance.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// Mutual exclusive between esx and vcenter
    pub vcenter: Option<crate::api::vcenter::lcm::deployment::common::VCenter>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Location {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Location> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    esx: ::core::option::Option::None,
                    vcenter: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Location>,
        esx: ::core::option::Option<
            ::core::option::Option<crate::api::vcenter::lcm::deployment::common::Esx>,
        >,
        vcenter: ::core::option::Option<
            ::core::option::Option<crate::api::vcenter::lcm::deployment::common::VCenter>,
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
                "esx" if self.esx.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.esx),
                    )
                }
                "esx" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "vcenter" if self.vcenter.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.vcenter),
                    )
                }
                "vcenter" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(Location {
                esx: self.esx.take().flatten(),
                vcenter: self.vcenter.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["esx", "vcenter"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Location,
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
                0usize => self.midiserde_data.esx.is_some(),
                1usize => self.midiserde_data.vcenter.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value2) = self
                        .midiserde_data
                        .esx
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("esx"),
                            midiserde_value2,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .vcenter
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("vcenter"),
                            midiserde_value3,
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
    impl ::midiserde::Serialize for Location {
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

/// The Vcenter.Lcm.Deployment.Common.Network schema defines the network configuration.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug)]
pub struct Network {
    /// Network IP address family.
    ///
    /// Possible values:
    ///   - `IPV4`: IPv4 Type of IP address.
    ///   - `IPV6`: IPv6 Type of IP address.
    ///
    ///
    /// For more information see: *Vcenter.Lcm.Deployment.Common.Network.IpType*.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` defaults to IPv4
    pub ip_family: Option<crate::api::vcenter::lcm::deployment::common::network::IpType>,
    /// Network mode.
    ///
    /// Possible values:
    ///   - `DHCP`: DHCP mode.
    ///   - `STATIC`: Static IP mode.
    ///
    ///
    /// For more information see: *Vcenter.Lcm.Deployment.Common.Network.NetworkMode*.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub mode: crate::api::vcenter::lcm::deployment::common::network::NetworkMode,
    /// Network IP address. Required for static mode only.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of mode is *Vcenter.Lcm.Deployment.Common.Network.NetworkMode.STATIC*.
    pub ip: Option<String>,
    /// A comma-separated list of IP addresses of DNS servers.Required for static mode only. A JSON array such as ["1.2.3.4", "127.0.0.1"]. The DNS servers must be reachable from the source appliance and only the first two will be used.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of mode is *Vcenter.Lcm.Deployment.Common.Network.NetworkMode.STATIC*.
    pub dns_servers: Option<Vec<String>>,
    /// Network prefix length. Required for static mode only. This is the number of bits set in the subnet mask; for instance, if the subnet mask is 255.255.255.0, there are 24 bits in the binary version of the subnet mask, so the prefix length is 24. If used, the values must be in the inclusive range of 0 to 32 for IPv4 and 0 to 128 for IPv6.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of mode is *Vcenter.Lcm.Deployment.Common.Network.NetworkMode.STATIC*.
    pub prefix: Option<i64>,
    /// Gateway of the network. Required for static mode only.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of mode is *Vcenter.Lcm.Deployment.Common.Network.NetworkMode.STATIC*.
    pub gateway: Option<String>,
    /// Primary network identity. Can be either an IP address or a fully qualified domain name(FQDN).
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// hostname may not be applicable
    pub hostname: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Network {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Network> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    ip_family: ::core::option::Option::None,
                    mode: ::core::option::Option::None,
                    ip: ::core::option::Option::None,
                    dns_servers: ::core::option::Option::None,
                    prefix: ::core::option::Option::None,
                    gateway: ::core::option::Option::None,
                    hostname: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Network>,
        ip_family: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::lcm::deployment::common::network::IpType,
            >,
        >,
        mode: ::core::option::Option<
            crate::api::vcenter::lcm::deployment::common::network::NetworkMode,
        >,
        ip: ::core::option::Option<::core::option::Option<String>>,
        dns_servers: ::core::option::Option<::core::option::Option<Vec<String>>>,
        prefix: ::core::option::Option<::core::option::Option<i64>>,
        gateway: ::core::option::Option<::core::option::Option<String>>,
        hostname: ::core::option::Option<::core::option::Option<String>>,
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
                ("dns_servers", 3usize),
                ("gateway", 5usize),
                ("hostname", 6usize),
                ("ip", 2usize),
                ("ip_family", 0usize),
                ("mode", 1usize),
                ("prefix", 4usize),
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
                "ip_family" if self.ip_family.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.ip_family),
                    )
                }
                "ip_family" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "mode" if self.mode.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.mode),
                    )
                }
                "mode" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "ip" if self.ip.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.ip),
                    )
                }
                "ip" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "dns_servers" if self.dns_servers.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.dns_servers),
                    )
                }
                "dns_servers" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "prefix" if self.prefix.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.prefix),
                    )
                }
                "prefix" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "gateway" if self.gateway.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.gateway),
                    )
                }
                "gateway" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "hostname" if self.hostname.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.hostname),
                    )
                }
                "hostname" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(Network {
                ip_family: self.ip_family.take().flatten(),
                mode: self.mode.take().ok_or(::midiserde::protocol::Error)?,
                ip: self.ip.take().flatten(),
                dns_servers: self.dns_servers.take().flatten(),
                prefix: self.prefix.take().flatten(),
                gateway: self.gateway.take().flatten(),
                hostname: self.hostname.take().flatten(),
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
            "dns_servers",
            "gateway",
            "hostname",
            "ip",
            "ip_family",
            "mode",
            "prefix",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Network,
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
                0usize => self.midiserde_data.ip_family.is_some(),
                1usize => true,
                2usize => self.midiserde_data.ip.is_some(),
                3usize => self.midiserde_data.dns_servers.is_some(),
                4usize => self.midiserde_data.prefix.is_some(),
                5usize => self.midiserde_data.gateway.is_some(),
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
                        .ip_family
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("ip_family"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("mode"),
                        &self.midiserde_data.mode,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .ip
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("ip"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .dns_servers
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("dns_servers"),
                            midiserde_value9,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value10) = self
                        .midiserde_data
                        .prefix
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("prefix"),
                            midiserde_value10,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value11) = self
                        .midiserde_data
                        .gateway
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("gateway"),
                            midiserde_value11,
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
                6usize => self.midiserde_data.hostname.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .hostname
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("hostname"),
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
    impl ::midiserde::Serialize for Network {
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

impl Network {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(mode: crate::api::vcenter::lcm::deployment::common::network::NetworkMode) -> Self {
        Self {
            ip_family: None,
            mode,
            ip: None,
            dns_servers: None,
            prefix: None,
            gateway: None,
            hostname: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.Lcm.Deployment.Common.OvaInfo schema defines the OVA file location info to be used by the lifecycle service.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug)]
pub struct OvaInfo {
    /// The location of the OVA file for installation. It can be web URL or absolute filepath i.e https://server.com/appliance.ova or file://storage/appliance.ova
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub location: String,
    /// A flag to indicate whether SSL verification is required for the ova location.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` defaults to True
    pub ssl_verify: Option<bool>,
    /// Checksum to validate the OVA file.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If set will be used for checksum validation of the ova file on the vCenter.
    pub ova_checksum: Option<String>,
    /// The hash algorithm (HashAlgorithm) used to calculate the checksum.
    ///
    /// Possible values:
    ///   - `SHA256`: Hash algorithm: SHA-256
    ///   - `SHA512`: Hash algorithm: SHA-512
    ///
    ///
    /// For more information see: *Vcenter.Lcm.Deployment.Common.HashAlgorithm*.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If not specified the default checksum algorithm is *Vcenter.Lcm.Deployment.Common.HashAlgorithm.SH_a256*.
    pub ova_checksum_algorithm: Option<crate::api::vcenter::lcm::deployment::common::HashAlgorithm>,
    /// Certificate to verify the SSL OVA location. The value should be the x509 leaf certificate encoded in PEM format. 
    ///    - If ssl_verify is true and this field is omitted. a CA based validation will be used.
    ///    - If ssl_verify is true and this field is provided will be used for SSL validation.
    ///
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If set will be used for SSL validation.
    pub certificate: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for OvaInfo {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<OvaInfo> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    location: ::core::option::Option::None,
                    ssl_verify: ::core::option::Option::None,
                    ova_checksum: ::core::option::Option::None,
                    ova_checksum_algorithm: ::core::option::Option::None,
                    certificate: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<OvaInfo>,
        location: ::core::option::Option<String>,
        ssl_verify: ::core::option::Option<::core::option::Option<bool>>,
        ova_checksum: ::core::option::Option<::core::option::Option<String>>,
        ova_checksum_algorithm: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::lcm::deployment::common::HashAlgorithm,
            >,
        >,
        certificate: ::core::option::Option<::core::option::Option<String>>,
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
                "location" if self.location.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.location),
                    )
                }
                "location" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "ssl_verify" if self.ssl_verify.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.ssl_verify),
                    )
                }
                "ssl_verify" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "ova_checksum" if self.ova_checksum.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.ova_checksum),
                    )
                }
                "ova_checksum" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "ova_checksum_algorithm" if self.ova_checksum_algorithm.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.ova_checksum_algorithm),
                    )
                }
                "ova_checksum_algorithm" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "certificate" if self.certificate.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.certificate),
                    )
                }
                "certificate" => {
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
            *self.midiserde_out = ::core::option::Option::Some(OvaInfo {
                location: self.location.take().ok_or(::midiserde::protocol::Error)?,
                ssl_verify: self.ssl_verify.take().flatten(),
                ova_checksum: self.ova_checksum.take().flatten(),
                ova_checksum_algorithm: self.ova_checksum_algorithm.take().flatten(),
                certificate: self.certificate.take().flatten(),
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
            "certificate",
            "location",
            "ova_checksum",
            "ova_checksum_algorithm",
            "ssl_verify",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b OvaInfo,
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
                1usize => self.midiserde_data.ssl_verify.is_some(),
                2usize => self.midiserde_data.ova_checksum.is_some(),
                3usize => self.midiserde_data.ova_checksum_algorithm.is_some(),
                4usize => self.midiserde_data.certificate.is_some(),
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
                        ::std::borrow::Cow::Borrowed("location"),
                        &self.midiserde_data.location,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .ssl_verify
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("ssl_verify"),
                            midiserde_value5,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .ova_checksum
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("ova_checksum"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .ova_checksum_algorithm
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("ova_checksum_algorithm"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .certificate
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("certificate"),
                            midiserde_value8,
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
    impl ::midiserde::Serialize for OvaInfo {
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

impl OvaInfo {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(location: impl Into<String>) -> Self {
        Self {
            location: location.into(),
            ssl_verify: None,
            ova_checksum: None,
            ova_checksum_algorithm: None,
            certificate: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.Lcm.Deployment.Common.ResourceAllocationInfo schema contains resource allocation information for a VM.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug)]
pub struct ResourceAllocationInfo {
    /// Amount of resource that is guaranteed available to the virtual machine. Reserved resources are not wasted if they are not used. If the utilization is less than the reservation, the resources can be utilized by other running virtual machines. Units are MB for memory, and MHz for CPU.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub reservation: i64,
    /// Possible values:
    ///   - `ON_DEPLOYMENT`: On deployment of a new VM allocate the resource.
    ///   - `ON_SUCCESSFUL_UPGRADE`: On successful upgrade of the VC allocate the resource to the VM deployed as part of the upgrade.
    ///
    ///
    /// For more information see: *Vcenter.Lcm.Deployment.Common.AllocateResource*.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` will allocate resource at VM deployment.
    pub allocate: Option<crate::api::vcenter::lcm::deployment::common::AllocateResource>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ResourceAllocationInfo {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ResourceAllocationInfo> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    reservation: ::core::option::Option::None,
                    allocate: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ResourceAllocationInfo>,
        reservation: ::core::option::Option<i64>,
        allocate: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::lcm::deployment::common::AllocateResource,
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
                "reservation" if self.reservation.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.reservation),
                    )
                }
                "reservation" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "allocate" if self.allocate.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.allocate),
                    )
                }
                "allocate" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(ResourceAllocationInfo {
                reservation: self
                    .reservation
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                allocate: self.allocate.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["allocate", "reservation"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ResourceAllocationInfo,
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
                1usize => self.midiserde_data.allocate.is_some(),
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
                        ::std::borrow::Cow::Borrowed("reservation"),
                        &self.midiserde_data.reservation,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value2) = self
                        .midiserde_data
                        .allocate
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("allocate"),
                            midiserde_value2,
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
    impl ::midiserde::Serialize for ResourceAllocationInfo {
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

impl ResourceAllocationInfo {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(reservation: i64) -> Self {
        Self {
            reservation,
            allocate: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.Lcm.Deployment.Common.StoragePolicySpec schema contains information about the storage policy to be associated with a virtual machine object.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug)]
pub struct StoragePolicySpec {
    /// Identifier of the storage policy which should be associated with the virtual machine.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.StoragePolicy`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.StoragePolicy`.
    pub policy: String,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for StoragePolicySpec {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<StoragePolicySpec> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    policy: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<StoragePolicySpec>,
        policy: ::core::option::Option<String>,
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
                "policy" if self.policy.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.policy),
                    )
                }
                "policy" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(StoragePolicySpec {
                policy: self.policy.take().ok_or(::midiserde::protocol::Error)?,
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
        const KEYS: &[&::core::primitive::str] = &["policy"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b StoragePolicySpec,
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
            ::core::matches!(midiserde_index, 0usize)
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
                        ::std::borrow::Cow::Borrowed("policy"),
                        &self.midiserde_data.policy,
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
                if midiserde_index >= 1usize {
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
    impl ::midiserde::Serialize for StoragePolicySpec {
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

impl StoragePolicySpec {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(policy: impl Into<String>) -> Self {
        Self {
            policy: policy.into(),
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.Lcm.Deployment.Common.VCenter schema contains VC configuration that should be used for deployment.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug)]
pub struct VCenter {
    /// The configuration to connect to a VCenter.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` the target appliance will be deployed on the location specified in *Vcenter.Lcm.Deployment.Common.VCenter.placement_config* on the current vCenter.
    pub connection: Option<crate::api::vcenter::lcm::deployment::common::Connection>,
    /// The location of the new version of the vCSA on the desired vCenter. 
    ///
    ///  All names are case-sensitive. you can install the appliance to one of the following destinations: 1. A resource pool in a cluster, use 'cluster_path'. 2. A specific ESX host in a cluster, use 'host_path'. 3. A resource pool in a specific ESX host being managed by the current vCenter, use 'resource_pool_path'. 4. To install a new appliance to a specific ESX host in a cluster, provide the 'host_path' key, and the 'datastore_name', e.g. 'host_path': '/MyDataCenter/host/MyCluster/10.20.30.40', 'datastore_name': 'Your Datastore'. 5. To install a new appliance to a specific resource pool, provide the 'resource_pool_path', and the 'datastore_name', e.g. 'resource_pool_path': '/Your Datacenter Folder/Your Datacenter/host/Your Cluster/Resources/Your Resource Pool', 'datastore_name': 'Your Datastore'. 6. To place a new appliance to a virtual machine Folder, provide the 'vm_folder_path', e.g. vm_folder_path': 'VM Folder 0/VM Folder1'.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub placement_config: crate::api::vcenter::lcm::deployment::common::VcPlacementConfig,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for VCenter {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<VCenter> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    connection: ::core::option::Option::None,
                    placement_config: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<VCenter>,
        connection: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::lcm::deployment::common::Connection,
            >,
        >,
        placement_config: ::core::option::Option<
            crate::api::vcenter::lcm::deployment::common::VcPlacementConfig,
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
                "connection" if self.connection.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.connection),
                    )
                }
                "connection" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "placement_config" if self.placement_config.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.placement_config),
                    )
                }
                "placement_config" => {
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
            *self.midiserde_out = ::core::option::Option::Some(VCenter {
                connection: self.connection.take().flatten(),
                placement_config: self
                    .placement_config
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
        const KEYS: &[&::core::primitive::str] = &["connection", "placement_config"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b VCenter,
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
                0usize => self.midiserde_data.connection.is_some(),
                1usize => true,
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
                    if let ::core::option::Option::Some(ref midiserde_value2) = self
                        .midiserde_data
                        .connection
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("connection"),
                            midiserde_value2,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("placement_config"),
                        &self.midiserde_data.placement_config,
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
    impl ::midiserde::Serialize for VCenter {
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

impl VCenter {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(placement_config: crate::api::vcenter::lcm::deployment::common::VcPlacementConfig) -> Self {
        Self {
            connection: None,
            placement_config,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Vcenter.Lcm.Deployment.Common.VcPlacementConfig schema contains configuration of VC placement of the target appliance.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug, Default)]
pub struct VcPlacementConfig {
    /// Absolute path of the VM folder. VM folder must be visible by the Data Center of the compute resourceFormat:/{dc}/{vm_folder1}/{vm_folder2}e.g.:'/DCenter/VM Folder 0/VM Folder1'.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` the default VM folder of the Datacenter will be used.
    pub vm_folder_path: Option<String>,
    /// Absolute path to resource pool. Format: /{datacenter folder}/{datacenter name}/host/{host name}/{cluster_name}/Resources/{resource pool}. e.g: Your Datacenter Folder/Your Datacenter/host/Your Cluster/Resources/Your Resource Pool
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// Mutually exclusive between resource_pool_path, cluster_path, and host_path
    pub resource_pool_path: Option<String>,
    /// Absolute path to the cluster. Format: /{datacenter folder}/{datacenter name}/host/{cluster_name}. e.g: /Your Datacenter Folder/Your Datacenter/host/Your Cluster
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// Mutually exclusive between resource_pool_path, cluster_path, and host_path
    pub cluster_path: Option<String>,
    /// Absolute path of the ESX host (FQDN/IP) in the vCenter inventory tree.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// Mutually exclusive between resource_pool_path, cluster_path, and host_path
    pub host_path: Option<String>,
    /// The datastore on which to store the files of the appliance. This value has to be either a specific datastore name, or a specific datastore in a datastore cluster. The datastore must have the space defined as appliance storage size.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// Mutually exclusive between datastore_name and datastore_cluster_name
    pub datastore_name: Option<String>,
    /// The datastore cluster on which to store the files of the appliance. The datastore cluster must have the space defined as appliance storage size.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// Mutually exclusive between datastore_name and datastore_cluster_name
    pub datastore_cluster_name: Option<String>,
    /// Name of the network. e.g. VM Network
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` the target appliance will be deployed on the same network as current vCenter. If current vCenter is not self managed and source container is not specified, upgrade initialization will fail.
    pub network_name: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for VcPlacementConfig {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<VcPlacementConfig> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    vm_folder_path: ::core::option::Option::None,
                    resource_pool_path: ::core::option::Option::None,
                    cluster_path: ::core::option::Option::None,
                    host_path: ::core::option::Option::None,
                    datastore_name: ::core::option::Option::None,
                    datastore_cluster_name: ::core::option::Option::None,
                    network_name: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<VcPlacementConfig>,
        vm_folder_path: ::core::option::Option<::core::option::Option<String>>,
        resource_pool_path: ::core::option::Option<::core::option::Option<String>>,
        cluster_path: ::core::option::Option<::core::option::Option<String>>,
        host_path: ::core::option::Option<::core::option::Option<String>>,
        datastore_name: ::core::option::Option<::core::option::Option<String>>,
        datastore_cluster_name: ::core::option::Option<::core::option::Option<String>>,
        network_name: ::core::option::Option<::core::option::Option<String>>,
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
                ("cluster_path", 2usize),
                ("datastore_cluster_name", 5usize),
                ("datastore_name", 4usize),
                ("host_path", 3usize),
                ("network_name", 6usize),
                ("resource_pool_path", 1usize),
                ("vm_folder_path", 0usize),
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
                "vm_folder_path" if self.vm_folder_path.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.vm_folder_path),
                    )
                }
                "vm_folder_path" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "resource_pool_path" if self.resource_pool_path.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.resource_pool_path),
                    )
                }
                "resource_pool_path" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "cluster_path" if self.cluster_path.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cluster_path),
                    )
                }
                "cluster_path" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "host_path" if self.host_path.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host_path),
                    )
                }
                "host_path" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "datastore_name" if self.datastore_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.datastore_name),
                    )
                }
                "datastore_name" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "datastore_cluster_name" if self.datastore_cluster_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.datastore_cluster_name),
                    )
                }
                "datastore_cluster_name" => {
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
                "network_name" if self.network_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.network_name),
                    )
                }
                "network_name" => {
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
            *self.midiserde_out = ::core::option::Option::Some(VcPlacementConfig {
                vm_folder_path: self.vm_folder_path.take().flatten(),
                resource_pool_path: self.resource_pool_path.take().flatten(),
                cluster_path: self.cluster_path.take().flatten(),
                host_path: self.host_path.take().flatten(),
                datastore_name: self.datastore_name.take().flatten(),
                datastore_cluster_name: self.datastore_cluster_name.take().flatten(),
                network_name: self.network_name.take().flatten(),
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
            "cluster_path",
            "datastore_cluster_name",
            "datastore_name",
            "host_path",
            "network_name",
            "resource_pool_path",
            "vm_folder_path",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b VcPlacementConfig,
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
                0usize => self.midiserde_data.vm_folder_path.is_some(),
                1usize => self.midiserde_data.resource_pool_path.is_some(),
                2usize => self.midiserde_data.cluster_path.is_some(),
                3usize => self.midiserde_data.host_path.is_some(),
                4usize => self.midiserde_data.datastore_name.is_some(),
                5usize => self.midiserde_data.datastore_cluster_name.is_some(),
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
                        .vm_folder_path
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("vm_folder_path"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .resource_pool_path
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("resource_pool_path"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .cluster_path
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("cluster_path"),
                            midiserde_value9,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value10) = self
                        .midiserde_data
                        .host_path
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("host_path"),
                            midiserde_value10,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value11) = self
                        .midiserde_data
                        .datastore_name
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("datastore_name"),
                            midiserde_value11,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .datastore_cluster_name
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("datastore_cluster_name"),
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
                6usize => self.midiserde_data.network_name.is_some(),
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
                        .network_name
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("network_name"),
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
    impl ::midiserde::Serialize for VcPlacementConfig {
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

