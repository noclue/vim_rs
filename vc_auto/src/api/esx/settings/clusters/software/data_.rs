// Auto-generated data structures

/// The Esx.Settings.Clusters.Software.ApplyResult schema contains properties that describe the result of an *POST /esx/settings/clusters/{cluster}/software?action=apply* operation.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug)]
pub struct ApplyResult {
    /// Specifies the aggregated status of the *POST /esx/settings/clusters/{cluster}/software?action=apply* operation.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// missing or `null` if the *POST /esx/settings/clusters/{cluster}/software?action=apply* operation is in progress.
    pub status: Option<crate::api::esx::settings::clusters::software::ApplyStatus>,
    /// The identifier of the commit used to fetch the desired software document to be applied to all hosts within the cluster.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub commit: String,
    /// Information of the hosts in this cluster to which the desired software document specified by the *Esx.Settings.Clusters.Software.ApplyResult.commit* should be applied to.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `HostSystem`.
    pub host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
    /// Status of the hosts in this cluster to which the desired software document specified by the *Esx.Settings.Clusters.Software.ApplyResult.commit* was applied to. Hosts on which the *POST /esx/settings/clusters/{cluster}/software?action=apply* operation was successful are specified by *Esx.Settings.Clusters.Software.ApplyResult.successful_hosts*. Hosts on which the apply operation failed are specified by *Esx.Settings.Clusters.Software.ApplyResult.failed_hosts*. Hosts which were skipped by the *POST /esx/settings/clusters/{cluster}/software?action=apply* operation are specified by *Esx.Settings.Clusters.Software.ApplyResult.skipped_hosts*.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `HostSystem`.
    pub host_status: ::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::software::ApplyStatus>,
    /// Hosts in this cluster to which the desired software document specified by the *Esx.Settings.Clusters.Software.ApplyResult.commit* has been successfully applied to.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub successful_hosts: Vec<String>,
    /// Hosts in this cluster to which the desired software document specified by the *Esx.Settings.Clusters.Software.ApplyResult.commit* failed to be applied to.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub failed_hosts: Vec<String>,
    /// Hosts in this cluster that were skipped by the *POST /esx/settings/clusters/{cluster}/software?action=apply* operation.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub skipped_hosts: Vec<String>,
    /// Notifications providing additional information for *POST /esx/settings/clusters/{cluster}/software?action=apply* operation. These notifications are mutually exclusive with the notifications in Esx.Settings.Clusters.Software.ApplyStatus.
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
            ::core::option::Option<
                crate::api::esx::settings::clusters::software::ApplyStatus,
            >,
        >,
        commit: ::core::option::Option<String>,
        host_info: ::core::option::Option<
            ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        >,
        host_status: ::core::option::Option<
            ::std::collections::BTreeMap<
                String,
                crate::api::esx::settings::clusters::software::ApplyStatus,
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
                status: self.status.take().flatten(),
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
            match midiserde_index {
                0usize => self.midiserde_data.status.is_some(),
                1usize => true,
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
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .status
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("status"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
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
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .notifications
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("notifications"),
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
        commit: impl Into<String>,
        host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        host_status: ::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::software::ApplyStatus>,
        successful_hosts: Vec<String>,
        failed_hosts: Vec<String>,
        skipped_hosts: Vec<String>,
    ) -> Self {
        Self {
            status: None,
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

/// The Esx.Settings.Clusters.Software.ApplySpec schema contains properties that describe the specification to be used for applying the desired software document to a cluster.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug, Default)]
pub struct ApplySpec {
    /// The minimum commit identifier of the desired software document to be used during the *POST /esx/settings/clusters/{cluster}/software?action=apply* operation.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// if missing or `null` or empty the apply operation will use the latest commit to fetch the desired state document.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub commit: Option<String>,
    /// The specific hosts within the cluster to be considered during the *POST /esx/settings/clusters/{cluster}/software?action=apply* operation.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// if missing or `null` or empty the *POST /esx/settings/clusters/{cluster}/software?action=apply* operation will remediate all hosts within the cluster.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub hosts: Option<Vec<String>>,
    /// Accept the VMware End User License Agreement (EULA) before starting the *POST /esx/settings/clusters/{cluster}/software?action=apply* operation. 
    ///
    ///  The VMware EULA is available for download at, https://www.vmware.com/download/eula.html
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// if missing or `null` the *POST /esx/settings/clusters/{cluster}/software?action=apply* operation could fail due to the EULA not being accepted.
    pub accept_eula: Option<bool>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ApplySpec {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ApplySpec> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    commit: ::core::option::Option::None,
                    hosts: ::core::option::Option::None,
                    accept_eula: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ApplySpec>,
        commit: ::core::option::Option<::core::option::Option<String>>,
        hosts: ::core::option::Option<::core::option::Option<Vec<String>>>,
        accept_eula: ::core::option::Option<::core::option::Option<bool>>,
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
                "commit" if self.commit.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.commit),
                    )
                }
                "commit" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "hosts" if self.hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.hosts),
                    )
                }
                "hosts" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "accept_eula" if self.accept_eula.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.accept_eula),
                    )
                }
                "accept_eula" => {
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
            *self.midiserde_out = ::core::option::Option::Some(ApplySpec {
                commit: self.commit.take().flatten(),
                hosts: self.hosts.take().flatten(),
                accept_eula: self.accept_eula.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["accept_eula", "commit", "hosts"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ApplySpec,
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
                0usize => self.midiserde_data.commit.is_some(),
                1usize => self.midiserde_data.hosts.is_some(),
                2usize => self.midiserde_data.accept_eula.is_some(),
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
                        .commit
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("commit"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .hosts
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("hosts"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .accept_eula
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("accept_eula"),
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
    impl ::midiserde::Serialize for ApplySpec {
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

/// The Esx.Settings.Clusters.Software.ApplyStatus schema contains properties that describe the status of an *POST /esx/settings/clusters/{cluster}/software?action=apply* operation.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug)]
pub struct ApplyStatus {
    /// The status of the operation.
    ///
    /// Possible values:
    ///   - `RUNNING`: The operation is in progress.
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    ///   - `OK`: The operation completed successfully.
    ///   - `SKIPPED`: The operation was skipped.
    ///   - `TIMED_OUT`: The operation timed out.
    ///   - `ERROR`: The operation encountered an unspecified error.
    ///   - `RETRY_PENDING`: The operation is being scheduled for retry.
    ///
    /// This constant was added in __vSphere API 7.0.2.1__.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Software.ApplyStatus.Status*.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub status: crate::api::esx::settings::clusters::software::apply_status::Status,
    /// Progress of the operation.
    ///
    /// This property was added in __vSphere API 7.0.2.1__.
    ///
    /// missing or `null` for cluster ApplyStatus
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
            crate::api::esx::settings::clusters::software::apply_status::Status,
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
        status: crate::api::esx::settings::clusters::software::apply_status::Status,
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

/// The Esx.Settings.Clusters.Software.CheckInfo schema contains properties that describe a particular check.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug)]
pub struct CheckInfo {
    /// The check identifier.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub check: String,
    /// The check name.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub name: crate::api::vapi::std::LocalizableMessage,
    /// Human-readable check description.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub description: crate::api::vapi::std::LocalizableMessage,
    /// The service that performed the check.
    ///
    /// This property was added in __vSphere API 7.0.2.0__.
    ///
    /// Only set if there is an originator available for this check.
    pub originator: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for CheckInfo {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<CheckInfo> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    check: ::core::option::Option::None,
                    name: ::core::option::Option::None,
                    description: ::core::option::Option::None,
                    originator: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<CheckInfo>,
        check: ::core::option::Option<String>,
        name: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        description: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        originator: ::core::option::Option<::core::option::Option<String>>,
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
                "check" if self.check.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.check),
                    )
                }
                "check" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "originator" if self.originator.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.originator),
                    )
                }
                "originator" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(CheckInfo {
                check: self.check.take().ok_or(::midiserde::protocol::Error)?,
                name: self.name.take().ok_or(::midiserde::protocol::Error)?,
                description: self
                    .description
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                originator: self.originator.take().flatten(),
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
            "check",
            "description",
            "name",
            "originator",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b CheckInfo,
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
                3usize => self.midiserde_data.originator.is_some(),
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
                        ::std::borrow::Cow::Borrowed("check"),
                        &self.midiserde_data.check,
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
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .originator
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("originator"),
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
    impl ::midiserde::Serialize for CheckInfo {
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

impl CheckInfo {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        check: impl Into<String>,
        name: crate::api::vapi::std::LocalizableMessage,
        description: crate::api::vapi::std::LocalizableMessage,
    ) -> Self {
        Self {
            check: check.into(),
            name,
            description,
            originator: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Software.CheckIssue schema contains properties that describe a particular check issue.
///
/// This schema was added in __vSphere API 7.0.2.0__.
#[derive(Debug)]
pub struct CheckIssue {
    /// Description of the issue encountered.
    ///
    /// This property was added in __vSphere API 7.0.2.0__.
    pub description: crate::api::vapi::std::LocalizableMessage,
    /// Possible resolution for the issue.
    ///
    /// This property was added in __vSphere API 7.0.2.0__.
    ///
    /// Can be left missing or `null` if no meaningful resolution exists.
    pub resolution: Option<crate::api::vapi::std::LocalizableMessage>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for CheckIssue {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<CheckIssue> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    description: ::core::option::Option::None,
                    resolution: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<CheckIssue>,
        description: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        resolution: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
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
                "description" if self.description.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.description),
                    )
                }
                "description" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "resolution" if self.resolution.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.resolution),
                    )
                }
                "resolution" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(CheckIssue {
                description: self
                    .description
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                resolution: self.resolution.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["description", "resolution"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b CheckIssue,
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
                1usize => self.midiserde_data.resolution.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value2) = self
                        .midiserde_data
                        .resolution
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("resolution"),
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
    impl ::midiserde::Serialize for CheckIssue {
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

impl CheckIssue {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(description: crate::api::vapi::std::LocalizableMessage) -> Self {
        Self {
            description,
            resolution: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Software.CheckResult schema contains properties that describe aggregated status of all checks performed.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug)]
pub struct CheckResult {
    /// Aggregated status from all checks performed.
    ///
    /// Possible values:
    ///   - `OK`: The check indicates a success.
    ///   - `WARNING`: The check indicates a warning.
    ///   - `TIMEOUT`: The check did not return in a timely manner.
    ///   - `ERROR`: The check indicates an error.
    ///   - `RETRY`: The check failed because of an intermittent error, for example a service is overloaded. The client can choose to retry the health check before considering the check as failed.
    ///
    /// This constant was added in __vSphere API 7.0.2.0__.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Software.Status*.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub status: crate::api::esx::settings::clusters::software::Status,
    /// Time when the operation started.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub start_time: String,
    /// Time when the operation completed.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub end_time: String,
    /// The identifier of the commit on which checks have been run.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub commit: String,
    /// Information about the hosts in this cluster for which checks have been requested to be run.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `HostSystem`.
    pub host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
    /// List of Esx.Settings.Clusters.Software.EntityCheckResult for all entities for which checks have been run.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub entity_results: Vec<crate::api::esx::settings::clusters::software::EntityCheckResult>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for CheckResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<CheckResult> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    status: ::core::option::Option::None,
                    start_time: ::core::option::Option::None,
                    end_time: ::core::option::Option::None,
                    commit: ::core::option::Option::None,
                    host_info: ::core::option::Option::None,
                    entity_results: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<CheckResult>,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::software::Status,
        >,
        start_time: ::core::option::Option<String>,
        end_time: ::core::option::Option<String>,
        commit: ::core::option::Option<String>,
        host_info: ::core::option::Option<
            ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        >,
        entity_results: ::core::option::Option<
            Vec<crate::api::esx::settings::clusters::software::EntityCheckResult>,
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
                "status" if self.status.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.status),
                    )
                }
                "status" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "entity_results" if self.entity_results.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.entity_results),
                    )
                }
                "entity_results" => {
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
            *self.midiserde_out = ::core::option::Option::Some(CheckResult {
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                start_time: self.start_time.take().ok_or(::midiserde::protocol::Error)?,
                end_time: self.end_time.take().ok_or(::midiserde::protocol::Error)?,
                commit: self.commit.take().ok_or(::midiserde::protocol::Error)?,
                host_info: self.host_info.take().ok_or(::midiserde::protocol::Error)?,
                entity_results: self
                    .entity_results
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
            "commit",
            "end_time",
            "entity_results",
            "host_info",
            "start_time",
            "status",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b CheckResult,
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
            ::core::matches!(midiserde_index, 0usize..= 5usize)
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
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("start_time"),
                        &self.midiserde_data.start_time,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("end_time"),
                        &self.midiserde_data.end_time,
                    ))
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("commit"),
                        &self.midiserde_data.commit,
                    ))
                }
                4usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("host_info"),
                        &self.midiserde_data.host_info,
                    ))
                }
                5usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("entity_results"),
                        &self.midiserde_data.entity_results,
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
    impl ::midiserde::Serialize for CheckResult {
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

impl CheckResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        status: crate::api::esx::settings::clusters::software::Status,
        start_time: impl Into<String>,
        end_time: impl Into<String>,
        commit: impl Into<String>,
        host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        entity_results: Vec<crate::api::esx::settings::clusters::software::EntityCheckResult>,
    ) -> Self {
        Self {
            status,
            start_time: start_time.into(),
            end_time: end_time.into(),
            commit: commit.into(),
            host_info,
            entity_results,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Software.CheckSpec schema contains properties that describe the specification to be used for running checks on the cluster before the *POST /esx/settings/clusters/{cluster}/software?action=apply* operation.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug, Default)]
pub struct CheckSpec {
    /// The minimum commit identifier of the desired software document to be used during the check operation.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// if missing or `null` or empty the check operation will use the latest commit to fetch the desired state document.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub commit: Option<String>,
    /// The specific hosts for which checks need to be performed
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// if missing or `null` or empty checks are run for all hosts within the cluster.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub hosts: Option<Vec<String>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for CheckSpec {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<CheckSpec> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    commit: ::core::option::Option::None,
                    hosts: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<CheckSpec>,
        commit: ::core::option::Option<::core::option::Option<String>>,
        hosts: ::core::option::Option<::core::option::Option<Vec<String>>>,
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
                "commit" if self.commit.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.commit),
                    )
                }
                "commit" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "hosts" if self.hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.hosts),
                    )
                }
                "hosts" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(CheckSpec {
                commit: self.commit.take().flatten(),
                hosts: self.hosts.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["commit", "hosts"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b CheckSpec,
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
                0usize => self.midiserde_data.commit.is_some(),
                1usize => self.midiserde_data.hosts.is_some(),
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
                        .commit
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("commit"),
                            midiserde_value2,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .hosts
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("hosts"),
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
    impl ::midiserde::Serialize for CheckSpec {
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

/// The Esx.Settings.Clusters.Software.CheckStatus schema contains properties that describe a check result.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug)]
pub struct CheckStatus {
    /// Information about this check.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub check: crate::api::esx::settings::clusters::software::CheckInfo,
    /// The status of this check.
    ///
    /// Possible values:
    ///   - `OK`: The check indicates a success.
    ///   - `WARNING`: The check indicates a warning.
    ///   - `TIMEOUT`: The check did not return in a timely manner.
    ///   - `ERROR`: The check indicates an error.
    ///   - `RETRY`: The check failed because of an intermittent error, for example a service is overloaded. The client can choose to retry the health check before considering the check as failed.
    ///
    /// This constant was added in __vSphere API 7.0.2.0__.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Software.Status*.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub status: crate::api::esx::settings::clusters::software::Status,
    /// The issues encountered while running this check.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub issues: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// List of *Esx.Settings.Clusters.Software.CheckIssue*s that the check reported.
    ///
    /// This property was added in __vSphere API 7.0.2.0__.
    ///
    /// If not set, the service is still using the {#member issues}.
    pub check_issues: Option<Vec<crate::api::esx::settings::clusters::software::CheckIssue>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for CheckStatus {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<CheckStatus> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    check: ::core::option::Option::None,
                    status: ::core::option::Option::None,
                    issues: ::core::option::Option::None,
                    check_issues: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<CheckStatus>,
        check: ::core::option::Option<
            crate::api::esx::settings::clusters::software::CheckInfo,
        >,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::software::Status,
        >,
        issues: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
        check_issues: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::esx::settings::clusters::software::CheckIssue>,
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
                "check" if self.check.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.check),
                    )
                }
                "check" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "status" if self.status.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.status),
                    )
                }
                "status" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "issues" if self.issues.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.issues),
                    )
                }
                "issues" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "check_issues" if self.check_issues.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.check_issues),
                    )
                }
                "check_issues" => {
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
            *self.midiserde_out = ::core::option::Option::Some(CheckStatus {
                check: self.check.take().ok_or(::midiserde::protocol::Error)?,
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                issues: self.issues.take().ok_or(::midiserde::protocol::Error)?,
                check_issues: self.check_issues.take().flatten(),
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
            "check",
            "check_issues",
            "issues",
            "status",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b CheckStatus,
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
                3usize => self.midiserde_data.check_issues.is_some(),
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
                        ::std::borrow::Cow::Borrowed("check"),
                        &self.midiserde_data.check,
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
                        ::std::borrow::Cow::Borrowed("issues"),
                        &self.midiserde_data.issues,
                    ))
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .check_issues
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("check_issues"),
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
    impl ::midiserde::Serialize for CheckStatus {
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

impl CheckStatus {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        check: crate::api::esx::settings::clusters::software::CheckInfo,
        status: crate::api::esx::settings::clusters::software::Status,
        issues: Vec<crate::api::vapi::std::LocalizableMessage>,
    ) -> Self {
        Self {
            check,
            status,
            issues,
            check_issues: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Software.EntityCheckResult schema contains properties that describe aggregated status of all checks performed on a specific entity.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug)]
pub struct EntityCheckResult {
    /// The entity type for which these checks are being run.
    ///
    /// Possible values:
    ///   - `CLUSTER`: Entity type Cluster
    ///   - `HOST`: Entity type Host
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Software.EntityCheckResult.EntityType*.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub r#type: crate::api::esx::settings::clusters::software::entity_check_result::EntityType,
    /// If the entity type is CLUSTER then the cluster identifier for which the checks have been run.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Clusters.Software.EntityCheckResult.EntityType.CLUSTER*.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `ClusterComputeResource`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `ClusterComputeResource`.
    pub cluster: Option<String>,
    /// If the entity type is HOST then the host identifier for which the checks have been run.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Clusters.Software.EntityCheckResult.EntityType.HOST*.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `HostSystem`.
    pub host: Option<String>,
    /// Aggregated status from all checks performed on this entity.
    ///
    /// Possible values:
    ///   - `OK`: The check indicates a success.
    ///   - `WARNING`: The check indicates a warning.
    ///   - `TIMEOUT`: The check did not return in a timely manner.
    ///   - `ERROR`: The check indicates an error.
    ///   - `RETRY`: The check failed because of an intermittent error, for example a service is overloaded. The client can choose to retry the health check before considering the check as failed.
    ///
    /// This constant was added in __vSphere API 7.0.2.0__.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Software.Status*.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub status: crate::api::esx::settings::clusters::software::Status,
    /// List of Esx.Settings.Clusters.Software.CheckStatus for all checks performed.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub check_statuses: Vec<crate::api::esx::settings::clusters::software::CheckStatus>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for EntityCheckResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<EntityCheckResult> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    r#type: ::core::option::Option::None,
                    cluster: ::core::option::Option::None,
                    host: ::core::option::Option::None,
                    status: ::core::option::Option::None,
                    check_statuses: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<EntityCheckResult>,
        r#type: ::core::option::Option<
            crate::api::esx::settings::clusters::software::entity_check_result::EntityType,
        >,
        cluster: ::core::option::Option<::core::option::Option<String>>,
        host: ::core::option::Option<::core::option::Option<String>>,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::software::Status,
        >,
        check_statuses: ::core::option::Option<
            Vec<crate::api::esx::settings::clusters::software::CheckStatus>,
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
                "type" if self.r#type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.r#type),
                    )
                }
                "type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "cluster" if self.cluster.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cluster),
                    )
                }
                "cluster" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "host" if self.host.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host),
                    )
                }
                "host" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "status" if self.status.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.status),
                    )
                }
                "status" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "check_statuses" if self.check_statuses.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.check_statuses),
                    )
                }
                "check_statuses" => {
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
            *self.midiserde_out = ::core::option::Option::Some(EntityCheckResult {
                r#type: self.r#type.take().ok_or(::midiserde::protocol::Error)?,
                cluster: self.cluster.take().flatten(),
                host: self.host.take().flatten(),
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                check_statuses: self
                    .check_statuses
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
            "check_statuses",
            "cluster",
            "host",
            "status",
            "type",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b EntityCheckResult,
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
                1usize => self.midiserde_data.cluster.is_some(),
                2usize => self.midiserde_data.host.is_some(),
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
                        ::std::borrow::Cow::Borrowed("type"),
                        &self.midiserde_data.r#type,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .cluster
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("cluster"),
                            midiserde_value5,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .host
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("host"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("status"),
                        &self.midiserde_data.status,
                    ))
                }
                4usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("check_statuses"),
                        &self.midiserde_data.check_statuses,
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
    impl ::midiserde::Serialize for EntityCheckResult {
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

impl EntityCheckResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        r#type: crate::api::esx::settings::clusters::software::entity_check_result::EntityType,
        status: crate::api::esx::settings::clusters::software::Status,
        check_statuses: Vec<crate::api::esx::settings::clusters::software::CheckStatus>,
    ) -> Self {
        Self {
            r#type,
            cluster: None,
            host: None,
            status,
            check_statuses,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Software.ExportSpec schema contains information describing how a software specification or image should be exported.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug)]
pub struct ExportSpec {
    /// Whether to export software specification document.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub export_software_spec: bool,
    /// Whether to export ISO image.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub export_iso_image: bool,
    /// Whether to export offline bundle.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub export_offline_bundle: bool,
    /// Whether to export only default image.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    pub export_only_default_image: Option<bool>,
    /// Skip packaging of reserved VIBs in the exported offline-bundle/ISO. During effective VIB computation, a VIB at a lower version can get replaced by the same VIB at a higher version coming from another release unit. vLCM caches the lower version VIB in ESX-OSData partition to support extraction of currently running image from the hosts. Setting this option means (a) export will not package reserved VIBs, (b) the exported depot will be partial and remediation of images from such depots must be accompanied with com.vmware.esx.settings.clusters.policies.Apply.ConfiguredPolicySpec#skipReservedVibsCaching. Otherwise, the remediation might fail. 
    ///
    /// NOTE: Use this option with caution.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, reserved VIBs will be packaged.
    pub skip_reserved_vibs_export: Option<bool>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ExportSpec {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ExportSpec> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    export_software_spec: ::core::option::Option::None,
                    export_iso_image: ::core::option::Option::None,
                    export_offline_bundle: ::core::option::Option::None,
                    export_only_default_image: ::core::option::Option::None,
                    skip_reserved_vibs_export: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ExportSpec>,
        export_software_spec: ::core::option::Option<bool>,
        export_iso_image: ::core::option::Option<bool>,
        export_offline_bundle: ::core::option::Option<bool>,
        export_only_default_image: ::core::option::Option<::core::option::Option<bool>>,
        skip_reserved_vibs_export: ::core::option::Option<::core::option::Option<bool>>,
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
                "export_software_spec" if self.export_software_spec.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.export_software_spec),
                    )
                }
                "export_software_spec" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "export_iso_image" if self.export_iso_image.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.export_iso_image),
                    )
                }
                "export_iso_image" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "export_offline_bundle" if self.export_offline_bundle.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.export_offline_bundle),
                    )
                }
                "export_offline_bundle" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "export_only_default_image" if self
                    .export_only_default_image
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.export_only_default_image,
                        ),
                    )
                }
                "export_only_default_image" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "skip_reserved_vibs_export" if self
                    .skip_reserved_vibs_export
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.skip_reserved_vibs_export,
                        ),
                    )
                }
                "skip_reserved_vibs_export" => {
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
            *self.midiserde_out = ::core::option::Option::Some(ExportSpec {
                export_software_spec: self
                    .export_software_spec
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                export_iso_image: self
                    .export_iso_image
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                export_offline_bundle: self
                    .export_offline_bundle
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                export_only_default_image: self
                    .export_only_default_image
                    .take()
                    .flatten(),
                skip_reserved_vibs_export: self
                    .skip_reserved_vibs_export
                    .take()
                    .flatten(),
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
            "export_iso_image",
            "export_offline_bundle",
            "export_only_default_image",
            "export_software_spec",
            "skip_reserved_vibs_export",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ExportSpec,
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
                3usize => self.midiserde_data.export_only_default_image.is_some(),
                4usize => self.midiserde_data.skip_reserved_vibs_export.is_some(),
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
                        ::std::borrow::Cow::Borrowed("export_software_spec"),
                        &self.midiserde_data.export_software_spec,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("export_iso_image"),
                        &self.midiserde_data.export_iso_image,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("export_offline_bundle"),
                        &self.midiserde_data.export_offline_bundle,
                    ))
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .export_only_default_image
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("export_only_default_image"),
                            midiserde_value5,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .skip_reserved_vibs_export
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("skip_reserved_vibs_export"),
                            midiserde_value6,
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
    impl ::midiserde::Serialize for ExportSpec {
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

impl ExportSpec {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        export_software_spec: bool,
        export_iso_image: bool,
        export_offline_bundle: bool,
    ) -> Self {
        Self {
            export_software_spec,
            export_iso_image,
            export_offline_bundle,
            export_only_default_image: None,
            skip_reserved_vibs_export: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Software.Info schema contains information about the display name of a software specification.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug)]
pub struct Info {
    /// Display name of the software specification.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub display_name: String,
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
                    display_name: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Info>,
        display_name: ::core::option::Option<String>,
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
                "display_name" if self.display_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.display_name),
                    )
                }
                "display_name" => {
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
                display_name: self
                    .display_name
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
        const KEYS: &[&::core::primitive::str] = &["display_name"];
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
                        ::std::borrow::Cow::Borrowed("display_name"),
                        &self.midiserde_data.display_name,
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
    pub fn new(display_name: impl Into<String>) -> Self {
        Self {
            display_name: display_name.into(),
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Software.StageResult schema contains properties that describe the result of a *POST /esx/settings/clusters/{cluster}/software?action=stage* operation.
///
/// This schema was added in __vSphere API 8.0.0.1__.
#[derive(Debug)]
pub struct StageResult {
    /// Specifies the aggregated status of the *POST /esx/settings/clusters/{cluster}/software?action=stage* operation.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// missing or `null` if the *POST /esx/settings/clusters/{cluster}/software?action=stage* operation is in progress.
    pub status: Option<crate::api::esx::settings::clusters::software::StageStatus>,
    /// The identifier of the commit used to fetch the desired software document to be staged to all hosts within the cluster.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub commit: String,
    /// Information of the hosts in this cluster to which the desired software document specified by the *Esx.Settings.Clusters.Software.StageResult.commit* should be staged to.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `HostSystem`.
    pub host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
    /// Status of the hosts in this cluster to which the desired software document specified by the *Esx.Settings.Clusters.Software.StageResult.commit* was staged to. Hosts on which the *POST /esx/settings/clusters/{cluster}/software?action=stage* operation was successful are specified by *Esx.Settings.Clusters.Software.StageResult.successful_hosts*. Hosts on which the stage operation failed are specified by *Esx.Settings.Clusters.Software.StageResult.failed_hosts*. Hosts which were skipped by the *POST /esx/settings/clusters/{cluster}/software?action=stage* operation are specified by *Esx.Settings.Clusters.Software.StageResult.skipped_hosts*.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `HostSystem`.
    pub host_status: ::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::software::StageStatus>,
    /// Hosts in this cluster to which the desired software document specified by the *Esx.Settings.Clusters.Software.StageResult.commit* has been successfully staged to.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub successful_hosts: Vec<String>,
    /// Hosts in this cluster to which the desired software document specified by the *Esx.Settings.Clusters.Software.StageResult.commit* failed to be staged to.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub failed_hosts: Vec<String>,
    /// Hosts in this cluster that were skipped by the *POST /esx/settings/clusters/{cluster}/software?action=stage* operation. For example hosts which are compliant, or are previously staged shall be skipped.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub skipped_hosts: Vec<String>,
    /// Notifications providing additional information for *POST /esx/settings/clusters/{cluster}/software?action=stage* operation. These notifications are mutually exclusive with the notifications in Esx.Settings.Clusters.Software.StageStatus.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// This property will be missing or `null` if there are no notifications
    pub notifications: Option<crate::api::esx::settings::Notifications>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for StageResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<StageResult> {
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
        midiserde_out: &'midiserde_a mut ::core::option::Option<StageResult>,
        status: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::clusters::software::StageStatus,
            >,
        >,
        commit: ::core::option::Option<String>,
        host_info: ::core::option::Option<
            ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        >,
        host_status: ::core::option::Option<
            ::std::collections::BTreeMap<
                String,
                crate::api::esx::settings::clusters::software::StageStatus,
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
            *self.midiserde_out = ::core::option::Option::Some(StageResult {
                status: self.status.take().flatten(),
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
        midiserde_data: &'midiserde_b StageResult,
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
                0usize => self.midiserde_data.status.is_some(),
                1usize => true,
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
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .status
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("status"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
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
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .notifications
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("notifications"),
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
    impl ::midiserde::Serialize for StageResult {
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

impl StageResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        commit: impl Into<String>,
        host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        host_status: ::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::software::StageStatus>,
        successful_hosts: Vec<String>,
        failed_hosts: Vec<String>,
        skipped_hosts: Vec<String>,
    ) -> Self {
        Self {
            status: None,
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

/// The Esx.Settings.Clusters.Software.StageSpec schema contains properties that describe the specification to be used for staging the desired software document to a cluster.
///
/// This schema was added in __vSphere API 8.0.0.1__.
#[derive(Debug, Default)]
pub struct StageSpec {
    /// The minimum commit identifier of the desired software document to be used during the *POST /esx/settings/clusters/{cluster}/software?action=stage* operation.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// if missing or `null` or empty the stage operation will use the latest commit to fetch the desired state document.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub commit: Option<String>,
    /// The specific hosts within the cluster to be considered during the *POST /esx/settings/clusters/{cluster}/software?action=stage* operation.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// if missing or `null` or empty the *POST /esx/settings/clusters/{cluster}/software?action=stage* operation will stage all hosts within the cluster.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub hosts: Option<Vec<String>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for StageSpec {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<StageSpec> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    commit: ::core::option::Option::None,
                    hosts: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<StageSpec>,
        commit: ::core::option::Option<::core::option::Option<String>>,
        hosts: ::core::option::Option<::core::option::Option<Vec<String>>>,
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
                "commit" if self.commit.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.commit),
                    )
                }
                "commit" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "hosts" if self.hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.hosts),
                    )
                }
                "hosts" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(StageSpec {
                commit: self.commit.take().flatten(),
                hosts: self.hosts.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["commit", "hosts"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b StageSpec,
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
                0usize => self.midiserde_data.commit.is_some(),
                1usize => self.midiserde_data.hosts.is_some(),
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
                        .commit
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("commit"),
                            midiserde_value2,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .hosts
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("hosts"),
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
    impl ::midiserde::Serialize for StageSpec {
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

/// The Esx.Settings.Clusters.Software.StageStatus schema contains properties that describe the status of a *POST /esx/settings/clusters/{cluster}/software?action=stage* operation.
///
/// This schema was added in __vSphere API 8.0.0.1__.
#[derive(Debug)]
pub struct StageStatus {
    /// The status of the operation.
    ///
    /// Possible values:
    ///   - `RUNNING`: The operation is in progress.
    ///   - `OK`: The operation completed successfully.
    ///   - `SKIPPED`: The operation was skipped.
    ///   - `TIMED_OUT`: The operation timed out.
    ///   - `ERROR`: The operation encountered an unspecified error.
    ///   - `RETRY_PENDING`: The operation is being scheduled for retry.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Software.StageStatus.Status*.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub status: crate::api::esx::settings::clusters::software::stage_status::Status,
    /// Progress of the operation.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// missing or `null` for cluster StageStatus
    pub progress: Option<crate::api::cis::task::Progress>,
    /// Time when the operation started.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub start_time: String,
    /// Time when the operation completed.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub end_time: String,
    /// Notifications providing additional information about the status of the operation.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub notifications: crate::api::esx::settings::Notifications,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for StageStatus {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<StageStatus> {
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
        midiserde_out: &'midiserde_a mut ::core::option::Option<StageStatus>,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::software::stage_status::Status,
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
            *self.midiserde_out = ::core::option::Option::Some(StageStatus {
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
        midiserde_data: &'midiserde_b StageStatus,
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
    impl ::midiserde::Serialize for StageStatus {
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

impl StageStatus {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        status: crate::api::esx::settings::clusters::software::stage_status::Status,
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

