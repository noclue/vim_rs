// Auto-generated data structures

/// The Esx.Settings.Defaults.Clusters.Policies.Apply.ConfiguredPolicySpec schema contains properties that describe the policies configured to be used when the software and configuration specification documents are applied to ESXi clusters.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug, Default)]
pub struct ConfiguredPolicySpec {
    /// What action is to be taken if entering maintenance mode fails on a given host of the cluster.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, configured value would be unset.
    pub failure_action: Option<crate::api::esx::settings::defaults::clusters::policies::apply::FailureAction>,
    /// Specifies what should be done to the power state of the VM before entering maintenance mode.
    ///
    /// Possible values:
    ///   - `POWER_OFF_VMS`: Power off VMs before entering maintenance mode.
    ///   - `SUSPEND_VMS`: Suspend VMs before entering maintenance mode
    ///   - `DO_NOT_CHANGE_VMS_POWER_STATE`: Do not change the VM power state
    ///   - `SUSPEND_VMS_TO_MEMORY`: Suspend VMs to Memory before entering maintenance mode
    ///
    /// This constant was added in __vSphere API 7.0.2.0__.
    ///
    ///
    /// For more information see: *Esx.Settings.Defaults.Clusters.Policies.Apply.ConfiguredPolicySpec.PreRemediationPowerAction*.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, configured value would be unset.
    pub pre_remediation_power_action: Option<crate::api::esx::settings::defaults::clusters::policies::apply::configured_policy_spec::PreRemediationPowerAction>,
    /// Enable Quick Boot during remediation in the cluster.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, configured value would be unset.
    pub enable_quick_boot: Option<bool>,
    /// Disable DPM on the cluster.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, configured value would be unset.
    pub disable_dpm: Option<bool>,
    /// Disable HA Admission control on the cluster.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, configured value would be unset.
    pub disable_hac: Option<bool>,
    /// Evacuate powered off/suspended VMs when attempting maintenance mode.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, configured value would be unset.
    pub evacuate_offline_vms: Option<bool>,
    /// Enforce HCL validation, when applicable, to prevent remediation if hardware compatibility issues are found.
    ///
    /// This property was added in __vSphere API 7.0.1.0__.
    ///
    /// If missing or `null`, hardware compatibility issues will not prevent remediation.  This field will be deprecated in the future. It is recommended to set the corresponding field in *Esx.Settings.Defaults.Clusters.Policies.Apply.ConfiguredPolicySpec.software_policy_spec* instead. 
    pub enforce_hcl_validation: Option<bool>,
    /// Enable parallel remediation of hosts in maintenance mode. Set max hosts when applicable.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, parallel remediation will not happen.  This field will be deprecated in the future. It is recommended to set the corresponding field in *Esx.Settings.Defaults.Clusters.Policies.Apply.ConfiguredPolicySpec.software_policy_spec* instead. 
    pub parallel_remediation_action: Option<crate::api::esx::settings::defaults::clusters::policies::apply::ParallelRemediationAction>,
    /// Enforce quick patch on the cluster for images that support it.
    ///
    /// This property was added in __vSphere API 8.0.3.0__.
    ///
    /// If missing or `null`, configured value would be unset. This field will be deprecated in the future. It is recommended to set Apply.ConfiguredPolicySpec.softwarePolicySpec#livePatchAction instead, which contains additional Live Patch modes. Only one of these two fields should be set. When this field is set to true, Apply.ConfiguredPolicySpec.softwarePolicySpec.livePatchAction#livePatchMode will be set to com.vmware.esx.settings.ClusterLivePatchAction.LivePatchMode#ENFORCE_LIVE_PATCH automatically. When this field is set to false, Apply.ConfiguredPolicySpec.softwarePolicySpec.livePatchAction#livePatchMode will be set to com.vmware.esx.settings.ClusterLivePatchAction.LivePatchMode#DISABLE_LIVE_PATCH automatically.
    pub enforce_quick_patch: Option<bool>,
    /// Software-specific policy settings applicable to the *POST /esx/settings/clusters/{cluster}/software?action=apply* API.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null`, software-specific policy values will be unset.
    pub software_policy_spec: Option<crate::api::esx::settings::ClusterSoftwarePolicySpec>,
    /// Configure settings applicable to the *POST /esx/settings/clusters/{cluster}/configuration?action=apply* API.
    ///
    /// This property was added in __vSphere API 8.0.3.0__.
    ///
    /// If missing or `null`, configured values will be unset.
    pub config_manager_policy_spec: Option<crate::api::esx::settings::clusters::policies::ConfigManagerPolicySpec>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ConfiguredPolicySpec {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ConfiguredPolicySpec> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    failure_action: ::core::option::Option::None,
                    pre_remediation_power_action: ::core::option::Option::None,
                    enable_quick_boot: ::core::option::Option::None,
                    disable_dpm: ::core::option::Option::None,
                    disable_hac: ::core::option::Option::None,
                    evacuate_offline_vms: ::core::option::Option::None,
                    enforce_hcl_validation: ::core::option::Option::None,
                    parallel_remediation_action: ::core::option::Option::None,
                    enforce_quick_patch: ::core::option::Option::None,
                    software_policy_spec: ::core::option::Option::None,
                    config_manager_policy_spec: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ConfiguredPolicySpec>,
        failure_action: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::defaults::clusters::policies::apply::FailureAction,
            >,
        >,
        pre_remediation_power_action: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::defaults::clusters::policies::apply::configured_policy_spec::PreRemediationPowerAction,
            >,
        >,
        enable_quick_boot: ::core::option::Option<::core::option::Option<bool>>,
        disable_dpm: ::core::option::Option<::core::option::Option<bool>>,
        disable_hac: ::core::option::Option<::core::option::Option<bool>>,
        evacuate_offline_vms: ::core::option::Option<::core::option::Option<bool>>,
        enforce_hcl_validation: ::core::option::Option<::core::option::Option<bool>>,
        parallel_remediation_action: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::defaults::clusters::policies::apply::ParallelRemediationAction,
            >,
        >,
        enforce_quick_patch: ::core::option::Option<::core::option::Option<bool>>,
        software_policy_spec: ::core::option::Option<
            ::core::option::Option<crate::api::esx::settings::ClusterSoftwarePolicySpec>,
        >,
        config_manager_policy_spec: ::core::option::Option<
            ::core::option::Option<
                crate::api::esx::settings::clusters::policies::ConfigManagerPolicySpec,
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
                ("config_manager_policy_spec", 10usize),
                ("disable_dpm", 3usize),
                ("disable_hac", 4usize),
                ("enable_quick_boot", 2usize),
                ("enforce_hcl_validation", 6usize),
                ("enforce_quick_patch", 8usize),
                ("evacuate_offline_vms", 5usize),
                ("failure_action", 0usize),
                ("parallel_remediation_action", 7usize),
                ("pre_remediation_power_action", 1usize),
                ("software_policy_spec", 9usize),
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
                "failure_action" if self.failure_action.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.failure_action),
                    )
                }
                "failure_action" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "pre_remediation_power_action" if self
                    .pre_remediation_power_action
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.pre_remediation_power_action,
                        ),
                    )
                }
                "pre_remediation_power_action" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "enable_quick_boot" if self.enable_quick_boot.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.enable_quick_boot),
                    )
                }
                "enable_quick_boot" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "disable_dpm" if self.disable_dpm.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.disable_dpm),
                    )
                }
                "disable_dpm" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "disable_hac" if self.disable_hac.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.disable_hac),
                    )
                }
                "disable_hac" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "evacuate_offline_vms" if self.evacuate_offline_vms.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.evacuate_offline_vms),
                    )
                }
                "evacuate_offline_vms" => {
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
                "enforce_hcl_validation" if self.enforce_hcl_validation.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.enforce_hcl_validation),
                    )
                }
                "enforce_hcl_validation" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "parallel_remediation_action" if self
                    .parallel_remediation_action
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.parallel_remediation_action,
                        ),
                    )
                }
                "parallel_remediation_action" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "enforce_quick_patch" if self.enforce_quick_patch.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.enforce_quick_patch),
                    )
                }
                "enforce_quick_patch" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "software_policy_spec" if self.software_policy_spec.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.software_policy_spec),
                    )
                }
                "software_policy_spec" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "config_manager_policy_spec" if self
                    .config_manager_policy_spec
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.config_manager_policy_spec,
                        ),
                    )
                }
                "config_manager_policy_spec" => {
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
            *self.midiserde_out = ::core::option::Option::Some(ConfiguredPolicySpec {
                failure_action: self.failure_action.take().flatten(),
                pre_remediation_power_action: self
                    .pre_remediation_power_action
                    .take()
                    .flatten(),
                enable_quick_boot: self.enable_quick_boot.take().flatten(),
                disable_dpm: self.disable_dpm.take().flatten(),
                disable_hac: self.disable_hac.take().flatten(),
                evacuate_offline_vms: self.evacuate_offline_vms.take().flatten(),
                enforce_hcl_validation: self.enforce_hcl_validation.take().flatten(),
                parallel_remediation_action: self
                    .parallel_remediation_action
                    .take()
                    .flatten(),
                enforce_quick_patch: self.enforce_quick_patch.take().flatten(),
                software_policy_spec: self.software_policy_spec.take().flatten(),
                config_manager_policy_spec: self
                    .config_manager_policy_spec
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
        midiserde_key2: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "config_manager_policy_spec",
            "disable_dpm",
            "disable_hac",
            "enable_quick_boot",
            "enforce_hcl_validation",
            "enforce_quick_patch",
            "evacuate_offline_vms",
            "failure_action",
            "parallel_remediation_action",
            "pre_remediation_power_action",
            "software_policy_spec",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ConfiguredPolicySpec,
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
                0usize => self.midiserde_data.failure_action.is_some(),
                1usize => self.midiserde_data.pre_remediation_power_action.is_some(),
                2usize => self.midiserde_data.enable_quick_boot.is_some(),
                3usize => self.midiserde_data.disable_dpm.is_some(),
                4usize => self.midiserde_data.disable_hac.is_some(),
                5usize => self.midiserde_data.evacuate_offline_vms.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value11) = self
                        .midiserde_data
                        .failure_action
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("failure_action"),
                            midiserde_value11,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .pre_remediation_power_action
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("pre_remediation_power_action"),
                            midiserde_value12,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value13) = self
                        .midiserde_data
                        .enable_quick_boot
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("enable_quick_boot"),
                            midiserde_value13,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value14) = self
                        .midiserde_data
                        .disable_dpm
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("disable_dpm"),
                            midiserde_value14,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value15) = self
                        .midiserde_data
                        .disable_hac
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("disable_hac"),
                            midiserde_value15,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value16) = self
                        .midiserde_data
                        .evacuate_offline_vms
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("evacuate_offline_vms"),
                            midiserde_value16,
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
                6usize => self.midiserde_data.enforce_hcl_validation.is_some(),
                7usize => self.midiserde_data.parallel_remediation_action.is_some(),
                8usize => self.midiserde_data.enforce_quick_patch.is_some(),
                9usize => self.midiserde_data.software_policy_spec.is_some(),
                10usize => self.midiserde_data.config_manager_policy_spec.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value17) = self
                        .midiserde_data
                        .enforce_hcl_validation
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("enforce_hcl_validation"),
                            midiserde_value17,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value18) = self
                        .midiserde_data
                        .parallel_remediation_action
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("parallel_remediation_action"),
                            midiserde_value18,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    if let ::core::option::Option::Some(ref midiserde_value19) = self
                        .midiserde_data
                        .enforce_quick_patch
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("enforce_quick_patch"),
                            midiserde_value19,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                9usize => {
                    if let ::core::option::Option::Some(ref midiserde_value20) = self
                        .midiserde_data
                        .software_policy_spec
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("software_policy_spec"),
                            midiserde_value20,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                10usize => {
                    if let ::core::option::Option::Some(ref midiserde_value21) = self
                        .midiserde_data
                        .config_manager_policy_spec
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("config_manager_policy_spec"),
                            midiserde_value21,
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
                if midiserde_index >= 11usize {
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
    impl ::midiserde::Serialize for ConfiguredPolicySpec {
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

/// The Esx.Settings.Defaults.Clusters.Policies.Apply.FailureAction schema contains properties that describe the actions to be taken when entering maintenance mode fails on a single host within the cluster.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug)]
pub struct FailureAction {
    /// What action (Action) is to be taken if entering maintenance mode fails on a single host within the cluster.
    ///
    /// Possible values:
    ///   - `FAIL`: Fail the apply operation
    ///   - `RETRY`: Retry the task *Esx.Settings.Defaults.Clusters.Policies.Apply.FailureAction.retry_count* number of times on the failed host after *Esx.Settings.Defaults.Clusters.Policies.Apply.FailureAction.retry_delay*.
    ///
    ///
    /// For more information see: *Esx.Settings.Defaults.Clusters.Policies.Apply.FailureAction.Action*.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    pub action: crate::api::esx::settings::defaults::clusters::policies::apply::failure_action::Action,
    /// Time to wait to retry the failed operation in seconds.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of action is *Esx.Settings.Defaults.Clusters.Policies.Apply.FailureAction.Action.RETRY*.
    pub retry_delay: Option<i64>,
    /// Number of times to retry the failed operation.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of action is *Esx.Settings.Defaults.Clusters.Policies.Apply.FailureAction.Action.RETRY*.
    pub retry_count: Option<i64>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for FailureAction {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<FailureAction> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    action: ::core::option::Option::None,
                    retry_delay: ::core::option::Option::None,
                    retry_count: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<FailureAction>,
        action: ::core::option::Option<
            crate::api::esx::settings::defaults::clusters::policies::apply::failure_action::Action,
        >,
        retry_delay: ::core::option::Option<::core::option::Option<i64>>,
        retry_count: ::core::option::Option<::core::option::Option<i64>>,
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
                "action" if self.action.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.action),
                    )
                }
                "action" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "retry_delay" if self.retry_delay.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.retry_delay),
                    )
                }
                "retry_delay" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "retry_count" if self.retry_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.retry_count),
                    )
                }
                "retry_count" => {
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
            *self.midiserde_out = ::core::option::Option::Some(FailureAction {
                action: self.action.take().ok_or(::midiserde::protocol::Error)?,
                retry_delay: self.retry_delay.take().flatten(),
                retry_count: self.retry_count.take().flatten(),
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
            "action",
            "retry_count",
            "retry_delay",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b FailureAction,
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
                1usize => self.midiserde_data.retry_delay.is_some(),
                2usize => self.midiserde_data.retry_count.is_some(),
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
                        ::std::borrow::Cow::Borrowed("action"),
                        &self.midiserde_data.action,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .retry_delay
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("retry_delay"),
                            midiserde_value3,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value4) = self
                        .midiserde_data
                        .retry_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("retry_count"),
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
    impl ::midiserde::Serialize for FailureAction {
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

impl FailureAction {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(action: crate::api::esx::settings::defaults::clusters::policies::apply::failure_action::Action) -> Self {
        Self {
            action,
            retry_delay: None,
            retry_count: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Esx.Settings.Defaults.Clusters.Policies.Apply.ParallelRemediationAction schema contains properties that provide settings to remediate multiple hosts of a cluster in parallel.  This schema will be deprecated in the future. It is recommended to use *Esx.Settings.ClusterParallelRemediationAction* instead. 
///
/// This schema was added in __vSphere API 8.0.0.1__.
#[derive(Debug)]
pub struct ParallelRemediationAction {
    /// Enable parallel remediation for hosts in maintenance mode within a cluster.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    pub enabled: bool,
    /// Maximum number of hosts that can be remediated in parallel Setting *Esx.Settings.Defaults.Clusters.Policies.Apply.ParallelRemediationAction.max_hosts* does not guarantee maxHosts to be remediated in parallel.
    ///
    /// This property was added in __vSphere API 8.0.0.1__.
    ///
    /// If missing or `null`, number of hosts that can be remediated in parallel would be set to maximum number of hosts supported per cluster.
    pub max_hosts: Option<i64>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ParallelRemediationAction {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor
    for MidiserdePlace<ParallelRemediationAction> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    enabled: ::core::option::Option::None,
                    max_hosts: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<
            ParallelRemediationAction,
        >,
        enabled: ::core::option::Option<bool>,
        max_hosts: ::core::option::Option<::core::option::Option<i64>>,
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
                "enabled" if self.enabled.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.enabled),
                    )
                }
                "enabled" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "max_hosts" if self.max_hosts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.max_hosts),
                    )
                }
                "max_hosts" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(ParallelRemediationAction {
                enabled: self.enabled.take().ok_or(::midiserde::protocol::Error)?,
                max_hosts: self.max_hosts.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["enabled", "max_hosts"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ParallelRemediationAction,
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
                1usize => self.midiserde_data.max_hosts.is_some(),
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
                        ::std::borrow::Cow::Borrowed("enabled"),
                        &self.midiserde_data.enabled,
                    ))
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value2) = self
                        .midiserde_data
                        .max_hosts
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("max_hosts"),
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
    impl ::midiserde::Serialize for ParallelRemediationAction {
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

impl ParallelRemediationAction {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            max_hosts: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

