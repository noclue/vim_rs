// Auto-generated data structures

/// The Appliance.Update.Pending.Info schema contains the extended information about the update
///
/// This schema was added in __vSphere API 6.7__.
#[derive(Debug)]
pub struct Info {
    /// Name of the update.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub name: String,
    /// List of the 1. issues addressed since previous/current version 2. new features/improvements
    ///
    /// This property was added in __vSphere API 6.7__.
    pub contents: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// List of the services that will be stopped and restarted during the update installation.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub services_will_be_stopped: Vec<crate::api::appliance::update::ServiceInfo>,
    /// Rough estimate of time to install the update (minutes).
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// estimatedTimeToInstall If missing or `null` N/A
    pub estimated_time_to_install: Option<i64>,
    /// Flag indicating if there is an impact to workload management. False: The following Workload Management API-Driven Operations are fully operational and will not be disrupted by this update. VM workload provisioning, VM CRUD Operations Kubernetes workload provisioning, Kubernetes CRUD Operations Compute and Storage Scaling Continuous log collection and forwarding to Ops for monitoring True: Workload management will be disrupted for a given downtime.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// workloadManagementImpact If missing or `null` the patch is not a quick patch
    pub workload_management_impact: Option<bool>,
    /// List of EULAs. This list has multiple entries and can be dynamic based on what we are actually installing.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub eulas: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Is the update staged
    ///
    /// This property was added in __vSphere API 6.7__.
    pub staged: bool,
    /// URL for the knowledge base article describing this update.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub knowledge_base: String,
    /// Description of the update. The short information what this update is. E.g. "Update2 for vCenter Server Appliance 6.5"
    ///
    /// This property was added in __vSphere API 6.7__.
    pub description: crate::api::vapi::std::LocalizableMessage,
    /// Update priority
    ///
    /// Possible values:
    ///   - `HIGH`: Install ASAP
    ///   - `MEDIUM`: Install at the earliest convenience
    ///   - `LOW`: Install at your discretion
    ///
    ///
    /// For more information see: *Appliance.Update.CommonInfo.Priority*.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub priority: crate::api::appliance::update::common_info::Priority,
    /// Update severity
    ///
    /// Possible values:
    ///   - `CRITICAL`: Vulnerabilities that can be exploited by an unauthenticated attacker from the Internet or those that break the guest/host Operating System isolation. The exploitation results in the complete compromise of confidentiality, integrity, and availability of user data and/or processing resources without user interaction. Exploitation could be leveraged to propagate an Internet worm or execute arbitrary code between Virtual Machines and/or the Host Operating System.
    ///   - `IMPORTANT`: Vulnerabilities that are not rated critical but whose exploitation results in the complete compromise of confidentiality and/or integrity of user data and/or processing resources through user assistance or by authenticated attackers. This rating also applies to those vulnerabilities which could lead to the complete compromise of availability when exploitation is by a remote unauthenticated attacker from the Internet or through a breach of virtual machine isolation.
    ///   - `MODERATE`: Vulnerabilities where the ability to exploit is mitigated to a significant degree by configuration or difficulty of exploitation, but in certain deployment scenarios could still lead to the compromise of confidentiality, integrity, or availability of user data and/or processing resources.
    ///   - `LOW`: All other issues that have a security impact. Vulnerabilities where exploitation is believed to be extremely difficult, or where successful exploitation would have minimal impact
    ///
    ///
    /// For more information see: *Appliance.Update.CommonInfo.Severity*.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub severity: crate::api::appliance::update::common_info::Severity,
    /// Update category
    ///
    /// Possible values:
    ///   - `SECURITY`: Fixes vulnerabilities, doesn't change functionality
    ///   - `FIX`: Fixes bugs/vulnerabilities, doesn't change functionality
    ///   - `UPDATE`: Changes product functionality
    ///   - `UPGRADE`: Introduces new features, significantly changes product functionality
    ///
    ///
    /// For more information see: *Appliance.Update.CommonInfo.Category*.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub update_type: crate::api::appliance::update::common_info::Category,
    /// Update release date.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub release_date: String,
    /// Flag indicating whether the incoming patch is a quick patch. If field is not set, the patch is not a quick patch
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    pub quick_patch: Option<bool>,
    /// Flag indicating whether reboot is required after update.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub reboot_required: bool,
    /// Download Size of update in Megabytes.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub size: i64,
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
                    contents: ::core::option::Option::None,
                    services_will_be_stopped: ::core::option::Option::None,
                    estimated_time_to_install: ::core::option::Option::None,
                    workload_management_impact: ::core::option::Option::None,
                    eulas: ::core::option::Option::None,
                    staged: ::core::option::Option::None,
                    knowledge_base: ::core::option::Option::None,
                    description: ::core::option::Option::None,
                    priority: ::core::option::Option::None,
                    severity: ::core::option::Option::None,
                    update_type: ::core::option::Option::None,
                    release_date: ::core::option::Option::None,
                    quick_patch: ::core::option::Option::None,
                    reboot_required: ::core::option::Option::None,
                    size: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Info>,
        name: ::core::option::Option<String>,
        contents: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        services_will_be_stopped: ::core::option::Option<
            Vec<crate::api::appliance::update::ServiceInfo>,
        >,
        estimated_time_to_install: ::core::option::Option<::core::option::Option<i64>>,
        workload_management_impact: ::core::option::Option<::core::option::Option<bool>>,
        eulas: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        staged: ::core::option::Option<bool>,
        knowledge_base: ::core::option::Option<String>,
        description: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        priority: ::core::option::Option<
            crate::api::appliance::update::common_info::Priority,
        >,
        severity: ::core::option::Option<
            crate::api::appliance::update::common_info::Severity,
        >,
        update_type: ::core::option::Option<
            crate::api::appliance::update::common_info::Category,
        >,
        release_date: ::core::option::Option<String>,
        quick_patch: ::core::option::Option<::core::option::Option<bool>>,
        reboot_required: ::core::option::Option<bool>,
        size: ::core::option::Option<i64>,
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
                ("contents", 1usize),
                ("description", 8usize),
                ("estimated_time_to_install", 3usize),
                ("eulas", 5usize),
                ("knowledge_base", 7usize),
                ("name", 0usize),
                ("priority", 9usize),
                ("quick_patch", 13usize),
                ("reboot_required", 14usize),
                ("release_date", 12usize),
                ("services_will_be_stopped", 2usize),
                ("severity", 10usize),
                ("size", 15usize),
                ("staged", 6usize),
                ("update_type", 11usize),
                ("workload_management_impact", 4usize),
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
                "contents" if self.contents.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.contents),
                    )
                }
                "contents" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "services_will_be_stopped" if self.services_will_be_stopped.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.services_will_be_stopped,
                        ),
                    )
                }
                "services_will_be_stopped" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "estimated_time_to_install" if self
                    .estimated_time_to_install
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.estimated_time_to_install,
                        ),
                    )
                }
                "estimated_time_to_install" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "workload_management_impact" if self
                    .workload_management_impact
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.workload_management_impact,
                        ),
                    )
                }
                "workload_management_impact" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "eulas" if self.eulas.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.eulas),
                    )
                }
                "eulas" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "staged" if self.staged.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.staged),
                    )
                }
                "staged" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "knowledge_base" if self.knowledge_base.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.knowledge_base),
                    )
                }
                "knowledge_base" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "description" if self.description.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.description),
                    )
                }
                "description" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "priority" if self.priority.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.priority),
                    )
                }
                "priority" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "severity" if self.severity.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.severity),
                    )
                }
                "severity" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "update_type" if self.update_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.update_type),
                    )
                }
                "update_type" => {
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
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "release_date" if self.release_date.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.release_date),
                    )
                }
                "release_date" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "quick_patch" if self.quick_patch.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.quick_patch),
                    )
                }
                "quick_patch" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "reboot_required" if self.reboot_required.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.reboot_required),
                    )
                }
                "reboot_required" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "size" if self.size.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.size),
                    )
                }
                "size" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
        fn midiserde_keys4(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key1: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 12usize {
                self.midiserde_keys2(midiserde_key1)
            } else {
                self.midiserde_keys3(midiserde_key1)
            }
        }
        fn midiserde_keys5(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key2: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 6usize {
                self.midiserde_keys1(midiserde_key2)
            } else {
                self.midiserde_keys4(midiserde_slot4, midiserde_key2)
            }
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match Self::midiserde_slot3(midiserde_key) {
                ::core::option::Option::Some(ref midiserde_slot4) => {
                    self.midiserde_keys5(*midiserde_slot4, midiserde_key)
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
                contents: self.contents.take().ok_or(::midiserde::protocol::Error)?,
                services_will_be_stopped: self
                    .services_will_be_stopped
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                estimated_time_to_install: self
                    .estimated_time_to_install
                    .take()
                    .flatten(),
                workload_management_impact: self
                    .workload_management_impact
                    .take()
                    .flatten(),
                eulas: self.eulas.take().ok_or(::midiserde::protocol::Error)?,
                staged: self.staged.take().ok_or(::midiserde::protocol::Error)?,
                knowledge_base: self
                    .knowledge_base
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                description: self
                    .description
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                priority: self.priority.take().ok_or(::midiserde::protocol::Error)?,
                severity: self.severity.take().ok_or(::midiserde::protocol::Error)?,
                update_type: self
                    .update_type
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                release_date: self
                    .release_date
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                quick_patch: self.quick_patch.take().flatten(),
                reboot_required: self
                    .reboot_required
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                size: self.size.take().ok_or(::midiserde::protocol::Error)?,
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key3: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "contents",
            "description",
            "estimated_time_to_install",
            "eulas",
            "knowledge_base",
            "name",
            "priority",
            "quick_patch",
            "reboot_required",
            "release_date",
            "services_will_be_stopped",
            "severity",
            "size",
            "staged",
            "update_type",
            "workload_management_impact",
        ];
        KEYS.binary_search(&midiserde_key3).is_ok()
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
                3usize => self.midiserde_data.estimated_time_to_install.is_some(),
                4usize => self.midiserde_data.workload_management_impact.is_some(),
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
                        ::std::borrow::Cow::Borrowed("contents"),
                        &self.midiserde_data.contents,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("services_will_be_stopped"),
                        &self.midiserde_data.services_will_be_stopped,
                    ))
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value16) = self
                        .midiserde_data
                        .estimated_time_to_install
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("estimated_time_to_install"),
                            midiserde_value16,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value17) = self
                        .midiserde_data
                        .workload_management_impact
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("workload_management_impact"),
                            midiserde_value17,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("eulas"),
                        &self.midiserde_data.eulas,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            ::core::matches!(midiserde_index, 6usize..= 11usize)
        }
        fn midiserde_steps2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                6usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("staged"),
                        &self.midiserde_data.staged,
                    ))
                }
                7usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("knowledge_base"),
                        &self.midiserde_data.knowledge_base,
                    ))
                }
                8usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("description"),
                        &self.midiserde_data.description,
                    ))
                }
                9usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("priority"),
                        &self.midiserde_data.priority,
                    ))
                }
                10usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("severity"),
                        &self.midiserde_data.severity,
                    ))
                }
                11usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("update_type"),
                        &self.midiserde_data.update_type,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready3(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                12usize => true,
                13usize => self.midiserde_data.quick_patch.is_some(),
                14usize => true,
                15usize => true,
                _ => false,
            }
        }
        fn midiserde_steps3(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                12usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("release_date"),
                        &self.midiserde_data.release_date,
                    ))
                }
                13usize => {
                    if let ::core::option::Option::Some(ref midiserde_value18) = self
                        .midiserde_data
                        .quick_patch
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("quick_patch"),
                            midiserde_value18,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                14usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("reboot_required"),
                        &self.midiserde_data.reboot_required,
                    ))
                }
                15usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("size"),
                        &self.midiserde_data.size,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready4(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 12usize {
                self.midiserde_ready2(midiserde_index)
            } else {
                self.midiserde_ready3(midiserde_index)
            }
        }
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 6usize {
                self.midiserde_ready1(midiserde_index)
            } else {
                self.midiserde_ready4(midiserde_index)
            }
        }
        fn midiserde_steps4(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 12usize {
                self.midiserde_steps2(midiserde_index)
            } else {
                self.midiserde_steps3(midiserde_index)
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
                self.midiserde_steps4(midiserde_index)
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
                if midiserde_index >= 16usize {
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
        name: impl Into<String>,
        contents: Vec<crate::api::vapi::std::LocalizableMessage>,
        services_will_be_stopped: Vec<crate::api::appliance::update::ServiceInfo>,
        eulas: Vec<crate::api::vapi::std::LocalizableMessage>,
        staged: bool,
        knowledge_base: impl Into<String>,
        description: crate::api::vapi::std::LocalizableMessage,
        priority: crate::api::appliance::update::common_info::Priority,
        severity: crate::api::appliance::update::common_info::Severity,
        update_type: crate::api::appliance::update::common_info::Category,
        release_date: impl Into<String>,
        reboot_required: bool,
        size: i64,
    ) -> Self {
        Self {
            name: name.into(),
            contents,
            services_will_be_stopped,
            estimated_time_to_install: None,
            workload_management_impact: None,
            eulas,
            staged,
            knowledge_base: knowledge_base.into(),
            description,
            priority,
            severity,
            update_type,
            release_date: release_date.into(),
            quick_patch: None,
            reboot_required,
            size,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Appliance.Update.Pending.PrecheckResult schema contains estimates of how long it will take install and rollback an update as well as a list of possible warnings and problems with installing the update.
///
/// This schema was added in __vSphere API 6.7__.
#[derive(Debug)]
pub struct PrecheckResult {
    /// Time when this precheck was run
    ///
    /// This property was added in __vSphere API 6.7__.
    pub check_time: String,
    /// Rough estimate of time to install the update (minutes).
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// estimatedTimeToInstall If missing or `null` N/A
    pub estimated_time_to_install: Option<i64>,
    /// Rough estimate of time to rollback the update (minutes).
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// estimatedTimeToRollback If missing or `null` N/A
    pub estimated_time_to_rollback: Option<i64>,
    /// Is reboot required to install the update.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub reboot_required: bool,
    /// Lists of the issues and warnings
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// issues If missing or `null` N/A
    pub issues: Option<crate::api::appliance::Notifications>,
    /// List of questions that must be answered to install the update.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub questions: Vec<crate::api::appliance::update::pending::Question>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for PrecheckResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<PrecheckResult> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    check_time: ::core::option::Option::None,
                    estimated_time_to_install: ::core::option::Option::None,
                    estimated_time_to_rollback: ::core::option::Option::None,
                    reboot_required: ::core::option::Option::None,
                    issues: ::core::option::Option::None,
                    questions: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<PrecheckResult>,
        check_time: ::core::option::Option<String>,
        estimated_time_to_install: ::core::option::Option<::core::option::Option<i64>>,
        estimated_time_to_rollback: ::core::option::Option<::core::option::Option<i64>>,
        reboot_required: ::core::option::Option<bool>,
        issues: ::core::option::Option<
            ::core::option::Option<crate::api::appliance::Notifications>,
        >,
        questions: ::core::option::Option<
            Vec<crate::api::appliance::update::pending::Question>,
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
                "check_time" if self.check_time.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.check_time),
                    )
                }
                "check_time" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "estimated_time_to_install" if self
                    .estimated_time_to_install
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.estimated_time_to_install,
                        ),
                    )
                }
                "estimated_time_to_install" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "estimated_time_to_rollback" if self
                    .estimated_time_to_rollback
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.estimated_time_to_rollback,
                        ),
                    )
                }
                "estimated_time_to_rollback" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "reboot_required" if self.reboot_required.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.reboot_required),
                    )
                }
                "reboot_required" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "issues" if self.issues.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.issues),
                    )
                }
                "issues" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "questions" if self.questions.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.questions),
                    )
                }
                "questions" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(PrecheckResult {
                check_time: self.check_time.take().ok_or(::midiserde::protocol::Error)?,
                estimated_time_to_install: self
                    .estimated_time_to_install
                    .take()
                    .flatten(),
                estimated_time_to_rollback: self
                    .estimated_time_to_rollback
                    .take()
                    .flatten(),
                reboot_required: self
                    .reboot_required
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                issues: self.issues.take().flatten(),
                questions: self.questions.take().ok_or(::midiserde::protocol::Error)?,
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
            "check_time",
            "estimated_time_to_install",
            "estimated_time_to_rollback",
            "issues",
            "questions",
            "reboot_required",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b PrecheckResult,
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
                1usize => self.midiserde_data.estimated_time_to_install.is_some(),
                2usize => self.midiserde_data.estimated_time_to_rollback.is_some(),
                3usize => true,
                4usize => self.midiserde_data.issues.is_some(),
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
                        ::std::borrow::Cow::Borrowed("check_time"),
                        &self.midiserde_data.check_time,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .estimated_time_to_install
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("estimated_time_to_install"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .estimated_time_to_rollback
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("estimated_time_to_rollback"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("reboot_required"),
                        &self.midiserde_data.reboot_required,
                    ))
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .issues
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("issues"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("questions"),
                        &self.midiserde_data.questions,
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
    impl ::midiserde::Serialize for PrecheckResult {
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

impl PrecheckResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        check_time: impl Into<String>,
        reboot_required: bool,
        questions: Vec<crate::api::appliance::update::pending::Question>,
    ) -> Self {
        Self {
            check_time: check_time.into(),
            estimated_time_to_install: None,
            estimated_time_to_rollback: None,
            reboot_required,
            issues: None,
            questions,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Appliance.Update.Pending.Question schema describes a item of information that must be provided by the user in order to install the update.
///
/// This schema was added in __vSphere API 6.7__.
#[derive(Debug)]
pub struct Question {
    /// ID of the data item
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.applicance.update.pending.dataitem`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.applicance.update.pending.dataitem`.
    pub data_item: String,
    /// Label for the item to be used in GUI/CLI
    ///
    /// This property was added in __vSphere API 6.7__.
    pub text: crate::api::vapi::std::LocalizableMessage,
    /// Description of the item
    ///
    /// This property was added in __vSphere API 6.7__.
    pub description: crate::api::vapi::std::LocalizableMessage,
    /// How this field shoudl be represented in GUI or CLI
    ///
    /// Possible values:
    ///   - `PLAIN_TEXT`: plain text answer
    ///   - `BOOLEAN`: Yes/No,On/Off,Checkbox answer
    ///   - `PASSWORD`: Password (masked) answer
    ///
    ///
    /// For more information see: *Appliance.Update.Pending.Question.InputType*.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub r#type: crate::api::appliance::update::pending::question::InputType,
    /// List of allowed values
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// allowedValues If missing or `null` any value is valid.
    pub allowed_values: Option<Vec<String>>,
    /// Regexp to validate the input
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// regexp If missing or `null` no validation will be performed.
    pub regexp: Option<String>,
    /// Default answer
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// defaultAnswer If missing or `null` then there is no default answer, so an explicit answer must be provided
    pub default_answer: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Question {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Question> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    data_item: ::core::option::Option::None,
                    text: ::core::option::Option::None,
                    description: ::core::option::Option::None,
                    r#type: ::core::option::Option::None,
                    allowed_values: ::core::option::Option::None,
                    regexp: ::core::option::Option::None,
                    default_answer: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Question>,
        data_item: ::core::option::Option<String>,
        text: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        description: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        r#type: ::core::option::Option<
            crate::api::appliance::update::pending::question::InputType,
        >,
        allowed_values: ::core::option::Option<::core::option::Option<Vec<String>>>,
        regexp: ::core::option::Option<::core::option::Option<String>>,
        default_answer: ::core::option::Option<::core::option::Option<String>>,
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
                ("allowed_values", 4usize),
                ("data_item", 0usize),
                ("default_answer", 6usize),
                ("description", 2usize),
                ("regexp", 5usize),
                ("text", 1usize),
                ("type", 3usize),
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
                "data_item" if self.data_item.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.data_item),
                    )
                }
                "data_item" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "text" if self.text.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.text),
                    )
                }
                "text" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "description" if self.description.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.description),
                    )
                }
                "description" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "type" if self.r#type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.r#type),
                    )
                }
                "type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "allowed_values" if self.allowed_values.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.allowed_values),
                    )
                }
                "allowed_values" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "regexp" if self.regexp.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.regexp),
                    )
                }
                "regexp" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "default_answer" if self.default_answer.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.default_answer),
                    )
                }
                "default_answer" => {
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
            *self.midiserde_out = ::core::option::Option::Some(Question {
                data_item: self.data_item.take().ok_or(::midiserde::protocol::Error)?,
                text: self.text.take().ok_or(::midiserde::protocol::Error)?,
                description: self
                    .description
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                r#type: self.r#type.take().ok_or(::midiserde::protocol::Error)?,
                allowed_values: self.allowed_values.take().flatten(),
                regexp: self.regexp.take().flatten(),
                default_answer: self.default_answer.take().flatten(),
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
            "allowed_values",
            "data_item",
            "default_answer",
            "description",
            "regexp",
            "text",
            "type",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Question,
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
                4usize => self.midiserde_data.allowed_values.is_some(),
                5usize => self.midiserde_data.regexp.is_some(),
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
                        ::std::borrow::Cow::Borrowed("data_item"),
                        &self.midiserde_data.data_item,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("text"),
                        &self.midiserde_data.text,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("description"),
                        &self.midiserde_data.description,
                    ))
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("type"),
                        &self.midiserde_data.r#type,
                    ))
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .allowed_values
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("allowed_values"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .regexp
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("regexp"),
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
                6usize => self.midiserde_data.default_answer.is_some(),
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
                        .default_answer
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("default_answer"),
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
    impl ::midiserde::Serialize for Question {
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

impl Question {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        data_item: impl Into<String>,
        text: crate::api::vapi::std::LocalizableMessage,
        description: crate::api::vapi::std::LocalizableMessage,
        r#type: crate::api::appliance::update::pending::question::InputType,
    ) -> Self {
        Self {
            data_item: data_item.into(),
            text,
            description,
            r#type,
            allowed_values: None,
            regexp: None,
            default_answer: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Appliance.Update.Pending.UpgradeableComponent schema describes component update information
///
/// This schema was added in __vSphere API 8.0.0.1__.
#[derive(Debug)]
pub struct UpgradeableComponent {
    /// Name of the upgradeable component. Component is a service or a group of services providing asynchronous lifecycle
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub component: String,
    /// List of services affected as part of the update.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub affected_services: Vec<String>,
    /// Version in form of X.Y.Z.P. e.g. 6.5.1.5400
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.appliance.update.pending`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.appliance.update.pending`.
    pub version: String,
    /// Name of the update.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub name: String,
    /// Description of the update. The short information what this update is. E.g. "Update2 for vCenter Server Appliance 6.5"
    ///
    /// This property was added in __vSphere API 6.7__.
    pub description: crate::api::vapi::std::LocalizableMessage,
    /// Update priority
    ///
    /// Possible values:
    ///   - `HIGH`: Install ASAP
    ///   - `MEDIUM`: Install at the earliest convenience
    ///   - `LOW`: Install at your discretion
    ///
    ///
    /// For more information see: *Appliance.Update.CommonInfo.Priority*.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub priority: crate::api::appliance::update::common_info::Priority,
    /// Update severity
    ///
    /// Possible values:
    ///   - `CRITICAL`: Vulnerabilities that can be exploited by an unauthenticated attacker from the Internet or those that break the guest/host Operating System isolation. The exploitation results in the complete compromise of confidentiality, integrity, and availability of user data and/or processing resources without user interaction. Exploitation could be leveraged to propagate an Internet worm or execute arbitrary code between Virtual Machines and/or the Host Operating System.
    ///   - `IMPORTANT`: Vulnerabilities that are not rated critical but whose exploitation results in the complete compromise of confidentiality and/or integrity of user data and/or processing resources through user assistance or by authenticated attackers. This rating also applies to those vulnerabilities which could lead to the complete compromise of availability when exploitation is by a remote unauthenticated attacker from the Internet or through a breach of virtual machine isolation.
    ///   - `MODERATE`: Vulnerabilities where the ability to exploit is mitigated to a significant degree by configuration or difficulty of exploitation, but in certain deployment scenarios could still lead to the compromise of confidentiality, integrity, or availability of user data and/or processing resources.
    ///   - `LOW`: All other issues that have a security impact. Vulnerabilities where exploitation is believed to be extremely difficult, or where successful exploitation would have minimal impact
    ///
    ///
    /// For more information see: *Appliance.Update.CommonInfo.Severity*.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub severity: crate::api::appliance::update::common_info::Severity,
    /// Update category
    ///
    /// Possible values:
    ///   - `SECURITY`: Fixes vulnerabilities, doesn't change functionality
    ///   - `FIX`: Fixes bugs/vulnerabilities, doesn't change functionality
    ///   - `UPDATE`: Changes product functionality
    ///   - `UPGRADE`: Introduces new features, significantly changes product functionality
    ///
    ///
    /// For more information see: *Appliance.Update.CommonInfo.Category*.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub update_type: crate::api::appliance::update::common_info::Category,
    /// Update release date.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub release_date: String,
    /// Flag indicating whether the incoming patch is a quick patch. If field is not set, the patch is not a quick patch
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    pub quick_patch: Option<bool>,
    /// Flag indicating whether reboot is required after update.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub reboot_required: bool,
    /// Download Size of update in Megabytes.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub size: i64,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for UpgradeableComponent {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<UpgradeableComponent> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    component: ::core::option::Option::None,
                    affected_services: ::core::option::Option::None,
                    version: ::core::option::Option::None,
                    name: ::core::option::Option::None,
                    description: ::core::option::Option::None,
                    priority: ::core::option::Option::None,
                    severity: ::core::option::Option::None,
                    update_type: ::core::option::Option::None,
                    release_date: ::core::option::Option::None,
                    quick_patch: ::core::option::Option::None,
                    reboot_required: ::core::option::Option::None,
                    size: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<UpgradeableComponent>,
        component: ::core::option::Option<String>,
        affected_services: ::core::option::Option<Vec<String>>,
        version: ::core::option::Option<String>,
        name: ::core::option::Option<String>,
        description: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        priority: ::core::option::Option<
            crate::api::appliance::update::common_info::Priority,
        >,
        severity: ::core::option::Option<
            crate::api::appliance::update::common_info::Severity,
        >,
        update_type: ::core::option::Option<
            crate::api::appliance::update::common_info::Category,
        >,
        release_date: ::core::option::Option<String>,
        quick_patch: ::core::option::Option<::core::option::Option<bool>>,
        reboot_required: ::core::option::Option<bool>,
        size: ::core::option::Option<i64>,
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
                ("affected_services", 1usize),
                ("component", 0usize),
                ("description", 4usize),
                ("name", 3usize),
                ("priority", 5usize),
                ("quick_patch", 9usize),
                ("reboot_required", 10usize),
                ("release_date", 8usize),
                ("severity", 6usize),
                ("size", 11usize),
                ("update_type", 7usize),
                ("version", 2usize),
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
                "component" if self.component.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.component),
                    )
                }
                "component" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "affected_services" if self.affected_services.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.affected_services),
                    )
                }
                "affected_services" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "version" if self.version.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.version),
                    )
                }
                "version" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "priority" if self.priority.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.priority),
                    )
                }
                "priority" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "severity" if self.severity.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.severity),
                    )
                }
                "severity" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "update_type" if self.update_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.update_type),
                    )
                }
                "update_type" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "release_date" if self.release_date.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.release_date),
                    )
                }
                "release_date" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "quick_patch" if self.quick_patch.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.quick_patch),
                    )
                }
                "quick_patch" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "reboot_required" if self.reboot_required.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.reboot_required),
                    )
                }
                "reboot_required" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "size" if self.size.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.size),
                    )
                }
                "size" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(UpgradeableComponent {
                component: self.component.take().ok_or(::midiserde::protocol::Error)?,
                affected_services: self
                    .affected_services
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                version: self.version.take().ok_or(::midiserde::protocol::Error)?,
                name: self.name.take().ok_or(::midiserde::protocol::Error)?,
                description: self
                    .description
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                priority: self.priority.take().ok_or(::midiserde::protocol::Error)?,
                severity: self.severity.take().ok_or(::midiserde::protocol::Error)?,
                update_type: self
                    .update_type
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                release_date: self
                    .release_date
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                quick_patch: self.quick_patch.take().flatten(),
                reboot_required: self
                    .reboot_required
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                size: self.size.take().ok_or(::midiserde::protocol::Error)?,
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
            "affected_services",
            "component",
            "description",
            "name",
            "priority",
            "quick_patch",
            "reboot_required",
            "release_date",
            "severity",
            "size",
            "update_type",
            "version",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b UpgradeableComponent,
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
            ::core::matches!(midiserde_index, 0usize..= 5usize)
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
                        ::std::borrow::Cow::Borrowed("component"),
                        &self.midiserde_data.component,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("affected_services"),
                        &self.midiserde_data.affected_services,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("version"),
                        &self.midiserde_data.version,
                    ))
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("name"),
                        &self.midiserde_data.name,
                    ))
                }
                4usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("description"),
                        &self.midiserde_data.description,
                    ))
                }
                5usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("priority"),
                        &self.midiserde_data.priority,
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
                6usize => true,
                7usize => true,
                8usize => true,
                9usize => self.midiserde_data.quick_patch.is_some(),
                10usize => true,
                11usize => true,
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
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("severity"),
                        &self.midiserde_data.severity,
                    ))
                }
                7usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("update_type"),
                        &self.midiserde_data.update_type,
                    ))
                }
                8usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("release_date"),
                        &self.midiserde_data.release_date,
                    ))
                }
                9usize => {
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .quick_patch
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("quick_patch"),
                            midiserde_value12,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                10usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("reboot_required"),
                        &self.midiserde_data.reboot_required,
                    ))
                }
                11usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("size"),
                        &self.midiserde_data.size,
                    ))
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
                if midiserde_index >= 12usize {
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
    impl ::midiserde::Serialize for UpgradeableComponent {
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

impl UpgradeableComponent {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        component: impl Into<String>,
        affected_services: Vec<String>,
        version: impl Into<String>,
        name: impl Into<String>,
        description: crate::api::vapi::std::LocalizableMessage,
        priority: crate::api::appliance::update::common_info::Priority,
        severity: crate::api::appliance::update::common_info::Severity,
        update_type: crate::api::appliance::update::common_info::Category,
        release_date: impl Into<String>,
        reboot_required: bool,
        size: i64,
    ) -> Self {
        Self {
            component: component.into(),
            affected_services,
            version: version.into(),
            name: name.into(),
            description,
            priority,
            severity,
            update_type,
            release_date: release_date.into(),
            quick_patch: None,
            reboot_required,
            size,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

