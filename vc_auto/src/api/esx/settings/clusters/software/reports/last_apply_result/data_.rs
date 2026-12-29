// Auto-generated data structures

/// The Esx.Settings.Clusters.Software.Reports.LastApplyResult.ApplyResult schema contains properties that describe the result of an apply operation.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug)]
pub struct ApplyResult {
    /// Specifies the aggregated status of the apply operation.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub status: crate::api::esx::settings::clusters::software::reports::last_apply_result::ApplyStatus,
    /// The identifier of the commit used to fetch the desired software document to be applied to all hosts within the cluster.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub commit: String,
    /// Information of the hosts in this cluster to which the desired software document specified by the *Esx.Settings.Clusters.Software.Reports.LastApplyResult.ApplyResult.commit* should be applied to.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `HostSystem`.
    pub host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
    /// Status of the hosts in this cluster to which the desired software document specified by the *Esx.Settings.Clusters.Software.Reports.LastApplyResult.ApplyResult.commit* was applied to. Hosts on which the apply operation was successful are specified by *Esx.Settings.Clusters.Software.Reports.LastApplyResult.ApplyResult.successful_hosts*. Hosts on which the apply operation failed are specified by *Esx.Settings.Clusters.Software.Reports.LastApplyResult.ApplyResult.failed_hosts*. Hosts which were skipped by the apply operation are specified by *Esx.Settings.Clusters.Software.Reports.LastApplyResult.ApplyResult.skipped_hosts*.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `HostSystem`.
    pub host_status: ::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::software::reports::last_apply_result::ApplyStatus>,
    /// Hosts in this cluster to which the desired software document specified by the *Esx.Settings.Clusters.Software.Reports.LastApplyResult.ApplyResult.commit* has been successfully applied to.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub successful_hosts: Vec<String>,
    /// Hosts in this cluster to which the desired software document specified by the *Esx.Settings.Clusters.Software.Reports.LastApplyResult.ApplyResult.commit* failed to be applied to.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub failed_hosts: Vec<String>,
    /// Hosts in this cluster that were skipped by the apply operation.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub skipped_hosts: Vec<String>,
    /// Notifications providing additional information for *POST /esx/settings/clusters/{cluster}/software?action=apply* operation. These notifications are mutually exclusive with the notifications in Esx.Settings.Clusters.Software.Reports.LastApplyResult.ApplyStatus.
    ///
    /// This property was added in __vSphere API 7.0.2.1__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    pub notifications: Option<crate::api::esx::settings::Notifications>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ApplyResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ApplyResult> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    status: ::core::option::Option::None,
                    commit: ::core::option::Option::None,
                    host_info: ::core::option::Option::None,
                    host_status: ::core::option::Option::None,
                    successful_hosts: ::core::option::Option::None,
                    failed_hosts: ::core::option::Option::None,
                    skipped_hosts: ::core::option::Option::None,
                    notifications: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ApplyResult>,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::software::reports::last_apply_result::ApplyStatus,
        >,
        commit: ::core::option::Option<String>,
        host_info: ::core::option::Option<
            ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        >,
        host_status: ::core::option::Option<
            ::std::collections::BTreeMap<
                String,
                crate::api::esx::settings::clusters::software::reports::last_apply_result::ApplyStatus,
            >,
        >,
        successful_hosts: ::core::option::Option<Vec<String>>,
        failed_hosts: ::core::option::Option<Vec<String>>,
        skipped_hosts: ::core::option::Option<Vec<String>>,
        notifications: ::core::option::Option<
            ::core::option::Option<crate::api::esx::settings::Notifications>,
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
                ("commit", 1usize),
                ("failed_hosts", 5usize),
                ("host_info", 2usize),
                ("host_status", 3usize),
                ("notifications", 7usize),
                ("skipped_hosts", 6usize),
                ("status", 0usize),
                ("successful_hosts", 4usize),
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
                "status" if self.status.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.status),
                    )
                }
                "status" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "commit" if self.commit.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.commit),
                    )
                }
                "commit" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "host_info" if self.host_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host_info),
                    )
                }
                "host_info" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "host_status" if self.host_status.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host_status),
                    )
                }
                "host_status" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "successful_hosts" if self.successful_hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.successful_hosts),
                    )
                }
                "successful_hosts" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "failed_hosts" if self.failed_hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.failed_hosts),
                    )
                }
                "failed_hosts" => {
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
                "skipped_hosts" if self.skipped_hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.skipped_hosts),
                    )
                }
                "skipped_hosts" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "notifications" if self.notifications.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.notifications),
                    )
                }
                "notifications" => {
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
            *self.midiserde_out = ::core::option::Option::Some(ApplyResult {
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                commit: self.commit.take().ok_or(::midiserde::protocol::Error)?,
                host_info: self.host_info.take().ok_or(::midiserde::protocol::Error)?,
                host_status: self
                    .host_status
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                successful_hosts: self
                    .successful_hosts
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                failed_hosts: self
                    .failed_hosts
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                skipped_hosts: self
                    .skipped_hosts
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                notifications: self.notifications.take().flatten(),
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
            "commit",
            "failed_hosts",
            "host_info",
            "host_status",
            "notifications",
            "skipped_hosts",
            "status",
            "successful_hosts",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ApplyResult,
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
                        ::std::borrow::Cow::Borrowed("status"),
                        &self.midiserde_data.status,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("commit"),
                        &self.midiserde_data.commit,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("host_info"),
                        &self.midiserde_data.host_info,
                    ))
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("host_status"),
                        &self.midiserde_data.host_status,
                    ))
                }
                4usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("successful_hosts"),
                        &self.midiserde_data.successful_hosts,
                    ))
                }
                5usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("failed_hosts"),
                        &self.midiserde_data.failed_hosts,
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
                7usize => self.midiserde_data.notifications.is_some(),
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
                        ::std::borrow::Cow::Borrowed("skipped_hosts"),
                        &self.midiserde_data.skipped_hosts,
                    ))
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .notifications
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("notifications"),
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
    impl ::midiserde::Serialize for ApplyResult {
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

impl ApplyResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        status: crate::api::esx::settings::clusters::software::reports::last_apply_result::ApplyStatus,
        commit: impl Into<String>,
        host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        host_status: ::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::software::reports::last_apply_result::ApplyStatus>,
        successful_hosts: Vec<String>,
        failed_hosts: Vec<String>,
        skipped_hosts: Vec<String>,
    ) -> Self {
        Self {
            status,
            commit: commit.into(),
            host_info,
            host_status,
            successful_hosts,
            failed_hosts,
            skipped_hosts,
            notifications: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Software.Reports.LastApplyResult.ApplyStatus schema contains properties that describe the status of an apply operation.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug)]
pub struct ApplyStatus {
    /// The status of the operation.
    ///
    /// Possible values:
    ///   - `OK`: The operation completed successfully.
    ///   - `SKIPPED`: The operation was skipped.
    ///   - `TIMED_OUT`: The operation timed out.
    ///   - `ERROR`: The operation encountered an unspecified error.
    ///   - `RETRY_PENDING`: The operation is being scheduled for retry.
    ///
    /// This constant was added in __vSphere API 7.0.2.1__.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Software.Reports.LastApplyResult.ApplyStatus.Status*.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub status: crate::api::esx::settings::clusters::software::reports::last_apply_result::apply_status::Status,
    /// Progress of the operation.
    ///
    /// This property was added in __vSphere API 7.0.2.1__.
    ///
    /// missing or `null` for #ApplyStatus of the cluster
    pub progress: Option<crate::api::cis::task::Progress>,
    /// Time when the operation started.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub start_time: String,
    /// Time when the operation completed.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub end_time: String,
    /// Notifications providing additional information about the status of the operation.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub notifications: crate::api::esx::settings::Notifications,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ApplyStatus {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ApplyStatus> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    status: ::core::option::Option::None,
                    progress: ::core::option::Option::None,
                    start_time: ::core::option::Option::None,
                    end_time: ::core::option::Option::None,
                    notifications: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ApplyStatus>,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::software::reports::last_apply_result::apply_status::Status,
        >,
        progress: ::core::option::Option<
            ::core::option::Option<crate::api::cis::task::Progress>,
        >,
        start_time: ::core::option::Option<String>,
        end_time: ::core::option::Option<String>,
        notifications: ::core::option::Option<crate::api::esx::settings::Notifications>,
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
                "status" if self.status.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.status),
                    )
                }
                "status" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "progress" if self.progress.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.progress),
                    )
                }
                "progress" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "notifications" if self.notifications.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.notifications),
                    )
                }
                "notifications" => {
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
            *self.midiserde_out = ::core::option::Option::Some(ApplyStatus {
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                progress: self.progress.take().flatten(),
                start_time: self.start_time.take().ok_or(::midiserde::protocol::Error)?,
                end_time: self.end_time.take().ok_or(::midiserde::protocol::Error)?,
                notifications: self
                    .notifications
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
            "end_time",
            "notifications",
            "progress",
            "start_time",
            "status",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ApplyStatus,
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
                1usize => self.midiserde_data.progress.is_some(),
                2usize => true,
                3usize => true,
                4usize => true,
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
                        ::std::borrow::Cow::Borrowed("status"),
                        &self.midiserde_data.status,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .progress
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("progress"),
                            midiserde_value5,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("start_time"),
                        &self.midiserde_data.start_time,
                    ))
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("end_time"),
                        &self.midiserde_data.end_time,
                    ))
                }
                4usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("notifications"),
                        &self.midiserde_data.notifications,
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
    impl ::midiserde::Serialize for ApplyStatus {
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

impl ApplyStatus {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        status: crate::api::esx::settings::clusters::software::reports::last_apply_result::apply_status::Status,
        start_time: impl Into<String>,
        end_time: impl Into<String>,
        notifications: crate::api::esx::settings::Notifications,
    ) -> Self {
        Self {
            status,
            progress: None,
            start_time: start_time.into(),
            end_time: end_time.into(),
            notifications,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

