// Auto-generated data structures

/// The Appliance.Update.Staged.Info schema contains information about the staged update
///
/// This schema was added in __vSphere API 6.7__.
#[derive(Debug)]
pub struct Info {
    /// Is staging complete
    ///
    /// This property was added in __vSphere API 6.7__.
    pub staging_complete: bool,
    /// Staged Component name.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// if missing or `null` the staged update is for full patch if set staged update is an upgradeable component which can be updated individually without vc update
    pub component: Option<String>,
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
                    staging_complete: ::core::option::Option::None,
                    component: ::core::option::Option::None,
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
        midiserde_out: &'midiserde_a mut ::core::option::Option<Info>,
        staging_complete: ::core::option::Option<bool>,
        component: ::core::option::Option<::core::option::Option<String>>,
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
                ("component", 1usize),
                ("description", 4usize),
                ("name", 3usize),
                ("priority", 5usize),
                ("quick_patch", 9usize),
                ("reboot_required", 10usize),
                ("release_date", 8usize),
                ("severity", 6usize),
                ("size", 11usize),
                ("staging_complete", 0usize),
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
                "staging_complete" if self.staging_complete.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.staging_complete),
                    )
                }
                "staging_complete" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "component" if self.component.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.component),
                    )
                }
                "component" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(Info {
                staging_complete: self
                    .staging_complete
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                component: self.component.take().flatten(),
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
            "component",
            "description",
            "name",
            "priority",
            "quick_patch",
            "reboot_required",
            "release_date",
            "severity",
            "size",
            "staging_complete",
            "update_type",
            "version",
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
                1usize => self.midiserde_data.component.is_some(),
                2usize => true,
                3usize => true,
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
                        ::std::borrow::Cow::Borrowed("staging_complete"),
                        &self.midiserde_data.staging_complete,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .component
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("component"),
                            midiserde_value12,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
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
                    if let ::core::option::Option::Some(ref midiserde_value13) = self
                        .midiserde_data
                        .quick_patch
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("quick_patch"),
                            midiserde_value13,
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
        staging_complete: bool,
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
            staging_complete,
            component: None,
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

