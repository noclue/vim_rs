// Auto-generated data structures

/// The Esx.Settings.Clusters.Configuration.ApplyResult schema contains properties that describe the result of an *POST /esx/settings/clusters/{cluster}/configuration?action=apply* operation.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct ApplyResult {
    /// Specifies the aggregated status of the *POST /esx/settings/clusters/{cluster}/configuration?action=apply* operation.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// missing or `null` if the *POST /esx/settings/clusters/{cluster}/configuration?action=apply* operation is in progress.
    pub status: Option<crate::api::esx::settings::clusters::configuration::HostStatus>,
    /// The identifier of the commit used to fetch the desired configuration document to be applied to all hosts within the cluster.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub commit: String,
    /// The current commit ID for the software associated with the cluster.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub software_commit: String,
    /// Information of the hosts in this cluster to which the desired configuration document specified by the *Esx.Settings.Clusters.Configuration.ApplyResult.commit* should be applied to.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `HostSystem`.
    pub host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
    /// Status of the hosts in this cluster to which the desired configuration specified by the *Esx.Settings.Clusters.Configuration.ApplyResult.commit* was applied to. Hosts on which the *POST /esx/settings/clusters/{cluster}/configuration?action=apply* operation was successful are specified by *Esx.Settings.Clusters.Configuration.ApplyResult.successful_hosts*. Hosts on which the apply operation failed are specified by *Esx.Settings.Clusters.Configuration.ApplyResult.failed_hosts*. Hosts which were skipped by the *POST /esx/settings/clusters/{cluster}/configuration?action=apply* operation are specified by *Esx.Settings.Clusters.Configuration.ApplyResult.skipped_hosts*.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `HostSystem`.
    pub host_status: ::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::configuration::HostStatus>,
    /// Hosts in this cluster to which the desired configuration specified by the *Esx.Settings.Clusters.Configuration.ApplyResult.commit* has been successfully applied to.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub successful_hosts: Vec<String>,
    /// Hosts in this cluster to which the desired configuration specified by the *Esx.Settings.Clusters.Configuration.ApplyResult.commit* failed to be applied.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub failed_hosts: Vec<String>,
    /// Hosts in this cluster that were skipped by the *POST /esx/settings/clusters/{cluster}/configuration?action=apply* operation.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub skipped_hosts: Vec<String>,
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
                    software_commit: ::core::option::Option::None,
                    host_info: ::core::option::Option::None,
                    host_status: ::core::option::Option::None,
                    successful_hosts: ::core::option::Option::None,
                    failed_hosts: ::core::option::Option::None,
                    skipped_hosts: ::core::option::Option::None,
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
                crate::api::esx::settings::clusters::configuration::HostStatus,
            >,
        >,
        commit: ::core::option::Option<String>,
        software_commit: ::core::option::Option<String>,
        host_info: ::core::option::Option<
            ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        >,
        host_status: ::core::option::Option<
            ::std::collections::BTreeMap<
                String,
                crate::api::esx::settings::clusters::configuration::HostStatus,
            >,
        >,
        successful_hosts: ::core::option::Option<Vec<String>>,
        failed_hosts: ::core::option::Option<Vec<String>>,
        skipped_hosts: ::core::option::Option<Vec<String>>,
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
                ("failed_hosts", 6usize),
                ("host_info", 3usize),
                ("host_status", 4usize),
                ("skipped_hosts", 7usize),
                ("software_commit", 2usize),
                ("status", 0usize),
                ("successful_hosts", 5usize),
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
                "software_commit" if self.software_commit.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.software_commit),
                    )
                }
                "software_commit" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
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
                "failed_hosts" if self.failed_hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.failed_hosts),
                    )
                }
                "failed_hosts" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "skipped_hosts" if self.skipped_hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.skipped_hosts),
                    )
                }
                "skipped_hosts" => {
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
                software_commit: self
                    .software_commit
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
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
            "skipped_hosts",
            "software_commit",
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
                        ::std::borrow::Cow::Borrowed("software_commit"),
                        &self.midiserde_data.software_commit,
                    ))
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("host_info"),
                        &self.midiserde_data.host_info,
                    ))
                }
                4usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("host_status"),
                        &self.midiserde_data.host_status,
                    ))
                }
                5usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("successful_hosts"),
                        &self.midiserde_data.successful_hosts,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready2(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            ::core::matches!(midiserde_index, 6usize..= 7usize)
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
                        ::std::borrow::Cow::Borrowed("failed_hosts"),
                        &self.midiserde_data.failed_hosts,
                    ))
                }
                7usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("skipped_hosts"),
                        &self.midiserde_data.skipped_hosts,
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
        software_commit: impl Into<String>,
        host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        host_status: ::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::configuration::HostStatus>,
        successful_hosts: Vec<String>,
        failed_hosts: Vec<String>,
        skipped_hosts: Vec<String>,
    ) -> Self {
        Self {
            status: None,
            commit: commit.into(),
            software_commit: software_commit.into(),
            host_info,
            host_status,
            successful_hosts,
            failed_hosts,
            skipped_hosts,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Configuration.ApplySpec schema contains properties that describe the specification to be used for applying the desired configuration to a cluster.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug, Default)]
pub struct ApplySpec {
    /// The minimum commit identifier of the desired configuration to be used during the *POST /esx/settings/clusters/{cluster}/configuration?action=apply* operation.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// if missing or `null` or empty the apply operation will use the latest commit to fetch the desired configuration.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub commit: Option<String>,
    /// The specific hosts within the cluster to be considered during the *POST /esx/settings/clusters/{cluster}/configuration?action=apply* operation.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// if missing or `null` or empty the *POST /esx/settings/clusters/{cluster}/configuration?action=apply* operation will remediate all hosts within the cluster.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub hosts: Option<Vec<String>>,
    /// The parameter can be used to override the default remediation policies for the task.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// if missing or `null` the default cluster remediation policies are used.
    pub apply_policy_spec: Option<crate::api::esx::settings::clusters::policies::apply::effective::EffectivePolicySpec>,
    /// This field contains the drifts that need review from the user before apply.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    pub drift_reviews: Option<Vec<crate::api::esx::settings::clusters::configuration::DriftReview>>,
    /// Map of EHP *Esx.Settings.CheckStatus* objects to suppress during Apply, keyed by entity MoRef ID (host or cluster ID). vLCM runs all EHP checks; a live *Esx.Settings.CheckStatus* is filtered out before generating task notifications if its check ID and issue set are fully covered by an entry here. New EHP issues not present at Precheck time are never suppressed. Intended to be populated directly from *Esx.Settings.Clusters.Configuration.ClusterPrecheckResult.ignored_health_check_issues* without modification.
    ///
    /// This property was added in __vSphere API 9.1.2.0__.
    ///
    /// If unset, no *Esx.Settings.CheckStatus* entries are suppressed.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `ManagedEntity`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `ManagedEntity`.
    pub ignored_health_check_issues: Option<::std::collections::BTreeMap<String, Vec<crate::api::esx::settings::CheckStatus>>>,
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
                    apply_policy_spec: ::core::option::Option::None,
                    drift_reviews: ::core::option::Option::None,
                    ignored_health_check_issues: ::core::option::Option::None,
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
        apply_policy_spec: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::clusters::policies::apply::effective::EffectivePolicySpec,
            >,
        >,
        drift_reviews: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::esx::settings::clusters::configuration::DriftReview>,
            >,
        >,
        ignored_health_check_issues: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<
                    String,
                    Vec<crate::api::esx::settings::CheckStatus>,
                >,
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
                "apply_policy_spec" if self.apply_policy_spec.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.apply_policy_spec),
                    )
                }
                "apply_policy_spec" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "drift_reviews" if self.drift_reviews.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.drift_reviews),
                    )
                }
                "drift_reviews" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "ignored_health_check_issues" if self
                    .ignored_health_check_issues
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.ignored_health_check_issues,
                        ),
                    )
                }
                "ignored_health_check_issues" => {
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
                apply_policy_spec: self.apply_policy_spec.take().flatten(),
                drift_reviews: self.drift_reviews.take().flatten(),
                ignored_health_check_issues: self
                    .ignored_health_check_issues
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
            "apply_policy_spec",
            "commit",
            "drift_reviews",
            "hosts",
            "ignored_health_check_issues",
        ];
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
                2usize => self.midiserde_data.apply_policy_spec.is_some(),
                3usize => self.midiserde_data.drift_reviews.is_some(),
                4usize => self.midiserde_data.ignored_health_check_issues.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .commit
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("commit"),
                            midiserde_value5,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .hosts
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("hosts"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .apply_policy_spec
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("apply_policy_spec"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .drift_reviews
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("drift_reviews"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .ignored_health_check_issues
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("ignored_health_check_issues"),
                            midiserde_value9,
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

/// This Esx.Settings.Clusters.Configuration.ClusterCompliance schema contains properties that describe the compliance result for each host in the cluster, for each cluster solutions, as well as overall cluster compliance status.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct ClusterCompliance {
    /// Consolidated status of all host compliance checks.
    ///
    /// Possible values:
    ///   - `RUNNING`: The task is in-progress.
    ///   - `COMPLIANT`: All hosts in the cluster are compliant.
    ///   - `NOT_COMPLIANT`
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.ClusterCompliance.Status*.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub cluster_status: crate::api::esx::settings::clusters::configuration::cluster_compliance::Status,
    /// This identifier refers to the commit action of importing the desired configuration document. It will not be set for a draft execution of check compliance.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub commit: Option<String>,
    /// The current commit ID for the software associated with the cluster.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub software_commit: String,
    /// Summarizing check compliance operation on the hosts in the cluster and the Cluster Solution
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub summary: crate::api::vapi::std::LocalizableMessage,
    /// This field represents the validation errors if the desired configuration specified is not valid.
    ///
    /// This property was added in __vSphere API 8.0.3.0__.
    ///
    /// This field may be set if *Esx.Settings.Clusters.Configuration.ClusterCompliance.cluster_status* is NOT_COMPLIANT due to validation errors.
    pub validation_errors: Option<Vec<crate::api::esx::settings::clusters::configuration::ValidationError>>,
    /// Map of host IDs to hostname.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `HostSystem`.
    pub host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
    /// Map of host IDs to their compliance results.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `HostSystem`.
    pub hosts: ::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::configuration::HostResult>,
    /// Compliance information for Cluster Solutions configurations generated by the CheckCompliance operation.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `com.vmware.esx.settings.configuration.component`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `com.vmware.esx.settings.configuration.component`.
    pub cluster_solutions_result: Option<::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::configuration::SolutionComplianceResult>>,
    /// Identifiers of compliant hosts.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub compliant_hosts: Vec<String>,
    /// Identifiers of non-compliant hosts.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub non_compliant_hosts: Vec<String>,
    /// Identifiers of hosts where the operation failed.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub failed_hosts: Vec<String>,
    /// Identifiers of hosts where the operation was skipped. i.e disconnected hosts
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub skipped_hosts: Vec<String>,
    /// CheckCompliance completion time.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub end_time: String,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ClusterCompliance {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ClusterCompliance> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    cluster_status: ::core::option::Option::None,
                    commit: ::core::option::Option::None,
                    software_commit: ::core::option::Option::None,
                    summary: ::core::option::Option::None,
                    validation_errors: ::core::option::Option::None,
                    host_info: ::core::option::Option::None,
                    hosts: ::core::option::Option::None,
                    cluster_solutions_result: ::core::option::Option::None,
                    compliant_hosts: ::core::option::Option::None,
                    non_compliant_hosts: ::core::option::Option::None,
                    failed_hosts: ::core::option::Option::None,
                    skipped_hosts: ::core::option::Option::None,
                    end_time: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ClusterCompliance>,
        cluster_status: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::cluster_compliance::Status,
        >,
        commit: ::core::option::Option<::core::option::Option<String>>,
        software_commit: ::core::option::Option<String>,
        summary: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        validation_errors: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::esx::settings::clusters::configuration::ValidationError>,
            >,
        >,
        host_info: ::core::option::Option<
            ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        >,
        hosts: ::core::option::Option<
            ::std::collections::BTreeMap<
                String,
                crate::api::esx::settings::clusters::configuration::HostResult,
            >,
        >,
        cluster_solutions_result: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<
                    String,
                    crate::api::esx::settings::clusters::configuration::SolutionComplianceResult,
                >,
            >,
        >,
        compliant_hosts: ::core::option::Option<Vec<String>>,
        non_compliant_hosts: ::core::option::Option<Vec<String>>,
        failed_hosts: ::core::option::Option<Vec<String>>,
        skipped_hosts: ::core::option::Option<Vec<String>>,
        end_time: ::core::option::Option<String>,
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
                ("cluster_solutions_result", 7usize),
                ("cluster_status", 0usize),
                ("commit", 1usize),
                ("compliant_hosts", 8usize),
                ("end_time", 12usize),
                ("failed_hosts", 10usize),
                ("host_info", 5usize),
                ("hosts", 6usize),
                ("non_compliant_hosts", 9usize),
                ("skipped_hosts", 11usize),
                ("software_commit", 2usize),
                ("summary", 3usize),
                ("validation_errors", 4usize),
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
                "cluster_status" if self.cluster_status.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cluster_status),
                    )
                }
                "cluster_status" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "commit" if self.commit.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.commit),
                    )
                }
                "commit" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "software_commit" if self.software_commit.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.software_commit),
                    )
                }
                "software_commit" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "summary" if self.summary.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.summary),
                    )
                }
                "summary" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "validation_errors" if self.validation_errors.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.validation_errors),
                    )
                }
                "validation_errors" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "host_info" if self.host_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host_info),
                    )
                }
                "host_info" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "hosts" if self.hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.hosts),
                    )
                }
                "hosts" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "cluster_solutions_result" if self.cluster_solutions_result.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.cluster_solutions_result,
                        ),
                    )
                }
                "cluster_solutions_result" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "compliant_hosts" if self.compliant_hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.compliant_hosts),
                    )
                }
                "compliant_hosts" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "non_compliant_hosts" if self.non_compliant_hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.non_compliant_hosts),
                    )
                }
                "non_compliant_hosts" => {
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
                "skipped_hosts" if self.skipped_hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.skipped_hosts),
                    )
                }
                "skipped_hosts" => {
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
            *self.midiserde_out = ::core::option::Option::Some(ClusterCompliance {
                cluster_status: self
                    .cluster_status
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                commit: self.commit.take().flatten(),
                software_commit: self
                    .software_commit
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                summary: self.summary.take().ok_or(::midiserde::protocol::Error)?,
                validation_errors: self.validation_errors.take().flatten(),
                host_info: self.host_info.take().ok_or(::midiserde::protocol::Error)?,
                hosts: self.hosts.take().ok_or(::midiserde::protocol::Error)?,
                cluster_solutions_result: self.cluster_solutions_result.take().flatten(),
                compliant_hosts: self
                    .compliant_hosts
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                non_compliant_hosts: self
                    .non_compliant_hosts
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
                end_time: self.end_time.take().ok_or(::midiserde::protocol::Error)?,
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
            "cluster_solutions_result",
            "cluster_status",
            "commit",
            "compliant_hosts",
            "end_time",
            "failed_hosts",
            "host_info",
            "hosts",
            "non_compliant_hosts",
            "skipped_hosts",
            "software_commit",
            "summary",
            "validation_errors",
        ];
        KEYS.binary_search(&midiserde_key3).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ClusterCompliance,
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
                1usize => self.midiserde_data.commit.is_some(),
                2usize => true,
                3usize => true,
                4usize => self.midiserde_data.validation_errors.is_some(),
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
                        ::std::borrow::Cow::Borrowed("cluster_status"),
                        &self.midiserde_data.cluster_status,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value13) = self
                        .midiserde_data
                        .commit
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("commit"),
                            midiserde_value13,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("software_commit"),
                        &self.midiserde_data.software_commit,
                    ))
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("summary"),
                        &self.midiserde_data.summary,
                    ))
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value14) = self
                        .midiserde_data
                        .validation_errors
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("validation_errors"),
                            midiserde_value14,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("host_info"),
                        &self.midiserde_data.host_info,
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
                7usize => self.midiserde_data.cluster_solutions_result.is_some(),
                8usize => true,
                9usize => true,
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
                        ::std::borrow::Cow::Borrowed("hosts"),
                        &self.midiserde_data.hosts,
                    ))
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value15) = self
                        .midiserde_data
                        .cluster_solutions_result
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("cluster_solutions_result"),
                            midiserde_value15,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("compliant_hosts"),
                        &self.midiserde_data.compliant_hosts,
                    ))
                }
                9usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("non_compliant_hosts"),
                        &self.midiserde_data.non_compliant_hosts,
                    ))
                }
                10usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("failed_hosts"),
                        &self.midiserde_data.failed_hosts,
                    ))
                }
                11usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("skipped_hosts"),
                        &self.midiserde_data.skipped_hosts,
                    ))
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready3(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            ::core::matches!(midiserde_index, 12usize)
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
                        ::std::borrow::Cow::Borrowed("end_time"),
                        &self.midiserde_data.end_time,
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
                if midiserde_index >= 13usize {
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
    impl ::midiserde::Serialize for ClusterCompliance {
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

impl ClusterCompliance {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        cluster_status: crate::api::esx::settings::clusters::configuration::cluster_compliance::Status,
        software_commit: impl Into<String>,
        summary: crate::api::vapi::std::LocalizableMessage,
        host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        hosts: ::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::configuration::HostResult>,
        compliant_hosts: Vec<String>,
        non_compliant_hosts: Vec<String>,
        failed_hosts: Vec<String>,
        skipped_hosts: Vec<String>,
        end_time: impl Into<String>,
    ) -> Self {
        Self {
            cluster_status,
            commit: None,
            software_commit: software_commit.into(),
            summary,
            validation_errors: None,
            host_info,
            hosts,
            cluster_solutions_result: None,
            compliant_hosts,
            non_compliant_hosts,
            failed_hosts,
            skipped_hosts,
            end_time: end_time.into(),
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The PrecheckResult schema contains properties that describe precheck status of applying the desired document to a group of hosts.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct ClusterPrecheckResult {
    /// Overall status of precheck on the cluster. Operation is successful when precheck is run on all hosts successfully and no validation or precheck errors are detected.
    ///
    /// Possible values:
    ///   - `RUNNING`: The task is in-progress.
    ///   - `OK`: The operation completed successfully.
    ///   - `OK_REVIEW_REQUIRED`: The operation completed successfully. There are one or more solutions whose results #SolutionPrecheckResult indicate that the remediation of the drift is a destructive operation. Such drifts are specified in #SolutionPrecheckResult#driftReviews property. The #DriftReview need to be provided in the ApplySpec to acknowledge the remediation of these drifts. If the #SolutionPrecheckResult#driftReviews returned by PreCheck API is not provided as input to ApplySpec, these drifts will not be remediated.
    ///
    /// This constant was added in __vSphere API 9.1.0.0__.
    ///   - `ERROR`: The operation failed with errors.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.ClusterPrecheckResult.Status*.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub status: crate::api::esx::settings::clusters::configuration::cluster_precheck_result::Status,
    /// This identifier refers to the commit action of importing the desired configuration document.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This field is s not set for a precheck of a draft configuration.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub commit: Option<String>,
    /// The current commit ID for the software associated with the cluster.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub software_commit: String,
    /// Precheck completion time.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub end_time: String,
    /// Summarizing precheck operation on the host and cluster.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub summary: crate::api::vapi::std::LocalizableMessage,
    /// Summarizing remediation stating number of hosts needing reboot and maintenance mode during remediation and number of precheck errors on host and cluster.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub remediation_summary: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Static notes to the user describing steps that will be taken during remediation.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub remediation_notes: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// This field represents the validation errors if the desired configuration specified is not valid.
    ///
    /// This property was added in __vSphere API 8.0.3.0__.
    ///
    /// This field is set if *Esx.Settings.Clusters.Configuration.ClusterPrecheckResult.Status* is ERROR due to validation errors.
    pub validation_errors: Option<Vec<crate::api::esx::settings::clusters::configuration::ValidationError>>,
    /// Map of host IDs to hostname
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `HostSystem`.
    pub host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
    /// Map of host IDs to their precheck results. If *Esx.Settings.Clusters.Configuration.ClusterPrecheckResult.status* is ERROR, This field will contain Validation errors or Host Impact and Health Check errors. If *Esx.Settings.Clusters.Configuration.ClusterPrecheckResult.status* is OK, This field will contain Impact and Health Check information.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `HostSystem`.
    pub host_precheck: ::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::configuration::HostPrecheckResult>,
    /// Map of Solution IDs to their precheck results.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `com.vmware.esx.settings.configuration.component`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `com.vmware.esx.settings.configuration.component`.
    pub solutions_precheck_result: Option<::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::configuration::SolutionPrecheckResult>>,
    /// Pre-constructed map of the EHP *Esx.Settings.CheckStatus* objects that caused the *Esx.Settings.Clusters.Configuration.ClusterPrecheckResult.Status.OK_REVIEW_REQUIRED* status, keyed by entity MoRef ID (host or cluster). Set whenever EHP health check failures contribute to the *Esx.Settings.Clusters.Configuration.ClusterPrecheckResult.Status.OK_REVIEW_REQUIRED* status. May be set simultaneously with *Esx.Settings.Clusters.Configuration.ClusterPrecheckResult.solutions_precheck_result* when drift reviews are also required; the two fields are independent and consumed separately by Apply. Each *Esx.Settings.CheckStatus* carries the fully localized check name, issue descriptions, and resolutions, so the UI can present them directly on the acknowledgement screen. The user can pass this field verbatim to ApplySpec#ignoredHealthCheckIssues to suppress the acknowledged *Esx.Settings.CheckStatus* entries during Apply. Apply is not gated on this field; if omitted, EHP still runs and surfaces the same issues as task notifications. At Apply time, a live *Esx.Settings.CheckStatus* is suppressed only if its check ID and all of its issue IDs are a subset of an acknowledged entry. New issues that appeared since acknowledgement are not suppressed.
    ///
    /// This property was added in __vSphere API 9.1.2.0__.
    ///
    /// Unset when precheck succeeded, or when there are no EHP failures.
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `ManagedEntity`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `ManagedEntity`.
    pub ignored_health_check_issues: Option<::std::collections::BTreeMap<String, Vec<crate::api::esx::settings::CheckStatus>>>,
    /// This field represents the precheck results on the cluster, if any one host in the cluster needs to be put in maintenance mode or to be rebooted.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This field is set if cluster prechecks are invoked.
    pub precheck_result: Option<crate::api::esx::settings::StatusInfo>,
    /// Hosts in this cluster where the precheck was successfully run.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub successful_hosts: Vec<String>,
    /// Hosts in this cluster where the precheck failed to run.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub failed_hosts: Vec<String>,
    /// Hosts in this cluster where the precheck was not tried because the host was disconnected.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub skipped_hosts: Vec<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ClusterPrecheckResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ClusterPrecheckResult> {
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
                    software_commit: ::core::option::Option::None,
                    end_time: ::core::option::Option::None,
                    summary: ::core::option::Option::None,
                    remediation_summary: ::core::option::Option::None,
                    remediation_notes: ::core::option::Option::None,
                    validation_errors: ::core::option::Option::None,
                    host_info: ::core::option::Option::None,
                    host_precheck: ::core::option::Option::None,
                    solutions_precheck_result: ::core::option::Option::None,
                    ignored_health_check_issues: ::core::option::Option::None,
                    precheck_result: ::core::option::Option::None,
                    successful_hosts: ::core::option::Option::None,
                    failed_hosts: ::core::option::Option::None,
                    skipped_hosts: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ClusterPrecheckResult>,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::cluster_precheck_result::Status,
        >,
        commit: ::core::option::Option<::core::option::Option<String>>,
        software_commit: ::core::option::Option<String>,
        end_time: ::core::option::Option<String>,
        summary: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        remediation_summary: ::core::option::Option<
            Vec<crate::api::vapi::std::LocalizableMessage>,
        >,
        remediation_notes: ::core::option::Option<
            Vec<crate::api::vapi::std::LocalizableMessage>,
        >,
        validation_errors: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::esx::settings::clusters::configuration::ValidationError>,
            >,
        >,
        host_info: ::core::option::Option<
            ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        >,
        host_precheck: ::core::option::Option<
            ::std::collections::BTreeMap<
                String,
                crate::api::esx::settings::clusters::configuration::HostPrecheckResult,
            >,
        >,
        solutions_precheck_result: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<
                    String,
                    crate::api::esx::settings::clusters::configuration::SolutionPrecheckResult,
                >,
            >,
        >,
        ignored_health_check_issues: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<
                    String,
                    Vec<crate::api::esx::settings::CheckStatus>,
                >,
            >,
        >,
        precheck_result: ::core::option::Option<
            ::core::option::Option<crate::api::esx::settings::StatusInfo>,
        >,
        successful_hosts: ::core::option::Option<Vec<String>>,
        failed_hosts: ::core::option::Option<Vec<String>>,
        skipped_hosts: ::core::option::Option<Vec<String>>,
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
                ("end_time", 3usize),
                ("failed_hosts", 14usize),
                ("host_info", 8usize),
                ("host_precheck", 9usize),
                ("ignored_health_check_issues", 11usize),
                ("precheck_result", 12usize),
                ("remediation_notes", 6usize),
                ("remediation_summary", 5usize),
                ("skipped_hosts", 15usize),
                ("software_commit", 2usize),
                ("solutions_precheck_result", 10usize),
                ("status", 0usize),
                ("successful_hosts", 13usize),
                ("summary", 4usize),
                ("validation_errors", 7usize),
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
                "software_commit" if self.software_commit.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.software_commit),
                    )
                }
                "software_commit" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "end_time" if self.end_time.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.end_time),
                    )
                }
                "end_time" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "summary" if self.summary.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.summary),
                    )
                }
                "summary" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "remediation_summary" if self.remediation_summary.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.remediation_summary),
                    )
                }
                "remediation_summary" => {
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
                "remediation_notes" if self.remediation_notes.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.remediation_notes),
                    )
                }
                "remediation_notes" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "validation_errors" if self.validation_errors.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.validation_errors),
                    )
                }
                "validation_errors" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "host_info" if self.host_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host_info),
                    )
                }
                "host_info" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "host_precheck" if self.host_precheck.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host_precheck),
                    )
                }
                "host_precheck" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "solutions_precheck_result" if self
                    .solutions_precheck_result
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.solutions_precheck_result,
                        ),
                    )
                }
                "solutions_precheck_result" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "ignored_health_check_issues" if self
                    .ignored_health_check_issues
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.ignored_health_check_issues,
                        ),
                    )
                }
                "ignored_health_check_issues" => {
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
                "precheck_result" if self.precheck_result.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.precheck_result),
                    )
                }
                "precheck_result" => {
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
                "skipped_hosts" if self.skipped_hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.skipped_hosts),
                    )
                }
                "skipped_hosts" => {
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
            *self.midiserde_out = ::core::option::Option::Some(ClusterPrecheckResult {
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                commit: self.commit.take().flatten(),
                software_commit: self
                    .software_commit
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                end_time: self.end_time.take().ok_or(::midiserde::protocol::Error)?,
                summary: self.summary.take().ok_or(::midiserde::protocol::Error)?,
                remediation_summary: self
                    .remediation_summary
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                remediation_notes: self
                    .remediation_notes
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                validation_errors: self.validation_errors.take().flatten(),
                host_info: self.host_info.take().ok_or(::midiserde::protocol::Error)?,
                host_precheck: self
                    .host_precheck
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                solutions_precheck_result: self
                    .solutions_precheck_result
                    .take()
                    .flatten(),
                ignored_health_check_issues: self
                    .ignored_health_check_issues
                    .take()
                    .flatten(),
                precheck_result: self.precheck_result.take().flatten(),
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
            "commit",
            "end_time",
            "failed_hosts",
            "host_info",
            "host_precheck",
            "ignored_health_check_issues",
            "precheck_result",
            "remediation_notes",
            "remediation_summary",
            "skipped_hosts",
            "software_commit",
            "solutions_precheck_result",
            "status",
            "successful_hosts",
            "summary",
            "validation_errors",
        ];
        KEYS.binary_search(&midiserde_key3).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ClusterPrecheckResult,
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
                1usize => self.midiserde_data.commit.is_some(),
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
                        ::std::borrow::Cow::Borrowed("status"),
                        &self.midiserde_data.status,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value16) = self
                        .midiserde_data
                        .commit
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("commit"),
                            midiserde_value16,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("software_commit"),
                        &self.midiserde_data.software_commit,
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
                        ::std::borrow::Cow::Borrowed("summary"),
                        &self.midiserde_data.summary,
                    ))
                }
                5usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("remediation_summary"),
                        &self.midiserde_data.remediation_summary,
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
                7usize => self.midiserde_data.validation_errors.is_some(),
                8usize => true,
                9usize => true,
                10usize => self.midiserde_data.solutions_precheck_result.is_some(),
                11usize => self.midiserde_data.ignored_health_check_issues.is_some(),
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
                        ::std::borrow::Cow::Borrowed("remediation_notes"),
                        &self.midiserde_data.remediation_notes,
                    ))
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value17) = self
                        .midiserde_data
                        .validation_errors
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("validation_errors"),
                            midiserde_value17,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("host_info"),
                        &self.midiserde_data.host_info,
                    ))
                }
                9usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("host_precheck"),
                        &self.midiserde_data.host_precheck,
                    ))
                }
                10usize => {
                    if let ::core::option::Option::Some(ref midiserde_value18) = self
                        .midiserde_data
                        .solutions_precheck_result
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("solutions_precheck_result"),
                            midiserde_value18,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                11usize => {
                    if let ::core::option::Option::Some(ref midiserde_value19) = self
                        .midiserde_data
                        .ignored_health_check_issues
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("ignored_health_check_issues"),
                            midiserde_value19,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready3(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                12usize => self.midiserde_data.precheck_result.is_some(),
                13usize => true,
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
                    if let ::core::option::Option::Some(ref midiserde_value20) = self
                        .midiserde_data
                        .precheck_result
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("precheck_result"),
                            midiserde_value20,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                13usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("successful_hosts"),
                        &self.midiserde_data.successful_hosts,
                    ))
                }
                14usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("failed_hosts"),
                        &self.midiserde_data.failed_hosts,
                    ))
                }
                15usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("skipped_hosts"),
                        &self.midiserde_data.skipped_hosts,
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
    impl ::midiserde::Serialize for ClusterPrecheckResult {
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

impl ClusterPrecheckResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        status: crate::api::esx::settings::clusters::configuration::cluster_precheck_result::Status,
        software_commit: impl Into<String>,
        end_time: impl Into<String>,
        summary: crate::api::vapi::std::LocalizableMessage,
        remediation_summary: Vec<crate::api::vapi::std::LocalizableMessage>,
        remediation_notes: Vec<crate::api::vapi::std::LocalizableMessage>,
        host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        host_precheck: ::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::configuration::HostPrecheckResult>,
        successful_hosts: Vec<String>,
        failed_hosts: Vec<String>,
        skipped_hosts: Vec<String>,
    ) -> Self {
        Self {
            status,
            commit: None,
            software_commit: software_commit.into(),
            end_time: end_time.into(),
            summary,
            remediation_summary,
            remediation_notes,
            validation_errors: None,
            host_info,
            host_precheck,
            solutions_precheck_result: None,
            ignored_health_check_issues: None,
            precheck_result: None,
            successful_hosts,
            failed_hosts,
            skipped_hosts,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Configuration.ComplianceInfo schema contains properties that describe the configuration drift between the desired document and the configurations on the ESXi host or cluster solution.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug, Default)]
pub struct ComplianceInfo {
    /// List of configuration drifts represented by *Esx.Settings.Clusters.Configuration.SettingCompliance*. Each describing a configuration whose value on ESXi host or cluster solution is different to that in the desired document
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This field is missing or `null` if there are no drifts to report in this category.
    pub sets: Option<Vec<crate::api::esx::settings::clusters::configuration::SettingCompliance>>,
    /// List of configuration drifts represented by *Esx.Settings.Clusters.Configuration.SettingCompliance*. Each describing a configuration that is present in the desired document but absent on the ESXi host or cluster solution.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This field is missing or `null` if there are no drifts to report in this category.
    pub adds: Option<Vec<crate::api::esx::settings::clusters::configuration::SettingCompliance>>,
    /// List of configuration drifts represented by *Esx.Settings.Clusters.Configuration.SettingCompliance*. Each describing a configuration that is present on the ESXi host or cluster solution but absent in the desired document.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This field is missing or `null` if there are no drifts to report in this category.
    pub deletes: Option<Vec<crate::api::esx::settings::clusters::configuration::SettingCompliance>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ComplianceInfo {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ComplianceInfo> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    sets: ::core::option::Option::None,
                    adds: ::core::option::Option::None,
                    deletes: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ComplianceInfo>,
        sets: ::core::option::Option<
            ::core::option::Option<
                Vec<
                    crate::api::esx::settings::clusters::configuration::SettingCompliance,
                >,
            >,
        >,
        adds: ::core::option::Option<
            ::core::option::Option<
                Vec<
                    crate::api::esx::settings::clusters::configuration::SettingCompliance,
                >,
            >,
        >,
        deletes: ::core::option::Option<
            ::core::option::Option<
                Vec<
                    crate::api::esx::settings::clusters::configuration::SettingCompliance,
                >,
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
                "sets" if self.sets.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.sets),
                    )
                }
                "sets" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "adds" if self.adds.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.adds),
                    )
                }
                "adds" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "deletes" if self.deletes.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.deletes),
                    )
                }
                "deletes" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(ComplianceInfo {
                sets: self.sets.take().flatten(),
                adds: self.adds.take().flatten(),
                deletes: self.deletes.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["adds", "deletes", "sets"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ComplianceInfo,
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
                0usize => self.midiserde_data.sets.is_some(),
                1usize => self.midiserde_data.adds.is_some(),
                2usize => self.midiserde_data.deletes.is_some(),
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
                        .sets
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("sets"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .adds
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("adds"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .deletes
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("deletes"),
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
    impl ::midiserde::Serialize for ComplianceInfo {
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

/// The Esx.Settings.Clusters.Configuration.CompositeId (@term Structure} contains information to identify a non-singleton configuration instance.
///
/// This schema was added in __vSphere API 9.1.0.0__.
#[derive(Debug, Default)]
pub struct CompositeId {
    /// Map of identifiers as specified in schema. keys are the property names and values are expected values for the property to define a matching configuration instance.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub identifiers: Option<::std::collections::BTreeMap<String, String>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for CompositeId {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<CompositeId> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    identifiers: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<CompositeId>,
        identifiers: ::core::option::Option<
            ::core::option::Option<::std::collections::BTreeMap<String, String>>,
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
                "identifiers" if self.identifiers.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.identifiers),
                    )
                }
                "identifiers" => {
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
            *self.midiserde_out = ::core::option::Option::Some(CompositeId {
                identifiers: self.identifiers.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["identifiers"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b CompositeId,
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
                0usize => self.midiserde_data.identifiers.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value1) = self
                        .midiserde_data
                        .identifiers
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("identifiers"),
                            midiserde_value1,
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
    impl ::midiserde::Serialize for CompositeId {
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

/// The Esx.Settings.Clusters.Configuration.ConfigurationSpec schema contains properties that describe the desired configuration that is associated with a cluster.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct ConfigurationSpec {
    /// Desired configuration document
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub spec: String,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ConfigurationSpec {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ConfigurationSpec> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    spec: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ConfigurationSpec>,
        spec: ::core::option::Option<String>,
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
                "spec" if self.spec.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.spec),
                    )
                }
                "spec" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(ConfigurationSpec {
                spec: self.spec.take().ok_or(::midiserde::protocol::Error)?,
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
        const KEYS: &[&::core::primitive::str] = &["spec"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ConfigurationSpec,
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
                        ::std::borrow::Cow::Borrowed("spec"),
                        &self.midiserde_data.spec,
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
    impl ::midiserde::Serialize for ConfigurationSpec {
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

impl ConfigurationSpec {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(spec: impl Into<String>) -> Self {
        Self {
            spec: spec.into(),
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Configuration.DependencyError schema contains details of the validation error caused by dependency between different properties in the configuration.
///
/// This schema was added in __vSphere API 8.0.2.0__.
#[derive(Debug)]
pub struct DependencyError {
    /// The dependency required by a union tag.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    pub required_value: String,
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// If set, it contains the current value of the dependency property.
    pub current_value: Option<String>,
    /// The possible values of the dependency property that are compatible with this property.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    pub possible_values: String,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for DependencyError {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<DependencyError> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    required_value: ::core::option::Option::None,
                    current_value: ::core::option::Option::None,
                    possible_values: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<DependencyError>,
        required_value: ::core::option::Option<String>,
        current_value: ::core::option::Option<::core::option::Option<String>>,
        possible_values: ::core::option::Option<String>,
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
                "required_value" if self.required_value.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.required_value),
                    )
                }
                "required_value" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "current_value" if self.current_value.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.current_value),
                    )
                }
                "current_value" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "possible_values" if self.possible_values.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.possible_values),
                    )
                }
                "possible_values" => {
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
            *self.midiserde_out = ::core::option::Option::Some(DependencyError {
                required_value: self
                    .required_value
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                current_value: self.current_value.take().flatten(),
                possible_values: self
                    .possible_values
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
            "current_value",
            "possible_values",
            "required_value",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b DependencyError,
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
                1usize => self.midiserde_data.current_value.is_some(),
                2usize => true,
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
                        ::std::borrow::Cow::Borrowed("required_value"),
                        &self.midiserde_data.required_value,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .current_value
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("current_value"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("possible_values"),
                        &self.midiserde_data.possible_values,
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
    impl ::midiserde::Serialize for DependencyError {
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

impl DependencyError {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(required_value: impl Into<String>, possible_values: impl Into<String>) -> Self {
        Self {
            required_value: required_value.into(),
            current_value: None,
            possible_values: possible_values.into(),
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The SchemaValidationError schema contains details of validation errors for a property.
///
/// This schema was added in __vSphere API 8.0.2.0__.
#[derive(Debug)]
pub struct DetailedValidationError {
    /// If this error is from a host-level validation performed during a precheck, the hosts that experienced this error will be added here.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub hosts: Option<Vec<String>>,
    /// A user-friendly description of the error.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    pub message: crate::api::vapi::std::LocalizableMessage,
    /// The type of error. Additional information may be set for some types of errors.
    ///
    /// Possible values:
    ///   - `GENERIC`: A generic error. Check the message property for more information.
    ///   - `ADDITIONAL_PROPERTY`: A property that is not specified in the schema was found.
    ///   - `INVALID_ENUM_OPTION`: The value of an enum property does not match one of the allowed values.
    ///   - `INVALID_TYPE`: The value of a property is not the expected type.
    ///   - `MAX_STRING_LENGTH`: The length of a string is larger than the maximum allowed.
    ///   - `MIN_STRING_LENGTH`: The length of a string is smaller than the minimum allowed.
    ///   - `MISSING_REQUIRED`: A required property is missing.
    ///   - `INVALID_UNION_TAG`: A property that is dependent on another property is invalid.
    ///   - `DUPLICATE_INSTANCE_ID`: An instance has an instance ID that was already used in another instance.
    ///   - `MAX_ARRAY_LENGTH`: The length of an array is larger than the maximum allowed.
    ///   - `MIN_ARRAY_LENGTH`: The length of an array is smaller than the minimum allowed.
    ///   - `MAX_VALUE`: The value of a numeric property is larger than the maximum allowed.
    ///   - `MIN_VALUE`: The value of a numeric property is smaller than the minimum allowed.
    ///   - `PATTERN_MISMATCH`: The value of a string property does not match the allowed pattern.
    ///   - `SCHEMA_NOT_FOUND`: A configuration was found for software that is not in the image associated with the cluster.
    ///   - `NULL_VALUE`: A property has a null value.
    ///   - `INVALID_DELETE_DEFAULT`: The property is only valid for mutable default configurations.
    ///   - `HOST_SPECIFIC_IN_PROFILE`: The property is host-specific, but was found in the profile section.
    ///   - `NOT_HOST_SPECIFIC`: The property is not host-specific, but was found in the host-specific section.
    ///   - `MISSING_INSTANCE_ID`: An instance does not have the required ID property.
    ///   - `EMPTY_PROPERTY`: An object or array property is empty.
    ///   - `KEY_IN_HOST_OVERRIDE`: The configuration exists in both host-override and host-specific sections.
    ///   - `PLACEHOLDER_FOUND`: The property contains a placeholder that must be replaced.
    ///   - `PROPERTY_NAME_MISMATCH`: A property name does not match the required pattern.
    ///   - `MISSING_REQUIRED_PROFILE_INSTANCE`: The host-specific configuration refers to an instance that does not exist in the profile section.
    ///   - `MISSING_REQUIRED_PROFILE_KEY`: The host-specific configuration refers to a configuration key that does not exist in the profile section.
    ///   - `HOST_SPECIFIC_KEY_IN_OVERRIDE`: A host-specific configuration was found in the host-override section.
    ///   - `UNION_CASE_WITHOUT_UNION_TAG`: A union-case property was provided, but the corresponding union tag property was not set.
    ///   - `MISSING_UNION_CASE`: A union-case property is missing when the corresponding union tag property is set.
    ///
    /// This constant was added in __vSphere API 9.1.0.0__.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType*.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    pub r#type: crate::api::esx::settings::clusters::configuration::detailed_validation_error::ErrorType,
    /// The pattern the property is required to match.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is one of *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.PATTERN_MISMATCH* or *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.PROPERTY_NAME_MISMATCH*.
    pub pattern: Option<String>,
    /// The expected type of the property.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.INVALID_TYPE*.
    pub expected_type: Option<String>,
    /// The instance ID that was duplicated or is missing from the profile section.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is one of *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.DUPLICATE_INSTANCE_ID* or *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.MISSING_REQUIRED_PROFILE_INSTANCE*.
    pub instance_id: Option<String>,
    /// The name of the property that holds the instance ID.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.MISSING_INSTANCE_ID*.
    pub property_name: Option<String>,
    /// The maximum length allowed for a string or array property.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is one of *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.MAX_STRING_LENGTH* or *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.MAX_ARRAY_LENGTH*.
    pub maximum_length: Option<i64>,
    /// The minimum length allowed for a string or array property.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is one of *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.MIN_STRING_LENGTH* or *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.MIN_ARRAY_LENGTH*.
    pub minimum_length: Option<i64>,
    /// The maximum allowed value for a property.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.MAX_VALUE*.
    pub maximum_value: Option<i64>,
    /// The minimum allowed value for a property.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.MIN_VALUE*.
    pub minimum_value: Option<i64>,
    /// The dependency required by a union tag.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is one of *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.INVALID_UNION_TAG* or *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.UNION_CASE_WITHOUT_UNION_TAG*.
    pub dependency_error: Option<crate::api::esx::settings::clusters::configuration::DependencyError>,
    /// For SCHEMA_NOT_FOUND errors, this will be the component portion of the unknown configuration.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.SCHEMA_NOT_FOUND*.
    pub component: Option<String>,
    /// For SCHEMA_NOT_FOUND errors, this will be the group portion of the unknown configuration.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.SCHEMA_NOT_FOUND*.
    pub group: Option<String>,
    /// For SCHEMA_NOT_FOUND errors, this will be the key portion of the unknown configuration.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.SCHEMA_NOT_FOUND*.
    pub key: Option<String>,
    /// The JSON-pointer to the configuration key in the profile section where the instance/key needs to be added.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is one of *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.MISSING_REQUIRED_PROFILE_INSTANCE* or *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.MISSING_REQUIRED_PROFILE_KEY*.
    pub path: Option<String>,
    /// The name of the required property that is missing from the profile section for this instance/key.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is one of *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.MISSING_REQUIRED_PROFILE_INSTANCE* or *Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType.MISSING_REQUIRED_PROFILE_KEY*.
    pub required_property: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for DetailedValidationError {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<DetailedValidationError> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    hosts: ::core::option::Option::None,
                    message: ::core::option::Option::None,
                    r#type: ::core::option::Option::None,
                    pattern: ::core::option::Option::None,
                    expected_type: ::core::option::Option::None,
                    instance_id: ::core::option::Option::None,
                    property_name: ::core::option::Option::None,
                    maximum_length: ::core::option::Option::None,
                    minimum_length: ::core::option::Option::None,
                    maximum_value: ::core::option::Option::None,
                    minimum_value: ::core::option::Option::None,
                    dependency_error: ::core::option::Option::None,
                    component: ::core::option::Option::None,
                    group: ::core::option::Option::None,
                    key: ::core::option::Option::None,
                    path: ::core::option::Option::None,
                    required_property: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<DetailedValidationError>,
        hosts: ::core::option::Option<::core::option::Option<Vec<String>>>,
        message: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        r#type: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::detailed_validation_error::ErrorType,
        >,
        pattern: ::core::option::Option<::core::option::Option<String>>,
        expected_type: ::core::option::Option<::core::option::Option<String>>,
        instance_id: ::core::option::Option<::core::option::Option<String>>,
        property_name: ::core::option::Option<::core::option::Option<String>>,
        maximum_length: ::core::option::Option<::core::option::Option<i64>>,
        minimum_length: ::core::option::Option<::core::option::Option<i64>>,
        maximum_value: ::core::option::Option<::core::option::Option<i64>>,
        minimum_value: ::core::option::Option<::core::option::Option<i64>>,
        dependency_error: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::clusters::configuration::DependencyError,
            >,
        >,
        component: ::core::option::Option<::core::option::Option<String>>,
        group: ::core::option::Option<::core::option::Option<String>>,
        key: ::core::option::Option<::core::option::Option<String>>,
        path: ::core::option::Option<::core::option::Option<String>>,
        required_property: ::core::option::Option<::core::option::Option<String>>,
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
                ("component", 12usize),
                ("dependency_error", 11usize),
                ("expected_type", 4usize),
                ("group", 13usize),
                ("hosts", 0usize),
                ("instance_id", 5usize),
                ("key", 14usize),
                ("maximum_length", 7usize),
                ("maximum_value", 9usize),
                ("message", 1usize),
                ("minimum_length", 8usize),
                ("minimum_value", 10usize),
                ("path", 15usize),
                ("pattern", 3usize),
                ("property_name", 6usize),
                ("required_property", 16usize),
                ("type", 2usize),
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
                "hosts" if self.hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.hosts),
                    )
                }
                "hosts" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "message" if self.message.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.message),
                    )
                }
                "message" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "type" if self.r#type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.r#type),
                    )
                }
                "type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "pattern" if self.pattern.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.pattern),
                    )
                }
                "pattern" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "expected_type" if self.expected_type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.expected_type),
                    )
                }
                "expected_type" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "instance_id" if self.instance_id.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.instance_id),
                    )
                }
                "instance_id" => {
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
                "property_name" if self.property_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.property_name),
                    )
                }
                "property_name" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "maximum_length" if self.maximum_length.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.maximum_length),
                    )
                }
                "maximum_length" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "minimum_length" if self.minimum_length.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.minimum_length),
                    )
                }
                "minimum_length" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "maximum_value" if self.maximum_value.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.maximum_value),
                    )
                }
                "maximum_value" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "minimum_value" if self.minimum_value.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.minimum_value),
                    )
                }
                "minimum_value" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "dependency_error" if self.dependency_error.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.dependency_error),
                    )
                }
                "dependency_error" => {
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
                "component" if self.component.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.component),
                    )
                }
                "component" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "group" if self.group.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.group),
                    )
                }
                "group" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "key" if self.key.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.key),
                    )
                }
                "key" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "path" if self.path.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.path),
                    )
                }
                "path" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "required_property" if self.required_property.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.required_property),
                    )
                }
                "required_property" => {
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
            *self.midiserde_out = ::core::option::Option::Some(DetailedValidationError {
                hosts: self.hosts.take().flatten(),
                message: self.message.take().ok_or(::midiserde::protocol::Error)?,
                r#type: self.r#type.take().ok_or(::midiserde::protocol::Error)?,
                pattern: self.pattern.take().flatten(),
                expected_type: self.expected_type.take().flatten(),
                instance_id: self.instance_id.take().flatten(),
                property_name: self.property_name.take().flatten(),
                maximum_length: self.maximum_length.take().flatten(),
                minimum_length: self.minimum_length.take().flatten(),
                maximum_value: self.maximum_value.take().flatten(),
                minimum_value: self.minimum_value.take().flatten(),
                dependency_error: self.dependency_error.take().flatten(),
                component: self.component.take().flatten(),
                group: self.group.take().flatten(),
                key: self.key.take().flatten(),
                path: self.path.take().flatten(),
                required_property: self.required_property.take().flatten(),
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
            "component",
            "dependency_error",
            "expected_type",
            "group",
            "hosts",
            "instance_id",
            "key",
            "maximum_length",
            "maximum_value",
            "message",
            "minimum_length",
            "minimum_value",
            "path",
            "pattern",
            "property_name",
            "required_property",
            "type",
        ];
        KEYS.binary_search(&midiserde_key3).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b DetailedValidationError,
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
                0usize => self.midiserde_data.hosts.is_some(),
                1usize => true,
                2usize => true,
                3usize => self.midiserde_data.pattern.is_some(),
                4usize => self.midiserde_data.expected_type.is_some(),
                5usize => self.midiserde_data.instance_id.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value17) = self
                        .midiserde_data
                        .hosts
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("hosts"),
                            midiserde_value17,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("message"),
                        &self.midiserde_data.message,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("type"),
                        &self.midiserde_data.r#type,
                    ))
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value18) = self
                        .midiserde_data
                        .pattern
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("pattern"),
                            midiserde_value18,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value19) = self
                        .midiserde_data
                        .expected_type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("expected_type"),
                            midiserde_value19,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value20) = self
                        .midiserde_data
                        .instance_id
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("instance_id"),
                            midiserde_value20,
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
                6usize => self.midiserde_data.property_name.is_some(),
                7usize => self.midiserde_data.maximum_length.is_some(),
                8usize => self.midiserde_data.minimum_length.is_some(),
                9usize => self.midiserde_data.maximum_value.is_some(),
                10usize => self.midiserde_data.minimum_value.is_some(),
                11usize => self.midiserde_data.dependency_error.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value21) = self
                        .midiserde_data
                        .property_name
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("property_name"),
                            midiserde_value21,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value22) = self
                        .midiserde_data
                        .maximum_length
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("maximum_length"),
                            midiserde_value22,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    if let ::core::option::Option::Some(ref midiserde_value23) = self
                        .midiserde_data
                        .minimum_length
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("minimum_length"),
                            midiserde_value23,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                9usize => {
                    if let ::core::option::Option::Some(ref midiserde_value24) = self
                        .midiserde_data
                        .maximum_value
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("maximum_value"),
                            midiserde_value24,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                10usize => {
                    if let ::core::option::Option::Some(ref midiserde_value25) = self
                        .midiserde_data
                        .minimum_value
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("minimum_value"),
                            midiserde_value25,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                11usize => {
                    if let ::core::option::Option::Some(ref midiserde_value26) = self
                        .midiserde_data
                        .dependency_error
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("dependency_error"),
                            midiserde_value26,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready3(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                12usize => self.midiserde_data.component.is_some(),
                13usize => self.midiserde_data.group.is_some(),
                14usize => self.midiserde_data.key.is_some(),
                15usize => self.midiserde_data.path.is_some(),
                16usize => self.midiserde_data.required_property.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value27) = self
                        .midiserde_data
                        .component
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("component"),
                            midiserde_value27,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                13usize => {
                    if let ::core::option::Option::Some(ref midiserde_value28) = self
                        .midiserde_data
                        .group
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("group"),
                            midiserde_value28,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                14usize => {
                    if let ::core::option::Option::Some(ref midiserde_value29) = self
                        .midiserde_data
                        .key
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("key"),
                            midiserde_value29,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                15usize => {
                    if let ::core::option::Option::Some(ref midiserde_value30) = self
                        .midiserde_data
                        .path
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("path"),
                            midiserde_value30,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                16usize => {
                    if let ::core::option::Option::Some(ref midiserde_value31) = self
                        .midiserde_data
                        .required_property
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("required_property"),
                            midiserde_value31,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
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
                if midiserde_index >= 17usize {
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
    impl ::midiserde::Serialize for DetailedValidationError {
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

impl DetailedValidationError {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(message: crate::api::vapi::std::LocalizableMessage, r#type: crate::api::esx::settings::clusters::configuration::detailed_validation_error::ErrorType) -> Self {
        Self {
            hosts: None,
            message,
            r#type,
            pattern: None,
            expected_type: None,
            instance_id: None,
            property_name: None,
            maximum_length: None,
            minimum_length: None,
            maximum_value: None,
            minimum_value: None,
            dependency_error: None,
            component: None,
            group: None,
            key: None,
            path: None,
            required_property: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Configuration.DraftImportResult schema contains properties that describe the result of importing the desired configuration for a cluster into a draft.
#[derive(Debug)]
pub struct DraftImportResult {
    /// Status of importing desired configuration.
    ///
    /// Possible values:
    ///   - `RUNNING`: The task is in-progress.
    ///   - `OK`: Desired configuration imported successfully.
    ///   - `ERROR`: Desired configuration import failed with error.
    ///   - `CANCELED`
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.DraftImportResult.Status*.
    pub status: crate::api::esx::settings::clusters::configuration::draft_import_result::Status,
    /// This identifier refers to the commit action of importing the desired configuration document. This identifier can be used in the apply API.
    ///
    /// This property is optional and it is only relevant when the value of status is *Esx.Settings.Clusters.Configuration.DraftImportResult.Status.OK*.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.draft`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    pub draft: Option<String>,
    /// Localized message describing the error encountered while importing desired configuration. The import operation will fail if the configuration document is an invalid JSON.
    ///
    /// This property is optional and it is only relevant when the value of status is *Esx.Settings.Clusters.Configuration.DraftImportResult.Status.ERROR*.
    pub error: Option<crate::api::vapi::std::LocalizableMessage>,
    /// Any issues found during the import are reported in this list.
    pub warnings: Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for DraftImportResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<DraftImportResult> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    status: ::core::option::Option::None,
                    draft: ::core::option::Option::None,
                    error: ::core::option::Option::None,
                    warnings: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<DraftImportResult>,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::draft_import_result::Status,
        >,
        draft: ::core::option::Option<::core::option::Option<String>>,
        error: ::core::option::Option<
            ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        >,
        warnings: ::core::option::Option<
            ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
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
                "draft" if self.draft.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.draft),
                    )
                }
                "draft" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error" if self.error.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error),
                    )
                }
                "error" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "warnings" if self.warnings.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.warnings),
                    )
                }
                "warnings" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(DraftImportResult {
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                draft: self.draft.take().flatten(),
                error: self.error.take().flatten(),
                warnings: self.warnings.take().flatten(),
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
            "draft",
            "error",
            "status",
            "warnings",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b DraftImportResult,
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
                1usize => self.midiserde_data.draft.is_some(),
                2usize => self.midiserde_data.error.is_some(),
                3usize => self.midiserde_data.warnings.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .draft
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("draft"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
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
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .warnings
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("warnings"),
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
    impl ::midiserde::Serialize for DraftImportResult {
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

impl DraftImportResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(status: crate::api::esx::settings::clusters::configuration::draft_import_result::Status) -> Self {
        Self {
            status,
            draft: None,
            error: None,
            warnings: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// Represents the drifts that need review.
///
/// This schema was added in __vSphere API 9.1.0.0__.
#[derive(Debug)]
pub struct DriftReview {
    /// Set of property paths for the configuration which has drift and needs review. This can either be the path of a drift in cluster config which start with profile, or a drift in host-specific or host-override.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub property_paths: Vec<String>,
    /// The policy provided by the solution.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub drift_review_policy: Option<crate::api::esx::settings::clusters::configuration::DriftReviewPolicy>,
    /// Notification that provides additional information about the drift.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub notification: Option<crate::api::esx::settings::Notification>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for DriftReview {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<DriftReview> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    property_paths: ::core::option::Option::None,
                    drift_review_policy: ::core::option::Option::None,
                    notification: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<DriftReview>,
        property_paths: ::core::option::Option<Vec<String>>,
        drift_review_policy: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::clusters::configuration::DriftReviewPolicy,
            >,
        >,
        notification: ::core::option::Option<
            ::core::option::Option<crate::api::esx::settings::Notification>,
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
                "property_paths" if self.property_paths.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.property_paths),
                    )
                }
                "property_paths" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "drift_review_policy" if self.drift_review_policy.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.drift_review_policy),
                    )
                }
                "drift_review_policy" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "notification" if self.notification.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.notification),
                    )
                }
                "notification" => {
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
            *self.midiserde_out = ::core::option::Option::Some(DriftReview {
                property_paths: self
                    .property_paths
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                drift_review_policy: self.drift_review_policy.take().flatten(),
                notification: self.notification.take().flatten(),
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
            "drift_review_policy",
            "notification",
            "property_paths",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b DriftReview,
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
                1usize => self.midiserde_data.drift_review_policy.is_some(),
                2usize => self.midiserde_data.notification.is_some(),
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
                        ::std::borrow::Cow::Borrowed("property_paths"),
                        &self.midiserde_data.property_paths,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .drift_review_policy
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("drift_review_policy"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .notification
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("notification"),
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
    impl ::midiserde::Serialize for DriftReview {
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

impl DriftReview {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(property_paths: Vec<String>) -> Self {
        Self {
            property_paths,
            drift_review_policy: None,
            notification: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The policy that is used to review the drift. The policy can have a number of options in possibleValues if the value type is set as enum and one of the options will be set in value and used in the solution apply operation. If the valueType is set as other value. The corresponding value field will be set.
///
/// This schema was added in __vSphere API 9.1.0.0__.
#[derive(Debug)]
pub struct DriftReviewPolicy {
    /// Possible values:
    ///   - `ENUM`
    ///   - `STRING`
    ///   - `LONG`
    ///   - `BOOLEAN`
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.DriftReviewPolicy.ValueType*.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub r#type: crate::api::esx::settings::clusters::configuration::drift_review_policy::ValueType,
    /// The name of the policy.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub name: String,
    /// A set of possible values.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Clusters.Configuration.DriftReviewPolicy.ValueType.ENUM*.
    pub possible_values: Option<Vec<String>>,
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is one of *Esx.Settings.Clusters.Configuration.DriftReviewPolicy.ValueType.ENUM* or *Esx.Settings.Clusters.Configuration.DriftReviewPolicy.ValueType.STRING*.
    pub value_string: Option<String>,
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Clusters.Configuration.DriftReviewPolicy.ValueType.LONG*.
    pub value_long: Option<i64>,
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of type is *Esx.Settings.Clusters.Configuration.DriftReviewPolicy.ValueType.BOOLEAN*.
    pub value_boolean: Option<bool>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for DriftReviewPolicy {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<DriftReviewPolicy> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    r#type: ::core::option::Option::None,
                    name: ::core::option::Option::None,
                    possible_values: ::core::option::Option::None,
                    value_string: ::core::option::Option::None,
                    value_long: ::core::option::Option::None,
                    value_boolean: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<DriftReviewPolicy>,
        r#type: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::drift_review_policy::ValueType,
        >,
        name: ::core::option::Option<String>,
        possible_values: ::core::option::Option<::core::option::Option<Vec<String>>>,
        value_string: ::core::option::Option<::core::option::Option<String>>,
        value_long: ::core::option::Option<::core::option::Option<i64>>,
        value_boolean: ::core::option::Option<::core::option::Option<bool>>,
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
                "name" if self.name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.name),
                    )
                }
                "name" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "possible_values" if self.possible_values.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.possible_values),
                    )
                }
                "possible_values" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "value_string" if self.value_string.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.value_string),
                    )
                }
                "value_string" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "value_long" if self.value_long.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.value_long),
                    )
                }
                "value_long" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "value_boolean" if self.value_boolean.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.value_boolean),
                    )
                }
                "value_boolean" => {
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
            *self.midiserde_out = ::core::option::Option::Some(DriftReviewPolicy {
                r#type: self.r#type.take().ok_or(::midiserde::protocol::Error)?,
                name: self.name.take().ok_or(::midiserde::protocol::Error)?,
                possible_values: self.possible_values.take().flatten(),
                value_string: self.value_string.take().flatten(),
                value_long: self.value_long.take().flatten(),
                value_boolean: self.value_boolean.take().flatten(),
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
            "name",
            "possible_values",
            "type",
            "value_boolean",
            "value_long",
            "value_string",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b DriftReviewPolicy,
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
                2usize => self.midiserde_data.possible_values.is_some(),
                3usize => self.midiserde_data.value_string.is_some(),
                4usize => self.midiserde_data.value_long.is_some(),
                5usize => self.midiserde_data.value_boolean.is_some(),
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
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("name"),
                        &self.midiserde_data.name,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .possible_values
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("possible_values"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .value_string
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("value_string"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .value_long
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("value_long"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .value_boolean
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("value_boolean"),
                            midiserde_value9,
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
    impl ::midiserde::Serialize for DriftReviewPolicy {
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

impl DriftReviewPolicy {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(r#type: crate::api::esx::settings::clusters::configuration::drift_review_policy::ValueType, name: impl Into<String>) -> Self {
        Self {
            r#type,
            name: name.into(),
            possible_values: None,
            value_string: None,
            value_long: None,
            value_boolean: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This Esx.Settings.Clusters.Configuration.ExportResult schema contains properties that describe the result of exporting configuration from the cluster.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct ExportResult {
    /// Configuration of the cluster encoded as JSON.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub config: String,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ExportResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ExportResult> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    config: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ExportResult>,
        config: ::core::option::Option<String>,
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
                "config" if self.config.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.config),
                    )
                }
                "config" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(ExportResult {
                config: self.config.take().ok_or(::midiserde::protocol::Error)?,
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
        const KEYS: &[&::core::primitive::str] = &["config"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ExportResult,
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
                        ::std::borrow::Cow::Borrowed("config"),
                        &self.midiserde_data.config,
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
    impl ::midiserde::Serialize for ExportResult {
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

impl ExportResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(config: impl Into<String>) -> Self {
        Self {
            config: config.into(),
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Configuration.HostCompliance schema contains properties that describe compliance information for the ESXi host on which the Check Compliance operation completed successfully.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct HostCompliance {
    /// This field indicates whether the ESXi host is compliant with the desired configuration specified in com.vmware.esx.settings_daemon.Configuration#CheckComplianceSpec. If COMPLIANT, no other information is available. If NON_COMPLAINT, drift information can be fetched from {#ComplianceInfo}
    ///
    /// Possible values:
    ///   - `COMPLIANT`: ESXi host is in compliance with Desired configuration.
    ///   - `NON_COMPLIANT`: ESXi host is not in compliance with Desired configuration.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.ComplianceStatus*.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub status: crate::api::esx::settings::clusters::configuration::ComplianceStatus,
    /// Settings compliance information generated by the CheckCompliance operation.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This property is optional and it is only relevant when the value of status is *Esx.Settings.Clusters.Configuration.ComplianceStatus.NON_COMPLIANT*.
    pub compliance_info: Option<crate::api::esx::settings::clusters::configuration::ComplianceInfo>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for HostCompliance {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<HostCompliance> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    status: ::core::option::Option::None,
                    compliance_info: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<HostCompliance>,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::ComplianceStatus,
        >,
        compliance_info: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::clusters::configuration::ComplianceInfo,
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
                "status" if self.status.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.status),
                    )
                }
                "status" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "compliance_info" if self.compliance_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.compliance_info),
                    )
                }
                "compliance_info" => {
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
            *self.midiserde_out = ::core::option::Option::Some(HostCompliance {
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                compliance_info: self.compliance_info.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["compliance_info", "status"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b HostCompliance,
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
                1usize => self.midiserde_data.compliance_info.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value2) = self
                        .midiserde_data
                        .compliance_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("compliance_info"),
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
    impl ::midiserde::Serialize for HostCompliance {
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

impl HostCompliance {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(status: crate::api::esx::settings::clusters::configuration::ComplianceStatus) -> Self {
        Self {
            status,
            compliance_info: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This Esx.Settings.Clusters.Configuration.HostPrecheckResult schema contains properties that describes the Precheck API result on a host.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct HostPrecheckResult {
    /// This field represents the status of the precheck request for this host. {link HostStatus#status} is ERROR or SKIPPED, if precheck was not completed on the host due to some error or if health checks failed. If precheck failed due to host validation errors, details are specified in *Esx.Settings.Clusters.Configuration.HostPrecheckResult.validation_errors*. If precheck failed due to generic error, details are specified in the *Esx.Settings.Clusters.Configuration.HostPrecheckResult.summary*. Health check result is specified in *Esx.Settings.Clusters.Configuration.HostPrecheckResult.precheck_result*.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub status: crate::api::esx::settings::clusters::configuration::HostStatus,
    /// Summarizing precheck operation on the host.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub summary: crate::api::vapi::std::LocalizableMessage,
    /// This field represents the validation errors if the desired configuration specified is not valid.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This field is set if #HostStatus#status is ERROR due to host returning validation errors.
    pub validation_errors: Option<Vec<crate::api::esx::settings::clusters::configuration::ValidationError>>,
    /// This field represents the impact on the host to reach the desired configuration state.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This field is set if there are no validation errors on the host. The *Esx.Settings.Clusters.Configuration.HostStatus.status* may be OK or ERROR.
    pub impact: Option<crate::api::esx::settings::clusters::configuration::ImpactInfo>,
    /// This field represents the health check results from the host, if the host needs to be put in maintenance mode or to be rebooted.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This field is set if there are not validation errors and health checks are run on the host. The *Esx.Settings.Clusters.Configuration.HostStatus.status* may be OK or ERROR.
    pub precheck_result: Option<crate::api::esx::settings::StatusInfo>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for HostPrecheckResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<HostPrecheckResult> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    status: ::core::option::Option::None,
                    summary: ::core::option::Option::None,
                    validation_errors: ::core::option::Option::None,
                    impact: ::core::option::Option::None,
                    precheck_result: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<HostPrecheckResult>,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::HostStatus,
        >,
        summary: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        validation_errors: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::esx::settings::clusters::configuration::ValidationError>,
            >,
        >,
        impact: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::clusters::configuration::ImpactInfo,
            >,
        >,
        precheck_result: ::core::option::Option<
            ::core::option::Option<crate::api::esx::settings::StatusInfo>,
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
                "summary" if self.summary.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.summary),
                    )
                }
                "summary" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "validation_errors" if self.validation_errors.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.validation_errors),
                    )
                }
                "validation_errors" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "impact" if self.impact.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.impact),
                    )
                }
                "impact" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "precheck_result" if self.precheck_result.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.precheck_result),
                    )
                }
                "precheck_result" => {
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
            *self.midiserde_out = ::core::option::Option::Some(HostPrecheckResult {
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                summary: self.summary.take().ok_or(::midiserde::protocol::Error)?,
                validation_errors: self.validation_errors.take().flatten(),
                impact: self.impact.take().flatten(),
                precheck_result: self.precheck_result.take().flatten(),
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
            "impact",
            "precheck_result",
            "status",
            "summary",
            "validation_errors",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b HostPrecheckResult,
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
                2usize => self.midiserde_data.validation_errors.is_some(),
                3usize => self.midiserde_data.impact.is_some(),
                4usize => self.midiserde_data.precheck_result.is_some(),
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
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("summary"),
                        &self.midiserde_data.summary,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .validation_errors
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("validation_errors"),
                            midiserde_value5,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .impact
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("impact"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .precheck_result
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("precheck_result"),
                            midiserde_value7,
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
    impl ::midiserde::Serialize for HostPrecheckResult {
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

impl HostPrecheckResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(status: crate::api::esx::settings::clusters::configuration::HostStatus, summary: crate::api::vapi::std::LocalizableMessage) -> Self {
        Self {
            status,
            summary,
            validation_errors: None,
            impact: None,
            precheck_result: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This Esx.Settings.Clusters.Configuration.HostResult schema contains properties that describe the result of the check compliance operation for an ESXi host and its cluster solutions.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct HostResult {
    /// This field represents the status of the check compliance operation. If status is OK, the result of operation can be retrieved from {#HostCompliance} {#Summary} field will summarize the status of the operation and if applicable, the specific error that occurred. Additionally, {#ValidationError} is populated if the operation fails due to host validation errors in desired document.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub host_status: crate::api::esx::settings::clusters::configuration::HostStatus,
    /// Summary of check compliance operation on the host.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub summary: crate::api::vapi::std::LocalizableMessage,
    /// List of validation errors returned by either the host or the cluster solutions for that host. This is only set for a specific HostStatus ERROR case.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This field is set only if the document fails to validate on the host.
    pub errors: Option<Vec<crate::api::esx::settings::clusters::configuration::ValidationError>>,
    /// This field provides compliance results for the host if the operation successfully completed on the host. That is, this field is populated only if HostStatus is OK.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This field is missing or `null` if check compliance could not be completed on the host.
    pub host_compliance: Option<crate::api::esx::settings::clusters::configuration::HostCompliance>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for HostResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<HostResult> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    host_status: ::core::option::Option::None,
                    summary: ::core::option::Option::None,
                    errors: ::core::option::Option::None,
                    host_compliance: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<HostResult>,
        host_status: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::HostStatus,
        >,
        summary: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        errors: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::esx::settings::clusters::configuration::ValidationError>,
            >,
        >,
        host_compliance: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::clusters::configuration::HostCompliance,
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
                "host_status" if self.host_status.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host_status),
                    )
                }
                "host_status" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "summary" if self.summary.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.summary),
                    )
                }
                "summary" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "errors" if self.errors.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.errors),
                    )
                }
                "errors" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "host_compliance" if self.host_compliance.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host_compliance),
                    )
                }
                "host_compliance" => {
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
            *self.midiserde_out = ::core::option::Option::Some(HostResult {
                host_status: self
                    .host_status
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                summary: self.summary.take().ok_or(::midiserde::protocol::Error)?,
                errors: self.errors.take().flatten(),
                host_compliance: self.host_compliance.take().flatten(),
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
            "errors",
            "host_compliance",
            "host_status",
            "summary",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b HostResult,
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
                2usize => self.midiserde_data.errors.is_some(),
                3usize => self.midiserde_data.host_compliance.is_some(),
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
                        ::std::borrow::Cow::Borrowed("host_status"),
                        &self.midiserde_data.host_status,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("summary"),
                        &self.midiserde_data.summary,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .errors
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("errors"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .host_compliance
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("host_compliance"),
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
    impl ::midiserde::Serialize for HostResult {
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

impl HostResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(host_status: crate::api::esx::settings::clusters::configuration::HostStatus, summary: crate::api::vapi::std::LocalizableMessage) -> Self {
        Self {
            host_status,
            summary,
            errors: None,
            host_compliance: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Configuration.HostStatus schema contains properties that describe the status of an operation.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct HostStatus {
    /// The status of the operation.
    ///
    /// Possible values:
    ///   - `OK`: The operation completed successfully.
    ///   - `PENDING`: The operation is pending.
    ///   - `RUNNING`: The operation is in progress.
    ///   - `RETRY_PENDING`: The operation is pending a retry.
    ///   - `SKIPPED`: The operation was skipped.
    ///   - `CANCELED`: The operation was canceled.
    ///   - `TIMED_OUT`: The operation timed out.
    ///   - `ERROR`: The operation encountered an unspecified error.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.HostStatus.Status*.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub status: crate::api::esx::settings::clusters::configuration::host_status::Status,
    /// Number of the performed attempts of the operation.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This field is missing or `null` if it is not applicable.
    pub attempts: Option<i64>,
    /// Number of the remaining attempts of the operation.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This field is missing or `null` if it is not applicable.
    pub remaining_retries: Option<i64>,
    /// Time when the operation started.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub start_time: String,
    /// Time when the operation completed.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub end_time: String,
    /// Notifications providing additional information about the status of the operation.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub notifications: crate::api::esx::settings::Notifications,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for HostStatus {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<HostStatus> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    status: ::core::option::Option::None,
                    attempts: ::core::option::Option::None,
                    remaining_retries: ::core::option::Option::None,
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
        midiserde_out: &'midiserde_a mut ::core::option::Option<HostStatus>,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::host_status::Status,
        >,
        attempts: ::core::option::Option<::core::option::Option<i64>>,
        remaining_retries: ::core::option::Option<::core::option::Option<i64>>,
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
                "attempts" if self.attempts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.attempts),
                    )
                }
                "attempts" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "remaining_retries" if self.remaining_retries.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.remaining_retries),
                    )
                }
                "remaining_retries" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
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
            *self.midiserde_out = ::core::option::Option::Some(HostStatus {
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                attempts: self.attempts.take().flatten(),
                remaining_retries: self.remaining_retries.take().flatten(),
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
            "attempts",
            "end_time",
            "notifications",
            "remaining_retries",
            "start_time",
            "status",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b HostStatus,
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
                1usize => self.midiserde_data.attempts.is_some(),
                2usize => self.midiserde_data.remaining_retries.is_some(),
                3usize => true,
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
                        ::std::borrow::Cow::Borrowed("status"),
                        &self.midiserde_data.status,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .attempts
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("attempts"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .remaining_retries
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("remaining_retries"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("start_time"),
                        &self.midiserde_data.start_time,
                    ))
                }
                4usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("end_time"),
                        &self.midiserde_data.end_time,
                    ))
                }
                5usize => {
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
    impl ::midiserde::Serialize for HostStatus {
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

impl HostStatus {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        status: crate::api::esx::settings::clusters::configuration::host_status::Status,
        start_time: impl Into<String>,
        end_time: impl Into<String>,
        notifications: crate::api::esx::settings::Notifications,
    ) -> Self {
        Self {
            status,
            attempts: None,
            remaining_retries: None,
            start_time: start_time.into(),
            end_time: end_time.into(),
            notifications,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This Esx.Settings.Clusters.Configuration.ImpactInfo schema contains properties that describes the Impact if the host is not compliant against the desired configuration.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct ImpactInfo {
    /// This field indicates the ESXi host impact or cluster solution impact on applying the desired configuration.
    ///
    /// Possible values:
    ///   - `NO_IMPACT`: Host has no impact.
    ///   - `MAINTENANCE_MODE_REQUIRED`: Host requires maintenance mode to reach the desired state.
    ///   - `REBOOT_REQUIRED`: Host requires reboot to reach the desired state.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.ImpactType*.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub impact: crate::api::esx::settings::clusters::configuration::ImpactType,
    /// This field represents the list of impact information describing the configuration changes needed on the host or for a cluster solution to reach the desired state.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub info: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ImpactInfo {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ImpactInfo> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    impact: ::core::option::Option::None,
                    info: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ImpactInfo>,
        impact: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::ImpactType,
        >,
        info: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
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
                "impact" if self.impact.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.impact),
                    )
                }
                "impact" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "info" if self.info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.info),
                    )
                }
                "info" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(ImpactInfo {
                impact: self.impact.take().ok_or(::midiserde::protocol::Error)?,
                info: self.info.take().ok_or(::midiserde::protocol::Error)?,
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
        const KEYS: &[&::core::primitive::str] = &["impact", "info"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ImpactInfo,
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
                        ::std::borrow::Cow::Borrowed("impact"),
                        &self.midiserde_data.impact,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("info"),
                        &self.midiserde_data.info,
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
    impl ::midiserde::Serialize for ImpactInfo {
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

impl ImpactInfo {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(impact: crate::api::esx::settings::clusters::configuration::ImpactType, info: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            impact,
            info,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This Esx.Settings.Clusters.Configuration.ImportResult schema contains properties that describe the result of importing a configuration document in the cluster.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct ImportResult {
    /// Possible values:
    ///   - `RUNNING`: The task is in-progress.
    ///   - `OK`
    ///   - `ERROR`
    ///   - `CANCELED`
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.ImportResult.Status*.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub status: crate::api::esx::settings::clusters::configuration::import_result::Status,
    /// This identifier refers to the commit action of importing the desired configuration document. This identifier can be used in the apply API.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This property is optional and it is only relevant when the value of status is *Esx.Settings.Clusters.Configuration.ImportResult.Status.OK*.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub commit: Option<String>,
    /// Lists all validation errors identified in the configuration document.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This is set when #success is false.
    pub errors: Option<Vec<crate::api::esx::settings::clusters::configuration::ValidationError>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ImportResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ImportResult> {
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
                    errors: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ImportResult>,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::import_result::Status,
        >,
        commit: ::core::option::Option<::core::option::Option<String>>,
        errors: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::esx::settings::clusters::configuration::ValidationError>,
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
                "errors" if self.errors.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.errors),
                    )
                }
                "errors" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(ImportResult {
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                commit: self.commit.take().flatten(),
                errors: self.errors.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["commit", "errors", "status"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ImportResult,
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
                1usize => self.midiserde_data.commit.is_some(),
                2usize => self.midiserde_data.errors.is_some(),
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
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .errors
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("errors"),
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
    impl ::midiserde::Serialize for ImportResult {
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

impl ImportResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(status: crate::api::esx::settings::clusters::configuration::import_result::Status) -> Self {
        Self {
            status,
            commit: None,
            errors: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Configuration.ImportSpec schema contains the desired configuration for a cluster and an optional short description of this version of the configuration.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct ImportSpec {
    /// The cluster configuration, encoded as JSON.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub config: String,
    /// A description of this version of the configuration.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub description: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ImportSpec {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ImportSpec> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    config: ::core::option::Option::None,
                    description: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ImportSpec>,
        config: ::core::option::Option<String>,
        description: ::core::option::Option<::core::option::Option<String>>,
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
                "config" if self.config.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.config),
                    )
                }
                "config" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "description" if self.description.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.description),
                    )
                }
                "description" => {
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
            *self.midiserde_out = ::core::option::Option::Some(ImportSpec {
                config: self.config.take().ok_or(::midiserde::protocol::Error)?,
                description: self.description.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["config", "description"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ImportSpec,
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
                1usize => self.midiserde_data.description.is_some(),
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
                        ::std::borrow::Cow::Borrowed("config"),
                        &self.midiserde_data.config,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value2) = self
                        .midiserde_data
                        .description
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("description"),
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
    impl ::midiserde::Serialize for ImportSpec {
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

impl ImportSpec {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(config: impl Into<String>) -> Self {
        Self {
            config: config.into(),
            description: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Configuration.Info schema defines the information about configuration commit.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct Info {
    /// Metadata about the configuration commit.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub metadata: crate::api::esx::settings::clusters::configuration::Metadata,
    /// A mapping of BIOS UUIDs for every host in the cluster to information about that host. The host-specific/host-override sections of the configuration use BIOS UUIDs to identify hosts, so this information can be useful to get details about hosts mentioned there.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
    /// Configuration specification associated with the commit, encoded as JSON.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub config: String,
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
                    metadata: ::core::option::Option::None,
                    host_info: ::core::option::Option::None,
                    config: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Info>,
        metadata: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::Metadata,
        >,
        host_info: ::core::option::Option<
            ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        >,
        config: ::core::option::Option<String>,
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
                "metadata" if self.metadata.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.metadata),
                    )
                }
                "metadata" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "host_info" if self.host_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host_info),
                    )
                }
                "host_info" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "config" if self.config.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.config),
                    )
                }
                "config" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                metadata: self.metadata.take().ok_or(::midiserde::protocol::Error)?,
                host_info: self.host_info.take().ok_or(::midiserde::protocol::Error)?,
                config: self.config.take().ok_or(::midiserde::protocol::Error)?,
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
        const KEYS: &[&::core::primitive::str] = &["config", "host_info", "metadata"];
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
                        ::std::borrow::Cow::Borrowed("metadata"),
                        &self.midiserde_data.metadata,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("host_info"),
                        &self.midiserde_data.host_info,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("config"),
                        &self.midiserde_data.config,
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
        metadata: crate::api::esx::settings::clusters::configuration::Metadata,
        host_info: ::std::collections::BTreeMap<String, crate::api::esx::settings::HostInfo>,
        config: impl Into<String>,
    ) -> Self {
        Self {
            metadata,
            host_info,
            config: config.into(),
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Configuration.Metadata schema defines the metadata information about configuration commit.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct Metadata {
    /// The identifier of the commit.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.esx.settings.commit`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.esx.settings.commit`.
    pub id: String,
    /// Author of the configuration commit.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub author: String,
    /// Creation time of the configuration commit.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub creation_time: String,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for Metadata {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Metadata> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    id: ::core::option::Option::None,
                    author: ::core::option::Option::None,
                    creation_time: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Metadata>,
        id: ::core::option::Option<String>,
        author: ::core::option::Option<String>,
        creation_time: ::core::option::Option<String>,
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
                "author" if self.author.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.author),
                    )
                }
                "author" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "creation_time" if self.creation_time.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.creation_time),
                    )
                }
                "creation_time" => {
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
            *self.midiserde_out = ::core::option::Option::Some(Metadata {
                id: self.id.take().ok_or(::midiserde::protocol::Error)?,
                author: self.author.take().ok_or(::midiserde::protocol::Error)?,
                creation_time: self
                    .creation_time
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
        const KEYS: &[&::core::primitive::str] = &["author", "creation_time", "id"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Metadata,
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
                        ::std::borrow::Cow::Borrowed("id"),
                        &self.midiserde_data.id,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("author"),
                        &self.midiserde_data.author,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("creation_time"),
                        &self.midiserde_data.creation_time,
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
    impl ::midiserde::Serialize for Metadata {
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

impl Metadata {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        id: impl Into<String>,
        author: impl Into<String>,
        creation_time: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            author: author.into(),
            creation_time: creation_time.into(),
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Configuration.ReferenceHostInfo schema contains properties that describe the host that was used as a reference for generating the schema.
///
/// This schema was added in __vSphere API 8.0.3.0__.
#[derive(Debug)]
pub struct ReferenceHostInfo {
    /// The current status of the reference host.
    ///
    /// Possible values:
    ///   - `OK`: The reference host is in the cluster and connected.
    ///   - `DISCONNECTED`: The reference host is in the cluster, but disconnected.
    ///   - `UNAVAILABLE`: There is no reference host or it is no longer in the cluster.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.ReferenceHostInfo.Status*.
    ///
    /// This property was added in __vSphere API 8.0.3.0__.
    pub status: crate::api::esx::settings::clusters::configuration::reference_host_info::Status,
    /// The ID of the reference host.
    ///
    /// This property was added in __vSphere API 8.0.3.0__.
    ///
    /// This property is optional and it is only relevant when the value of status is one of *Esx.Settings.Clusters.Configuration.ReferenceHostInfo.Status.OK* or *Esx.Settings.Clusters.Configuration.ReferenceHostInfo.Status.DISCONNECTED*.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `HostSystem`.
    pub host: Option<String>,
    /// The name of the reference host.
    ///
    /// This property was added in __vSphere API 8.0.3.0__.
    ///
    /// This property is optional and it is only relevant when the value of status is one of *Esx.Settings.Clusters.Configuration.ReferenceHostInfo.Status.OK* or *Esx.Settings.Clusters.Configuration.ReferenceHostInfo.Status.DISCONNECTED*.
    pub name: Option<String>,
    /// A summary of the reference host status.
    ///
    /// This property was added in __vSphere API 8.0.3.0__.
    pub summary: crate::api::vapi::std::LocalizableMessage,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ReferenceHostInfo {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ReferenceHostInfo> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    status: ::core::option::Option::None,
                    host: ::core::option::Option::None,
                    name: ::core::option::Option::None,
                    summary: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ReferenceHostInfo>,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::reference_host_info::Status,
        >,
        host: ::core::option::Option<::core::option::Option<String>>,
        name: ::core::option::Option<::core::option::Option<String>>,
        summary: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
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
                "host" if self.host.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host),
                    )
                }
                "host" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "name" if self.name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.name),
                    )
                }
                "name" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "summary" if self.summary.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.summary),
                    )
                }
                "summary" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(ReferenceHostInfo {
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                host: self.host.take().flatten(),
                name: self.name.take().flatten(),
                summary: self.summary.take().ok_or(::midiserde::protocol::Error)?,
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
        const KEYS: &[&::core::primitive::str] = &["host", "name", "status", "summary"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ReferenceHostInfo,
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
                1usize => self.midiserde_data.host.is_some(),
                2usize => self.midiserde_data.name.is_some(),
                3usize => true,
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
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .host
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("host"),
                            midiserde_value4,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .name
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("name"),
                            midiserde_value5,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("summary"),
                        &self.midiserde_data.summary,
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
    impl ::midiserde::Serialize for ReferenceHostInfo {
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

impl ReferenceHostInfo {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(status: crate::api::esx::settings::clusters::configuration::reference_host_info::Status, summary: crate::api::vapi::std::LocalizableMessage) -> Self {
        Self {
            status,
            host: None,
            name: None,
            summary,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Configuration.SchemaResult schema contains properties that describe the configuration schema associated with the cluster.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct SchemaResult {
    /// The source of this schema.
    ///
    /// Possible values:
    ///   - `IMAGE_PROFILE`: The schema was derived from a VLCM image profile.
    ///   - `HOST`: The schema was extracted from a reference host.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.SchemaResult.Source*.
    ///
    /// This property was added in __vSphere API 8.0.3.0__.
    ///
    /// This property is optional because it was added in a newer version than its parent node.
    pub source: Option<crate::api::esx::settings::clusters::configuration::schema_result::Source>,
    /// The configuration schema associated with the cluster.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub schema: String,
    /// If the source of this schema was a reference, this field will be populated with the current status of the host.
    ///
    /// This property was added in __vSphere API 8.0.3.0__.
    ///
    /// This property is optional and it is only relevant when the value of source is *Esx.Settings.Clusters.Configuration.SchemaResult.Source.HOST*.
    pub reference_host: Option<crate::api::esx::settings::clusters::configuration::ReferenceHostInfo>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for SchemaResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<SchemaResult> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    source: ::core::option::Option::None,
                    schema: ::core::option::Option::None,
                    reference_host: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<SchemaResult>,
        source: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::clusters::configuration::schema_result::Source,
            >,
        >,
        schema: ::core::option::Option<String>,
        reference_host: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::clusters::configuration::ReferenceHostInfo,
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
                "source" if self.source.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.source),
                    )
                }
                "source" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "schema" if self.schema.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.schema),
                    )
                }
                "schema" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "reference_host" if self.reference_host.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.reference_host),
                    )
                }
                "reference_host" => {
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
            *self.midiserde_out = ::core::option::Option::Some(SchemaResult {
                source: self.source.take().flatten(),
                schema: self.schema.take().ok_or(::midiserde::protocol::Error)?,
                reference_host: self.reference_host.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["reference_host", "schema", "source"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b SchemaResult,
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
                0usize => self.midiserde_data.source.is_some(),
                1usize => true,
                2usize => self.midiserde_data.reference_host.is_some(),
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
                        .source
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("source"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("schema"),
                        &self.midiserde_data.schema,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .reference_host
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("reference_host"),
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
    impl ::midiserde::Serialize for SchemaResult {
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

impl SchemaResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(schema: impl Into<String>) -> Self {
        Self {
            source: None,
            schema: schema.into(),
            reference_host: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Configuration.SettingCompliance schema contains properties that describe a drift in an ESXi host setting. This structure describes a change in configuration value(set) or addition of configuration or deletion of configuration. In addition this structure also describes error encountered in case realization of configuration fails. When used to describe addition or deletion of a setting, if the setting is an instance in an array without an instance ID, the whole instance object is populated in target or current, respectively. When used to describe a drift in primitive type, current and target values are populated when applicable.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct SettingCompliance {
    /// Full path to the setting within the desired document.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub path: String,
    /// A list of the display names for components of the value provided by *Esx.Settings.Clusters.Configuration.SettingCompliance.path* property.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This field is missing or `null` if the display names cannot be computed.
    pub display_path: Option<Vec<String>>,
    /// Value of setting on the ESXi host.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This field is missing or `null` if there is no host value to report.
    pub current: Option<String>,
    /// Value of setting in the desired document.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This field is missing or `null` if there is no value in the desired document to report.
    pub target: Option<String>,
    /// The data type of the property in document pointed by {#path}.
    ///
    /// Possible values:
    ///   - `PRIMITIVE`: The property in drift is of primitive data type.
    ///   - `OBJECT`: The property in drift is of type object.
    ///   - `ARRAY_OF_OBJECTS`: The property in drift is of array of object data type.
    ///   - `REFERENCE`: The drift is in reference configuration.
    ///   - `ARRAY_OF_PRIMITIVES`: The property in drift is of array of primitive data type.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.SettingCompliance.Type*.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This field is missing or `null` if the data type of the property is not available in the drift provided by the ESXi host.
    pub r#type: Option<crate::api::esx::settings::clusters::configuration::setting_compliance::Type>,
    /// Value of the reference configuration on the ESXi host encoded as JSON.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This field is missing or `null` if host does not have reference configuration.
    pub reference_current: Option<String>,
    /// Value of the reference configuration in the desired state encoded as JSON.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This field is missing or `null` if desired state does not have reference configuration.
    pub reference_target: Option<String>,
    /// This field contains an error message that describes the reason for the setting to be non compliant.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This field is missing or `null` if solution configuration is successfully realized.
    pub error: Option<crate::api::esx::settings::Notification>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for SettingCompliance {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<SettingCompliance> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    path: ::core::option::Option::None,
                    display_path: ::core::option::Option::None,
                    current: ::core::option::Option::None,
                    target: ::core::option::Option::None,
                    r#type: ::core::option::Option::None,
                    reference_current: ::core::option::Option::None,
                    reference_target: ::core::option::Option::None,
                    error: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<SettingCompliance>,
        path: ::core::option::Option<String>,
        display_path: ::core::option::Option<::core::option::Option<Vec<String>>>,
        current: ::core::option::Option<::core::option::Option<String>>,
        target: ::core::option::Option<::core::option::Option<String>>,
        r#type: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::clusters::configuration::setting_compliance::Type,
            >,
        >,
        reference_current: ::core::option::Option<::core::option::Option<String>>,
        reference_target: ::core::option::Option<::core::option::Option<String>>,
        error: ::core::option::Option<
            ::core::option::Option<crate::api::esx::settings::Notification>,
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
                ("current", 2usize),
                ("display_path", 1usize),
                ("error", 7usize),
                ("path", 0usize),
                ("reference_current", 5usize),
                ("reference_target", 6usize),
                ("target", 3usize),
                ("type", 4usize),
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
                "path" if self.path.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.path),
                    )
                }
                "path" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "display_path" if self.display_path.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.display_path),
                    )
                }
                "display_path" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "current" if self.current.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.current),
                    )
                }
                "current" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "target" if self.target.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.target),
                    )
                }
                "target" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "type" if self.r#type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.r#type),
                    )
                }
                "type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "reference_current" if self.reference_current.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.reference_current),
                    )
                }
                "reference_current" => {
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
                "reference_target" if self.reference_target.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.reference_target),
                    )
                }
                "reference_target" => {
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
            *self.midiserde_out = ::core::option::Option::Some(SettingCompliance {
                path: self.path.take().ok_or(::midiserde::protocol::Error)?,
                display_path: self.display_path.take().flatten(),
                current: self.current.take().flatten(),
                target: self.target.take().flatten(),
                r#type: self.r#type.take().flatten(),
                reference_current: self.reference_current.take().flatten(),
                reference_target: self.reference_target.take().flatten(),
                error: self.error.take().flatten(),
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
            "current",
            "display_path",
            "error",
            "path",
            "reference_current",
            "reference_target",
            "target",
            "type",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b SettingCompliance,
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
                1usize => self.midiserde_data.display_path.is_some(),
                2usize => self.midiserde_data.current.is_some(),
                3usize => self.midiserde_data.target.is_some(),
                4usize => self.midiserde_data.r#type.is_some(),
                5usize => self.midiserde_data.reference_current.is_some(),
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
                        ::std::borrow::Cow::Borrowed("path"),
                        &self.midiserde_data.path,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .display_path
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("display_path"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .current
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("current"),
                            midiserde_value9,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value10) = self
                        .midiserde_data
                        .target
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("target"),
                            midiserde_value10,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value11) = self
                        .midiserde_data
                        .r#type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("type"),
                            midiserde_value11,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .reference_current
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("reference_current"),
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
                6usize => self.midiserde_data.reference_target.is_some(),
                7usize => self.midiserde_data.error.is_some(),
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
                        .reference_target
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("reference_target"),
                            midiserde_value13,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value14) = self
                        .midiserde_data
                        .error
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error"),
                            midiserde_value14,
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
    impl ::midiserde::Serialize for SettingCompliance {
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

impl SettingCompliance {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            display_path: None,
            current: None,
            target: None,
            r#type: None,
            reference_current: None,
            reference_target: None,
            error: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// Represents the result of CheckCompliance operation for Cluster Solution configurations.
///
/// This schema was added in __vSphere API 9.1.0.0__.
#[derive(Debug)]
pub struct SolutionComplianceResult {
    /// Display name of Cluster Solution.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub display_name: crate::api::vapi::std::LocalizableMessage,
    /// This field indicates whether the Cluster Solution is compliant with the desired cluster configuration specified in #com.vmware.esx.settings.clusters.configuration.ConfigurationSpec. If COMPLIANT, no other information is available. If NON_COMPLAINT, drift information can be fetched from {#ComplianceInfo}
    ///
    /// Possible values:
    ///   - `COMPLIANT`: Solution is in compliance with Desired configuration.
    ///   - `NON_COMPLIANT`: Solution is not in compliance with Desired configuration.
    ///   - `ERROR`: Solution failed while checking for compliance.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.SolutionComplianceResult.ComplianceStatus*.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub status: crate::api::esx::settings::clusters::configuration::solution_compliance_result::ComplianceStatus,
    /// Settings compliance information generated by the CheckCompliance operation.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This field is set only when the *Esx.Settings.Clusters.Configuration.SolutionComplianceResult.status* is NON_COMPLAINT
    pub compliance_info: Option<crate::api::esx::settings::clusters::configuration::ComplianceInfo>,
    /// Map of host IDs to ComplianceInfo. Settings compliance information generated by the CheckCompliance operation for host-specific configurations of cluster solutions.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This field is set only when the *Esx.Settings.Clusters.Configuration.SolutionComplianceResult.status* is NON_COMPLAINT
    ///
    /// When clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `HostSystem`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `HostSystem`.
    pub host_compliance_info: Option<::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::configuration::ComplianceInfo>>,
    /// List of validation errors returned by the Cluster solution. This is only set for *Esx.Settings.Clusters.Configuration.SolutionComplianceResult.ComplianceStatus.ERROR* case.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This field is set only in case of solution plugin errors
    pub errors: Option<Vec<crate::api::esx::settings::clusters::configuration::ValidationError>>,
    /// Summarizing check compliance operation for the cluster solution.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub summary: crate::api::vapi::std::LocalizableMessage,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for SolutionComplianceResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor
    for MidiserdePlace<SolutionComplianceResult> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    display_name: ::core::option::Option::None,
                    status: ::core::option::Option::None,
                    compliance_info: ::core::option::Option::None,
                    host_compliance_info: ::core::option::Option::None,
                    errors: ::core::option::Option::None,
                    summary: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<
            SolutionComplianceResult,
        >,
        display_name: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::solution_compliance_result::ComplianceStatus,
        >,
        compliance_info: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::clusters::configuration::ComplianceInfo,
            >,
        >,
        host_compliance_info: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<
                    String,
                    crate::api::esx::settings::clusters::configuration::ComplianceInfo,
                >,
            >,
        >,
        errors: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::esx::settings::clusters::configuration::ValidationError>,
            >,
        >,
        summary: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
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
                "status" if self.status.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.status),
                    )
                }
                "status" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "compliance_info" if self.compliance_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.compliance_info),
                    )
                }
                "compliance_info" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "host_compliance_info" if self.host_compliance_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.host_compliance_info),
                    )
                }
                "host_compliance_info" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "errors" if self.errors.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.errors),
                    )
                }
                "errors" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "summary" if self.summary.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.summary),
                    )
                }
                "summary" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(SolutionComplianceResult {
                display_name: self
                    .display_name
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                compliance_info: self.compliance_info.take().flatten(),
                host_compliance_info: self.host_compliance_info.take().flatten(),
                errors: self.errors.take().flatten(),
                summary: self.summary.take().ok_or(::midiserde::protocol::Error)?,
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
            "compliance_info",
            "display_name",
            "errors",
            "host_compliance_info",
            "status",
            "summary",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b SolutionComplianceResult,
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
                2usize => self.midiserde_data.compliance_info.is_some(),
                3usize => self.midiserde_data.host_compliance_info.is_some(),
                4usize => self.midiserde_data.errors.is_some(),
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
                        ::std::borrow::Cow::Borrowed("display_name"),
                        &self.midiserde_data.display_name,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("status"),
                        &self.midiserde_data.status,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .compliance_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("compliance_info"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .host_compliance_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("host_compliance_info"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .errors
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("errors"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("summary"),
                        &self.midiserde_data.summary,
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
    impl ::midiserde::Serialize for SolutionComplianceResult {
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

impl SolutionComplianceResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        display_name: crate::api::vapi::std::LocalizableMessage,
        status: crate::api::esx::settings::clusters::configuration::solution_compliance_result::ComplianceStatus,
        summary: crate::api::vapi::std::LocalizableMessage,
    ) -> Self {
        Self {
            display_name,
            status,
            compliance_info: None,
            host_compliance_info: None,
            errors: None,
            summary,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This Esx.Settings.Clusters.Configuration.SolutionPrecheckResult schema contains properties that describes the Precheck API result for a cluster solution.
///
/// This schema was added in __vSphere API 9.1.0.0__.
#[derive(Debug)]
pub struct SolutionPrecheckResult {
    /// Overall solution precheck status for the cluster solution. Operation is successful when precheck is run for cluster solution successfully with no validation or precheck errors.
    ///
    /// Possible values:
    ///   - `RUNNING`: The task is in-progress.
    ///   - `OK`: The operation completed successfully.
    ///   - `OK_REVIEW_REQUIRED`: The operation completed successfully. There are one or more solutions whose results #SolutionPrecheckResult indicate that the remediation of the drift is a destructive operation. Such drifts are specified in #SolutionPrecheckResult#driftReviews property. The #DriftReview need to be provided in the ApplySpec to acknowledge the remediation of these drifts. If the #SolutionPrecheckResult#driftReviews returned by PreCheck API is not provided as input to ApplySpec, these drifts will not be remediated.
    ///
    /// This constant was added in __vSphere API 9.1.0.0__.
    ///   - `ERROR`: The operation failed with errors.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.ClusterPrecheckResult.Status*.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub status: crate::api::esx::settings::clusters::configuration::cluster_precheck_result::Status,
    /// Display name of Cluster Solution.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub display_name: crate::api::vapi::std::LocalizableMessage,
    /// Summarizing precheck operation for the cluster solution.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub summary: crate::api::vapi::std::LocalizableMessage,
    /// This field contains the impact information for a cluster solution to reach the desired configuration state. It shall also contain the errors set during impact operation.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This field is set if there are no validation errors for cluster solution. The *Esx.Settings.Clusters.Configuration.SolutionPrecheckResult.status* may be OK or ERROR.
    pub notifications: Option<crate::api::esx::settings::Notifications>,
    /// This field contains the drifts that need review from the user before apply.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub drift_reviews: Option<Vec<crate::api::esx::settings::clusters::configuration::DriftReview>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for SolutionPrecheckResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<SolutionPrecheckResult> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    status: ::core::option::Option::None,
                    display_name: ::core::option::Option::None,
                    summary: ::core::option::Option::None,
                    notifications: ::core::option::Option::None,
                    drift_reviews: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<SolutionPrecheckResult>,
        status: ::core::option::Option<
            crate::api::esx::settings::clusters::configuration::cluster_precheck_result::Status,
        >,
        display_name: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        summary: ::core::option::Option<crate::api::vapi::std::LocalizableMessage>,
        notifications: ::core::option::Option<
            ::core::option::Option<crate::api::esx::settings::Notifications>,
        >,
        drift_reviews: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::esx::settings::clusters::configuration::DriftReview>,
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
                "status" if self.status.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.status),
                    )
                }
                "status" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "display_name" if self.display_name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.display_name),
                    )
                }
                "display_name" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "summary" if self.summary.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.summary),
                    )
                }
                "summary" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "notifications" if self.notifications.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.notifications),
                    )
                }
                "notifications" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "drift_reviews" if self.drift_reviews.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.drift_reviews),
                    )
                }
                "drift_reviews" => {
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
            *self.midiserde_out = ::core::option::Option::Some(SolutionPrecheckResult {
                status: self.status.take().ok_or(::midiserde::protocol::Error)?,
                display_name: self
                    .display_name
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                summary: self.summary.take().ok_or(::midiserde::protocol::Error)?,
                notifications: self.notifications.take().flatten(),
                drift_reviews: self.drift_reviews.take().flatten(),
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
            "display_name",
            "drift_reviews",
            "notifications",
            "status",
            "summary",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b SolutionPrecheckResult,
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
                3usize => self.midiserde_data.notifications.is_some(),
                4usize => self.midiserde_data.drift_reviews.is_some(),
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
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("display_name"),
                        &self.midiserde_data.display_name,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("summary"),
                        &self.midiserde_data.summary,
                    ))
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value5) = self
                        .midiserde_data
                        .notifications
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("notifications"),
                            midiserde_value5,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value6) = self
                        .midiserde_data
                        .drift_reviews
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("drift_reviews"),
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
    impl ::midiserde::Serialize for SolutionPrecheckResult {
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

impl SolutionPrecheckResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        status: crate::api::esx::settings::clusters::configuration::cluster_precheck_result::Status,
        display_name: crate::api::vapi::std::LocalizableMessage,
        summary: crate::api::vapi::std::LocalizableMessage,
    ) -> Self {
        Self {
            status,
            display_name,
            summary,
            notifications: None,
            drift_reviews: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Clusters.Configuration.ValidationError schema contains properties that describes a validation error in the configuration.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct ValidationError {
    /// Full path to the configuration or the property within the configuration which was found to be invalid.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub path: String,
    /// A list of the display names for components of *Esx.Settings.Clusters.Configuration.ValidationError.path* property.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This field is missing or `null` if the display names cannot be computed.
    pub display_path: Option<Vec<String>>,
    /// Localized error message describing the validation error.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub messages: Vec<crate::api::vapi::std::LocalizableMessage>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ValidationError {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ValidationError> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    path: ::core::option::Option::None,
                    display_path: ::core::option::Option::None,
                    messages: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ValidationError>,
        path: ::core::option::Option<String>,
        display_path: ::core::option::Option<::core::option::Option<Vec<String>>>,
        messages: ::core::option::Option<Vec<crate::api::vapi::std::LocalizableMessage>>,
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
                "path" if self.path.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.path),
                    )
                }
                "path" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "display_path" if self.display_path.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.display_path),
                    )
                }
                "display_path" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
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
            *self.midiserde_out = ::core::option::Option::Some(ValidationError {
                path: self.path.take().ok_or(::midiserde::protocol::Error)?,
                display_path: self.display_path.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["display_path", "messages", "path"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ValidationError,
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
                1usize => self.midiserde_data.display_path.is_some(),
                2usize => true,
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
                        ::std::borrow::Cow::Borrowed("path"),
                        &self.midiserde_data.path,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .display_path
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("display_path"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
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
    impl ::midiserde::Serialize for ValidationError {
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

impl ValidationError {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(path: impl Into<String>, messages: Vec<crate::api::vapi::std::LocalizableMessage>) -> Self {
        Self {
            path: path.into(),
            display_path: None,
            messages,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// This Esx.Settings.Clusters.Configuration.ValidationResult schema contains properties that describe the result of validating a configuration document.
///
/// This schema was added in __vSphere API 8.0.1.0__.
#[derive(Debug)]
pub struct ValidationResult {
    /// This boolean flag indicates whether the configuration document validated successfully with no validation errors.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    pub valid: bool,
    /// Lists all validation errors identified in the configuration document.
    ///
    /// This property was added in __vSphere API 8.0.1.0__.
    ///
    /// This is set when *Esx.Settings.Clusters.Configuration.ValidationResult.valid* is false.
    pub errors: Option<Vec<crate::api::esx::settings::clusters::configuration::ValidationError>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ValidationResult {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ValidationResult> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    valid: ::core::option::Option::None,
                    errors: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ValidationResult>,
        valid: ::core::option::Option<bool>,
        errors: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::esx::settings::clusters::configuration::ValidationError>,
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
                "valid" if self.valid.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.valid),
                    )
                }
                "valid" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "errors" if self.errors.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.errors),
                    )
                }
                "errors" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(ValidationResult {
                valid: self.valid.take().ok_or(::midiserde::protocol::Error)?,
                errors: self.errors.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["errors", "valid"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ValidationResult,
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
                1usize => self.midiserde_data.errors.is_some(),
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
                        ::std::borrow::Cow::Borrowed("valid"),
                        &self.midiserde_data.valid,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value2) = self
                        .midiserde_data
                        .errors
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("errors"),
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
    impl ::midiserde::Serialize for ValidationResult {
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

impl ValidationResult {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(valid: bool) -> Self {
        Self {
            valid,
            errors: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

