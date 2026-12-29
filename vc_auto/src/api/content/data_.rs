// Auto-generated data structures

/// The Content.ConfigurationModel schema defines the global settings of the Content Library Service.
#[derive(Debug, Default)]
pub struct ConfigurationModel {
    /// Whether automatic synchronization is enabled. 
    ///
    ///  When automatic synchronization is enabled, the Content Library Service will automatically synchronize all subscribed libraries on a daily basis. Subscribed libraries with the *Content.ConfigurationModel.automatic_sync_enabled* flag turned on will be synchronized every hour between *Content.ConfigurationModel.automatic_sync_start_hour* and *Content.ConfigurationModel.automatic_sync_stop_hour*. 
    ///
    ///  The default value is true.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub automatic_sync_enabled: Option<bool>,
    /// The setting for the *Content.ConfigurationModel.automatic_sync_enabled*, which includes *Content.ConfigurationSetting.reboot_required*, *Content.ConfigurationSetting.constraints*, etc.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub automatic_sync_enabled_setting: Option<crate::api::content::ConfigurationSetting>,
    /// The hour at which the automatic synchronization will start. This value is between 0 (midnight) and 23 inclusive. 
    ///
    ///  The default value is 20.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub automatic_sync_start_hour: Option<i64>,
    /// The setting for the *Content.ConfigurationModel.automatic_sync_start_hour*, which includes *Content.ConfigurationSetting.reboot_required*, *Content.ConfigurationSetting.constraints*, etc.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub automatic_sync_start_hour_setting: Option<crate::api::content::ConfigurationSetting>,
    /// The hour at which the automatic synchronization will stop. Any active synchronization operation will continue to run, however no new synchronization operations will be triggered after the stop hour. This value is between 0 (midnight) and 23 inclusive. 
    ///
    ///  The default value is 7.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub automatic_sync_stop_hour: Option<i64>,
    /// The setting for the *Content.ConfigurationModel.automatic_sync_stop_hour*, which includes *Content.ConfigurationSetting.reboot_required*, *Content.ConfigurationSetting.constraints*, etc.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub automatic_sync_stop_hour_setting: Option<crate::api::content::ConfigurationSetting>,
    /// The maximum allowed number of library items to synchronize concurrently from remote libraries. This must be a positive number. The service may not be able to guarantee the requested concurrency if there is no available capacity. 
    ///
    ///  This setting is global across all subscribed libraries. The default value is 5.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub maximum_concurrent_item_syncs: Option<i64>,
    /// The setting for the *Content.ConfigurationModel.maximum_concurrent_item_syncs*, which includes *Content.ConfigurationSetting.reboot_required*, *Content.ConfigurationSetting.constraints*, etc.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub maximum_concurrent_item_syncs_setting: Option<crate::api::content::ConfigurationSetting>,
    /// The interval in minutes between two consequent automatic synchronization of all subscribed content libraries within the automatic synchronization window defined by *Content.ConfigurationModel.automatic_sync_start_hour* and *Content.ConfigurationModel.automatic_sync_stop_hour*. 
    ///
    ///  The default value is 240 minutes.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub automatic_sync_refresh_interval: Option<i64>,
    /// The setting for the *Content.ConfigurationModel.automatic_sync_refresh_interval*, which includes *Content.ConfigurationSetting.reboot_required*, *Content.ConfigurationSetting.constraints*, etc.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub automatic_sync_refresh_interval_setting: Option<crate::api::content::ConfigurationSetting>,
    /// The interval in seconds after some automatic synchronization settings are changed and before the Content Library Service applies the settings. The automatic synchronization settings include *Content.ConfigurationModel.automatic_sync_refresh_interval*, *Content.ConfigurationModel.automatic_sync_start_hour* and *Content.ConfigurationModel.automatic_sync_start_hour*. Measured in seconds. 
    ///
    ///  The default value is 600 seconds. This setting requires restart of the content library service to take effect when changed.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub automatic_sync_setting_refresh_interval: Option<i64>,
    /// The setting for the *Content.ConfigurationModel.automatic_sync_setting_refresh_interval*, which includes *Content.ConfigurationSetting.reboot_required*, *Content.ConfigurationSetting.constraints*, etc.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub automatic_sync_setting_refresh_interval_setting: Option<crate::api::content::ConfigurationSetting>,
    /// Maximum Bandwidth usage threshold in Mbps across all transfers handled by the Content Library Service. 
    ///
    ///  The default value is 0 Mbit/s which means unlimited bandwidth.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub transfer_throttling_bandwidth_total: Option<i64>,
    /// The setting for the *Content.ConfigurationModel.transfer_throttling_bandwidth_total*, which includes *Content.ConfigurationSetting.reboot_required*, *Content.ConfigurationSetting.constraints*, etc.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub transfer_throttling_bandwidth_total_setting: Option<crate::api::content::ConfigurationSetting>,
    /// Maximum concurrent NFC transfers limit per ESXi host. This setting controls how many concurrent NFC sessions can be opened to a single ESXi host during transfers. Each file being transferred uses a single NFC connection. 
    ///
    ///  This limit is shared across content library workflows requiring NFC transfers such as OVF template deployments, uploading or downloading an item, sync etc. The default value is 8.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub transfer_nfc_max_concurrent_transfers_per_host: Option<i64>,
    /// The setting for the *Content.ConfigurationModel.transfer_nfc_max_concurrent_transfers_per_host*, which includes *Content.ConfigurationSetting.reboot_required*, *Content.ConfigurationSetting.constraints*, etc.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub transfer_nfc_max_concurrent_transfers_per_host_setting: Option<crate::api::content::ConfigurationSetting>,
    /// Maximum number of concurrent transfers that is allowed to transfer priority files by the Content Library Service. Currently priority files include OVF descriptor file. 
    ///
    ///  The default value is 5. This setting requires restart of the content library service to take effect when changed.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub priority_transfer_threads_pool_size: Option<i64>,
    /// The setting for the *Content.ConfigurationModel.priority_transfer_threads_pool_size*, which includes *Content.ConfigurationSetting.reboot_required*, *Content.ConfigurationSetting.constraints*, etc.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub priority_transfer_threads_pool_size_setting: Option<crate::api::content::ConfigurationSetting>,
    /// Maximum number of concurrent transfers that is allowed to transfer non-priority files by the Content Library Service. 
    ///
    ///  The default value is 20. This setting requires restart of the content library service to take effect when changed.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub transfer_threads_pool_size: Option<i64>,
    /// The setting for the *Content.ConfigurationModel.transfer_threads_pool_size*, which includes *Content.ConfigurationSetting.reboot_required*, *Content.ConfigurationSetting.constraints*, etc.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub transfer_threads_pool_size_setting: Option<crate::api::content::ConfigurationSetting>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ConfigurationModel {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ConfigurationModel> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    automatic_sync_enabled: ::core::option::Option::None,
                    automatic_sync_enabled_setting: ::core::option::Option::None,
                    automatic_sync_start_hour: ::core::option::Option::None,
                    automatic_sync_start_hour_setting: ::core::option::Option::None,
                    automatic_sync_stop_hour: ::core::option::Option::None,
                    automatic_sync_stop_hour_setting: ::core::option::Option::None,
                    maximum_concurrent_item_syncs: ::core::option::Option::None,
                    maximum_concurrent_item_syncs_setting: ::core::option::Option::None,
                    automatic_sync_refresh_interval: ::core::option::Option::None,
                    automatic_sync_refresh_interval_setting: ::core::option::Option::None,
                    automatic_sync_setting_refresh_interval: ::core::option::Option::None,
                    automatic_sync_setting_refresh_interval_setting: ::core::option::Option::None,
                    transfer_throttling_bandwidth_total: ::core::option::Option::None,
                    transfer_throttling_bandwidth_total_setting: ::core::option::Option::None,
                    transfer_nfc_max_concurrent_transfers_per_host: ::core::option::Option::None,
                    transfer_nfc_max_concurrent_transfers_per_host_setting: ::core::option::Option::None,
                    priority_transfer_threads_pool_size: ::core::option::Option::None,
                    priority_transfer_threads_pool_size_setting: ::core::option::Option::None,
                    transfer_threads_pool_size: ::core::option::Option::None,
                    transfer_threads_pool_size_setting: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ConfigurationModel>,
        automatic_sync_enabled: ::core::option::Option<::core::option::Option<bool>>,
        automatic_sync_enabled_setting: ::core::option::Option<
            ::core::option::Option<crate::api::content::ConfigurationSetting>,
        >,
        automatic_sync_start_hour: ::core::option::Option<::core::option::Option<i64>>,
        automatic_sync_start_hour_setting: ::core::option::Option<
            ::core::option::Option<crate::api::content::ConfigurationSetting>,
        >,
        automatic_sync_stop_hour: ::core::option::Option<::core::option::Option<i64>>,
        automatic_sync_stop_hour_setting: ::core::option::Option<
            ::core::option::Option<crate::api::content::ConfigurationSetting>,
        >,
        maximum_concurrent_item_syncs: ::core::option::Option<
            ::core::option::Option<i64>,
        >,
        maximum_concurrent_item_syncs_setting: ::core::option::Option<
            ::core::option::Option<crate::api::content::ConfigurationSetting>,
        >,
        automatic_sync_refresh_interval: ::core::option::Option<
            ::core::option::Option<i64>,
        >,
        automatic_sync_refresh_interval_setting: ::core::option::Option<
            ::core::option::Option<crate::api::content::ConfigurationSetting>,
        >,
        automatic_sync_setting_refresh_interval: ::core::option::Option<
            ::core::option::Option<i64>,
        >,
        automatic_sync_setting_refresh_interval_setting: ::core::option::Option<
            ::core::option::Option<crate::api::content::ConfigurationSetting>,
        >,
        transfer_throttling_bandwidth_total: ::core::option::Option<
            ::core::option::Option<i64>,
        >,
        transfer_throttling_bandwidth_total_setting: ::core::option::Option<
            ::core::option::Option<crate::api::content::ConfigurationSetting>,
        >,
        transfer_nfc_max_concurrent_transfers_per_host: ::core::option::Option<
            ::core::option::Option<i64>,
        >,
        transfer_nfc_max_concurrent_transfers_per_host_setting: ::core::option::Option<
            ::core::option::Option<crate::api::content::ConfigurationSetting>,
        >,
        priority_transfer_threads_pool_size: ::core::option::Option<
            ::core::option::Option<i64>,
        >,
        priority_transfer_threads_pool_size_setting: ::core::option::Option<
            ::core::option::Option<crate::api::content::ConfigurationSetting>,
        >,
        transfer_threads_pool_size: ::core::option::Option<::core::option::Option<i64>>,
        transfer_threads_pool_size_setting: ::core::option::Option<
            ::core::option::Option<crate::api::content::ConfigurationSetting>,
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
                ("automatic_sync_enabled", 0usize),
                ("automatic_sync_enabled_setting", 1usize),
                ("automatic_sync_refresh_interval", 8usize),
                ("automatic_sync_refresh_interval_setting", 9usize),
                ("automatic_sync_setting_refresh_interval", 10usize),
                ("automatic_sync_setting_refresh_interval_setting", 11usize),
                ("automatic_sync_start_hour", 2usize),
                ("automatic_sync_start_hour_setting", 3usize),
                ("automatic_sync_stop_hour", 4usize),
                ("automatic_sync_stop_hour_setting", 5usize),
                ("maximum_concurrent_item_syncs", 6usize),
                ("maximum_concurrent_item_syncs_setting", 7usize),
                ("priority_transfer_threads_pool_size", 16usize),
                ("priority_transfer_threads_pool_size_setting", 17usize),
                ("transfer_nfc_max_concurrent_transfers_per_host", 14usize),
                ("transfer_nfc_max_concurrent_transfers_per_host_setting", 15usize),
                ("transfer_threads_pool_size", 18usize),
                ("transfer_threads_pool_size_setting", 19usize),
                ("transfer_throttling_bandwidth_total", 12usize),
                ("transfer_throttling_bandwidth_total_setting", 13usize),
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
                "automatic_sync_enabled" if self.automatic_sync_enabled.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.automatic_sync_enabled),
                    )
                }
                "automatic_sync_enabled" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "automatic_sync_enabled_setting" if self
                    .automatic_sync_enabled_setting
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.automatic_sync_enabled_setting,
                        ),
                    )
                }
                "automatic_sync_enabled_setting" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "automatic_sync_start_hour" if self
                    .automatic_sync_start_hour
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.automatic_sync_start_hour,
                        ),
                    )
                }
                "automatic_sync_start_hour" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "automatic_sync_start_hour_setting" if self
                    .automatic_sync_start_hour_setting
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.automatic_sync_start_hour_setting,
                        ),
                    )
                }
                "automatic_sync_start_hour_setting" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "automatic_sync_stop_hour" if self.automatic_sync_stop_hour.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.automatic_sync_stop_hour,
                        ),
                    )
                }
                "automatic_sync_stop_hour" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "automatic_sync_stop_hour_setting" if self
                    .automatic_sync_stop_hour_setting
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.automatic_sync_stop_hour_setting,
                        ),
                    )
                }
                "automatic_sync_stop_hour_setting" => {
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
                "maximum_concurrent_item_syncs" if self
                    .maximum_concurrent_item_syncs
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.maximum_concurrent_item_syncs,
                        ),
                    )
                }
                "maximum_concurrent_item_syncs" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "maximum_concurrent_item_syncs_setting" if self
                    .maximum_concurrent_item_syncs_setting
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.maximum_concurrent_item_syncs_setting,
                        ),
                    )
                }
                "maximum_concurrent_item_syncs_setting" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "automatic_sync_refresh_interval" if self
                    .automatic_sync_refresh_interval
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.automatic_sync_refresh_interval,
                        ),
                    )
                }
                "automatic_sync_refresh_interval" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "automatic_sync_refresh_interval_setting" if self
                    .automatic_sync_refresh_interval_setting
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.automatic_sync_refresh_interval_setting,
                        ),
                    )
                }
                "automatic_sync_refresh_interval_setting" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "automatic_sync_setting_refresh_interval" if self
                    .automatic_sync_setting_refresh_interval
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.automatic_sync_setting_refresh_interval,
                        ),
                    )
                }
                "automatic_sync_setting_refresh_interval" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "automatic_sync_setting_refresh_interval_setting" if self
                    .automatic_sync_setting_refresh_interval_setting
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.automatic_sync_setting_refresh_interval_setting,
                        ),
                    )
                }
                "automatic_sync_setting_refresh_interval_setting" => {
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
                "transfer_throttling_bandwidth_total" if self
                    .transfer_throttling_bandwidth_total
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.transfer_throttling_bandwidth_total,
                        ),
                    )
                }
                "transfer_throttling_bandwidth_total" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "transfer_throttling_bandwidth_total_setting" if self
                    .transfer_throttling_bandwidth_total_setting
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.transfer_throttling_bandwidth_total_setting,
                        ),
                    )
                }
                "transfer_throttling_bandwidth_total_setting" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "transfer_nfc_max_concurrent_transfers_per_host" if self
                    .transfer_nfc_max_concurrent_transfers_per_host
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.transfer_nfc_max_concurrent_transfers_per_host,
                        ),
                    )
                }
                "transfer_nfc_max_concurrent_transfers_per_host" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "transfer_nfc_max_concurrent_transfers_per_host_setting" if self
                    .transfer_nfc_max_concurrent_transfers_per_host_setting
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self
                                .transfer_nfc_max_concurrent_transfers_per_host_setting,
                        ),
                    )
                }
                "transfer_nfc_max_concurrent_transfers_per_host_setting" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "priority_transfer_threads_pool_size" if self
                    .priority_transfer_threads_pool_size
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.priority_transfer_threads_pool_size,
                        ),
                    )
                }
                "priority_transfer_threads_pool_size" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "priority_transfer_threads_pool_size_setting" if self
                    .priority_transfer_threads_pool_size_setting
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.priority_transfer_threads_pool_size_setting,
                        ),
                    )
                }
                "priority_transfer_threads_pool_size_setting" => {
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
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "transfer_threads_pool_size" if self
                    .transfer_threads_pool_size
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.transfer_threads_pool_size,
                        ),
                    )
                }
                "transfer_threads_pool_size" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "transfer_threads_pool_size_setting" if self
                    .transfer_threads_pool_size_setting
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.transfer_threads_pool_size_setting,
                        ),
                    )
                }
                "transfer_threads_pool_size_setting" => {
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
        fn midiserde_keys5(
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
        fn midiserde_keys6(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key2: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 18usize {
                self.midiserde_keys3(midiserde_key2)
            } else {
                self.midiserde_keys4(midiserde_key2)
            }
        }
        fn midiserde_keys7(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key3: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 12usize {
                self.midiserde_keys5(midiserde_slot4, midiserde_key3)
            } else {
                self.midiserde_keys6(midiserde_slot4, midiserde_key3)
            }
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match Self::midiserde_slot3(midiserde_key) {
                ::core::option::Option::Some(ref midiserde_slot4) => {
                    self.midiserde_keys7(*midiserde_slot4, midiserde_key)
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
            *self.midiserde_out = ::core::option::Option::Some(ConfigurationModel {
                automatic_sync_enabled: self.automatic_sync_enabled.take().flatten(),
                automatic_sync_enabled_setting: self
                    .automatic_sync_enabled_setting
                    .take()
                    .flatten(),
                automatic_sync_start_hour: self
                    .automatic_sync_start_hour
                    .take()
                    .flatten(),
                automatic_sync_start_hour_setting: self
                    .automatic_sync_start_hour_setting
                    .take()
                    .flatten(),
                automatic_sync_stop_hour: self.automatic_sync_stop_hour.take().flatten(),
                automatic_sync_stop_hour_setting: self
                    .automatic_sync_stop_hour_setting
                    .take()
                    .flatten(),
                maximum_concurrent_item_syncs: self
                    .maximum_concurrent_item_syncs
                    .take()
                    .flatten(),
                maximum_concurrent_item_syncs_setting: self
                    .maximum_concurrent_item_syncs_setting
                    .take()
                    .flatten(),
                automatic_sync_refresh_interval: self
                    .automatic_sync_refresh_interval
                    .take()
                    .flatten(),
                automatic_sync_refresh_interval_setting: self
                    .automatic_sync_refresh_interval_setting
                    .take()
                    .flatten(),
                automatic_sync_setting_refresh_interval: self
                    .automatic_sync_setting_refresh_interval
                    .take()
                    .flatten(),
                automatic_sync_setting_refresh_interval_setting: self
                    .automatic_sync_setting_refresh_interval_setting
                    .take()
                    .flatten(),
                transfer_throttling_bandwidth_total: self
                    .transfer_throttling_bandwidth_total
                    .take()
                    .flatten(),
                transfer_throttling_bandwidth_total_setting: self
                    .transfer_throttling_bandwidth_total_setting
                    .take()
                    .flatten(),
                transfer_nfc_max_concurrent_transfers_per_host: self
                    .transfer_nfc_max_concurrent_transfers_per_host
                    .take()
                    .flatten(),
                transfer_nfc_max_concurrent_transfers_per_host_setting: self
                    .transfer_nfc_max_concurrent_transfers_per_host_setting
                    .take()
                    .flatten(),
                priority_transfer_threads_pool_size: self
                    .priority_transfer_threads_pool_size
                    .take()
                    .flatten(),
                priority_transfer_threads_pool_size_setting: self
                    .priority_transfer_threads_pool_size_setting
                    .take()
                    .flatten(),
                transfer_threads_pool_size: self
                    .transfer_threads_pool_size
                    .take()
                    .flatten(),
                transfer_threads_pool_size_setting: self
                    .transfer_threads_pool_size_setting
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
        midiserde_key4: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "automatic_sync_enabled",
            "automatic_sync_enabled_setting",
            "automatic_sync_refresh_interval",
            "automatic_sync_refresh_interval_setting",
            "automatic_sync_setting_refresh_interval",
            "automatic_sync_setting_refresh_interval_setting",
            "automatic_sync_start_hour",
            "automatic_sync_start_hour_setting",
            "automatic_sync_stop_hour",
            "automatic_sync_stop_hour_setting",
            "maximum_concurrent_item_syncs",
            "maximum_concurrent_item_syncs_setting",
            "priority_transfer_threads_pool_size",
            "priority_transfer_threads_pool_size_setting",
            "transfer_nfc_max_concurrent_transfers_per_host",
            "transfer_nfc_max_concurrent_transfers_per_host_setting",
            "transfer_threads_pool_size",
            "transfer_threads_pool_size_setting",
            "transfer_throttling_bandwidth_total",
            "transfer_throttling_bandwidth_total_setting",
        ];
        KEYS.binary_search(&midiserde_key4).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ConfigurationModel,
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
                0usize => self.midiserde_data.automatic_sync_enabled.is_some(),
                1usize => self.midiserde_data.automatic_sync_enabled_setting.is_some(),
                2usize => self.midiserde_data.automatic_sync_start_hour.is_some(),
                3usize => self.midiserde_data.automatic_sync_start_hour_setting.is_some(),
                4usize => self.midiserde_data.automatic_sync_stop_hour.is_some(),
                5usize => self.midiserde_data.automatic_sync_stop_hour_setting.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value20) = self
                        .midiserde_data
                        .automatic_sync_enabled
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("automatic_sync_enabled"),
                            midiserde_value20,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value21) = self
                        .midiserde_data
                        .automatic_sync_enabled_setting
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "automatic_sync_enabled_setting",
                            ),
                            midiserde_value21,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value22) = self
                        .midiserde_data
                        .automatic_sync_start_hour
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("automatic_sync_start_hour"),
                            midiserde_value22,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value23) = self
                        .midiserde_data
                        .automatic_sync_start_hour_setting
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "automatic_sync_start_hour_setting",
                            ),
                            midiserde_value23,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value24) = self
                        .midiserde_data
                        .automatic_sync_stop_hour
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("automatic_sync_stop_hour"),
                            midiserde_value24,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value25) = self
                        .midiserde_data
                        .automatic_sync_stop_hour_setting
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "automatic_sync_stop_hour_setting",
                            ),
                            midiserde_value25,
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
                6usize => self.midiserde_data.maximum_concurrent_item_syncs.is_some(),
                7usize => {
                    self.midiserde_data.maximum_concurrent_item_syncs_setting.is_some()
                }
                8usize => self.midiserde_data.automatic_sync_refresh_interval.is_some(),
                9usize => {
                    self.midiserde_data.automatic_sync_refresh_interval_setting.is_some()
                }
                10usize => {
                    self.midiserde_data.automatic_sync_setting_refresh_interval.is_some()
                }
                11usize => {
                    self.midiserde_data
                        .automatic_sync_setting_refresh_interval_setting
                        .is_some()
                }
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
                    if let ::core::option::Option::Some(ref midiserde_value26) = self
                        .midiserde_data
                        .maximum_concurrent_item_syncs
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "maximum_concurrent_item_syncs",
                            ),
                            midiserde_value26,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value27) = self
                        .midiserde_data
                        .maximum_concurrent_item_syncs_setting
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "maximum_concurrent_item_syncs_setting",
                            ),
                            midiserde_value27,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    if let ::core::option::Option::Some(ref midiserde_value28) = self
                        .midiserde_data
                        .automatic_sync_refresh_interval
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "automatic_sync_refresh_interval",
                            ),
                            midiserde_value28,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                9usize => {
                    if let ::core::option::Option::Some(ref midiserde_value29) = self
                        .midiserde_data
                        .automatic_sync_refresh_interval_setting
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "automatic_sync_refresh_interval_setting",
                            ),
                            midiserde_value29,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                10usize => {
                    if let ::core::option::Option::Some(ref midiserde_value30) = self
                        .midiserde_data
                        .automatic_sync_setting_refresh_interval
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "automatic_sync_setting_refresh_interval",
                            ),
                            midiserde_value30,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                11usize => {
                    if let ::core::option::Option::Some(ref midiserde_value31) = self
                        .midiserde_data
                        .automatic_sync_setting_refresh_interval_setting
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "automatic_sync_setting_refresh_interval_setting",
                            ),
                            midiserde_value31,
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
                12usize => {
                    self.midiserde_data.transfer_throttling_bandwidth_total.is_some()
                }
                13usize => {
                    self.midiserde_data
                        .transfer_throttling_bandwidth_total_setting
                        .is_some()
                }
                14usize => {
                    self.midiserde_data
                        .transfer_nfc_max_concurrent_transfers_per_host
                        .is_some()
                }
                15usize => {
                    self.midiserde_data
                        .transfer_nfc_max_concurrent_transfers_per_host_setting
                        .is_some()
                }
                16usize => {
                    self.midiserde_data.priority_transfer_threads_pool_size.is_some()
                }
                17usize => {
                    self.midiserde_data
                        .priority_transfer_threads_pool_size_setting
                        .is_some()
                }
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
                    if let ::core::option::Option::Some(ref midiserde_value32) = self
                        .midiserde_data
                        .transfer_throttling_bandwidth_total
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "transfer_throttling_bandwidth_total",
                            ),
                            midiserde_value32,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                13usize => {
                    if let ::core::option::Option::Some(ref midiserde_value33) = self
                        .midiserde_data
                        .transfer_throttling_bandwidth_total_setting
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "transfer_throttling_bandwidth_total_setting",
                            ),
                            midiserde_value33,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                14usize => {
                    if let ::core::option::Option::Some(ref midiserde_value34) = self
                        .midiserde_data
                        .transfer_nfc_max_concurrent_transfers_per_host
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "transfer_nfc_max_concurrent_transfers_per_host",
                            ),
                            midiserde_value34,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                15usize => {
                    if let ::core::option::Option::Some(ref midiserde_value35) = self
                        .midiserde_data
                        .transfer_nfc_max_concurrent_transfers_per_host_setting
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "transfer_nfc_max_concurrent_transfers_per_host_setting",
                            ),
                            midiserde_value35,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                16usize => {
                    if let ::core::option::Option::Some(ref midiserde_value36) = self
                        .midiserde_data
                        .priority_transfer_threads_pool_size
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "priority_transfer_threads_pool_size",
                            ),
                            midiserde_value36,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                17usize => {
                    if let ::core::option::Option::Some(ref midiserde_value37) = self
                        .midiserde_data
                        .priority_transfer_threads_pool_size_setting
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "priority_transfer_threads_pool_size_setting",
                            ),
                            midiserde_value37,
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
            match midiserde_index {
                18usize => self.midiserde_data.transfer_threads_pool_size.is_some(),
                19usize => {
                    self.midiserde_data.transfer_threads_pool_size_setting.is_some()
                }
                _ => false,
            }
        }
        fn midiserde_steps4(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                18usize => {
                    if let ::core::option::Option::Some(ref midiserde_value38) = self
                        .midiserde_data
                        .transfer_threads_pool_size
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("transfer_threads_pool_size"),
                            midiserde_value38,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                19usize => {
                    if let ::core::option::Option::Some(ref midiserde_value39) = self
                        .midiserde_data
                        .transfer_threads_pool_size_setting
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "transfer_threads_pool_size_setting",
                            ),
                            midiserde_value39,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready5(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 6usize {
                self.midiserde_ready1(midiserde_index)
            } else {
                self.midiserde_ready2(midiserde_index)
            }
        }
        fn midiserde_ready6(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 18usize {
                self.midiserde_ready3(midiserde_index)
            } else {
                self.midiserde_ready4(midiserde_index)
            }
        }
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 12usize {
                self.midiserde_ready5(midiserde_index)
            } else {
                self.midiserde_ready6(midiserde_index)
            }
        }
        fn midiserde_steps5(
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
        fn midiserde_steps6(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 18usize {
                self.midiserde_steps3(midiserde_index)
            } else {
                self.midiserde_steps4(midiserde_index)
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 12usize {
                self.midiserde_steps5(midiserde_index)
            } else {
                self.midiserde_steps6(midiserde_index)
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
                if midiserde_index >= 20usize {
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
    impl ::midiserde::Serialize for ConfigurationModel {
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

/// The Content.ConfigurationSetting schema defines the settings of a global configuration on the Content Library Service.
///
/// This schema was added in __vSphere API 9.1.0.0__.
#[derive(Debug)]
pub struct ConfigurationSetting {
    /// The name of the configuration.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub name: String,
    /// Flag indicates if reboot of the Content Library Service is required to apply the change after the configuration's value is updated.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub reboot_required: bool,
    /// The constraints that can apply to the value of the configuration. Each entry has ConstraintType and value.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub constraints: Vec<::std::collections::BTreeMap<String, String>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ConfigurationSetting {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ConfigurationSetting> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    name: ::core::option::Option::None,
                    reboot_required: ::core::option::Option::None,
                    constraints: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ConfigurationSetting>,
        name: ::core::option::Option<String>,
        reboot_required: ::core::option::Option<bool>,
        constraints: ::core::option::Option<
            Vec<::std::collections::BTreeMap<String, String>>,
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
                "name" if self.name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.name),
                    )
                }
                "name" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "reboot_required" if self.reboot_required.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.reboot_required),
                    )
                }
                "reboot_required" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "constraints" if self.constraints.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.constraints),
                    )
                }
                "constraints" => {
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
            *self.midiserde_out = ::core::option::Option::Some(ConfigurationSetting {
                name: self.name.take().ok_or(::midiserde::protocol::Error)?,
                reboot_required: self
                    .reboot_required
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                constraints: self
                    .constraints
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
            "constraints",
            "name",
            "reboot_required",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ConfigurationSetting,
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
                        ::std::borrow::Cow::Borrowed("name"),
                        &self.midiserde_data.name,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("reboot_required"),
                        &self.midiserde_data.reboot_required,
                    ))
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("constraints"),
                        &self.midiserde_data.constraints,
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
    impl ::midiserde::Serialize for ConfigurationSetting {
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

impl ConfigurationSetting {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        name: impl Into<String>,
        reboot_required: bool,
        constraints: Vec<::std::collections::BTreeMap<String, String>>,
    ) -> Self {
        Self {
            name: name.into(),
            reboot_required,
            constraints,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The *Content.LibraryModel* schema represents a Content Library resource model. 
///
///  A Content.LibraryModel is a container for a set of items which represent a usable set of files. The Content Library Service allows for multiple libraries to be created with separate authorization and sharing policies. 
///
///  Each Content.LibraryModel is a container for a set of *Content.Library.ItemModel* instances. Each item is a logical object in a library, which may have multiple files. 
///
///  A Content.LibraryModel may be local or subscribed. A local library has its source of truth about items within this Content Library Service. Items may be added to or removed from the library. A local library may also be private or published. When published, the library is exposed by a network endpoint and can be used by another Content Library Service for synchronization. A private local library cannot be used for synchronization. 
///
///  A subscribed library is a library which gets its source of truth from another library that may be across a network in another Content Library Service. A subscribed library may have a different name and metadata from the library to which it subscribes, but the set of library items is always the same as those in the source library. Library items cannot be manually added to a subscribed library -- they can only be added by adding new items to the source library.
#[derive(Debug, Default)]
pub struct LibraryModel {
    /// An identifier which uniquely identifies this Content.LibraryModel.
    ///
    /// This property is not used for the `create` operation. It will not be present in the response of the `get` or `list` operations. It is not used for the `update` operation.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.content.Library`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.content.Library`.
    pub id: Option<String>,
    /// The date and time when this library was created.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is not used for the `update` operation.
    pub creation_time: Option<String>,
    /// A human-readable description for this library.
    ///
    /// This property is optional for the `create` operation. Leaving it missing or `null` during creation will result in an empty string value. It will always be present in the result of a `get` or `list` operation. It is optional for the `update` operation. Leaving it missing or `null` during update indicates that the description should be left unchanged.
    pub description: Option<String>,
    /// The date and time when this library was last updated. 
    ///
    ///  This property is updated automatically when the library properties are changed. This property is not affected by adding, removing, or modifying a library item or its content within the library. Tagging the library or syncing the subscribed library does not alter this property.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is not used for the `update` operation.
    pub last_modified_time: Option<String>,
    /// The date and time when this library was last synchronized. 
    ///
    ///  This property applies only to subscribed libraries. It is updated every time a synchronization is triggered on the library. The value is missing or `null` for a local library.
    ///
    /// This property is not used for the `create` operation. It is optional in the response of the `get` or `list` operations. It is not used for the `update` operation.
    pub last_sync_time: Option<String>,
    /// The name of the library. 
    ///
    ///  A Library is identified by a human-readable name. Library names cannot be undefined or an empty string. Names do not have to be unique.
    ///
    /// This property must be provided for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub name: Option<String>,
    /// The list of default storage backings which are available for this library. 
    ///
    ///  A *Content.Library.StorageBacking* defines a default storage location which can be used to store files for library items in this library. Some library items, for instance, virtual machine template items, support files that may be distributed across various storage backings. One or more item files may or may not be located on the default storage backing. 
    ///
    ///  Multiple default storage locations are not currently supported but may become supported in future releases. 
    ///
    ///  Since VCF 9.1, Storage location for a library shall be specified with a desired storage policy. A compatible storage backing will be selected based on *POST /vcenter/storage/policies/{policy}?action=check-compatibility* 
    ///
    /// This property must be provided for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is not used for the `update` operation.
    pub storage_backings: Option<Vec<crate::api::content::library::StorageBacking>>,
    /// The type (LibraryModel.LibraryType) of this library. 
    ///
    ///  This value can be used to determine what additional services and information can be available for this library. 
    ///
    ///  This property is not used for the `create` and `update` operations. It will always be present in the result of a `get` operation.
    ///
    /// Possible values:
    ///   - `LOCAL`: The library contents are defined and stored by the local Content Library Service installation. 
    ///
    ///  A local library can be retrieved and managed via the *Content.LocalLibrary*.
    ///   - `SUBSCRIBED`: The library synchronizes its items and content from another published library. 
    ///
    ///  A subscribed library can be retrieved and managed via the *Content.SubscribedLibrary*.
    ///
    ///
    /// For more information see: *Content.LibraryModel.LibraryType*.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is not used for the `update` operation.
    pub r#type: Option<crate::api::content::library_model::LibraryType>,
    /// Defines various optimizations and optimization parameters applied to this library.
    ///
    /// This property is optional for the `create` operation. It is optional in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub optimization_info: Option<crate::api::content::library::OptimizationInfo>,
    /// A version number which is updated on metadata changes. This value allows clients to detect concurrent updates and prevent accidental clobbering of data. 
    ///
    ///  This value represents a number which is incremented every time library properties, such as name or description, are changed. It is not incremented by changes to a library item within the library, including adding or removing items. It is also not affected by tagging the library.
    ///
    /// This property is not used for the `create` operation. It will always be present in the result of a `get` or `list` operation. It is optional for the `update` operation. Leaving it missing or `null` during update indicates that you do not need to detect concurrent updates.
    pub version: Option<String>,
    /// Defines how this library is published so that it can be subscribed to by a remote subscribed library. 
    ///
    ///  The *Content.Library.PublishInfo* defines where and how the metadata for this local library is accessible. A local library is only published publically if *Content.Library.PublishInfo.published* is `true`.
    ///
    /// This property is optional for the `create` and `update` operations. If not specified during creation, the default is for the library to not be published. If not specified during update, the property is left unchanged.
    pub publish_info: Option<crate::api::content::library::PublishInfo>,
    /// Defines the subscription behavior for this Library. 
    ///
    ///  The *Content.Library.SubscriptionInfo* defines how this subscribed library synchronizes to a remote source. Setting the value will determine the remote source to which the library synchronizes, and how. Changing the subscription will result in synchronizing to a new source. If the new source differs from the old one, the old library items and data will be lost. Setting *Content.Library.SubscriptionInfo.automatic_sync_enabled* to false will halt subscription but will not remove existing cached data.
    ///
    /// This property is optional for the `create` and `update` operations. If not specified during creation, a default will be created without an active subscription. If not specified during update, the property is left unchanged.
    pub subscription_info: Option<crate::api::content::library::SubscriptionInfo>,
    /// The unique identifier of the vCenter server where the library exists.
    ///
    /// This property is optional for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is not used for the `update` operation.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.vcenter.VCenter`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.vcenter.VCenter`.
    pub server_guid: Option<String>,
    /// Represents the security policy applied to this library. 
    ///
    ///  Setting the property will make the library secure. This field is ignored in `update` operation if *Content.LibraryModel.unset_security_policy_id* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.3.0__.
    ///
    /// This property is optional for the `create` and `update` operations. If not set in `create` operation, the library will be insecure. If not specified in `update` operation, the property is left unchanged.
    ///
    /// When clients pass a value of this schema as a parameter, the property must be an identifier for the resource type: `com.vmware.content.Library`. When operations return a value of this schema as a response, the property will be an identifier for the resource type: `com.vmware.content.Library`.
    pub security_policy_id: Option<String>,
    /// This represents the intent of the change to *Content.LibraryModel.security_policy_id* in `update` operation. 
    ///
    ///  If this field is set to `true`, any security policy applied to the library will be removed. If this field is set to `false`, any security policy applied to library will be changed to the value specified in *Content.LibraryModel.security_policy_id*, if any.
    ///
    /// This property was added in __vSphere API 7.0.3.0__.
    ///
    /// This property is optional for the `update` operation. If missing or `null`, any existing security policy will be changed to the value specified in *Content.LibraryModel.security_policy_id*, if any.
    pub unset_security_policy_id: Option<bool>,
    /// The *Content.Library.StateInfo* provides the state information of this library. 
    ///
    ///  This property is not used for the `create` and `update` operations. It will always be present in the result of a `get` operation. It can be changed by *POST /content/library/{libraryId}?action=migrate*, enterMaintenance and exitMaintenance APIs of *Content.Library*. The default *Content.Library.StateInfo.state* is *Content.Library.StateInfo.State.ACTIVE* upon library creation.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property is not used for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is not used for the `update` operation.
    pub state_info: Option<crate::api::content::library::StateInfo>,
    /// The *Content.Library.ConfigurationInfo* represents the configuration at individual Content Library level and applies to all types of libraries.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// This property is optional for the `create` operation. It will always be present in the response of the `get` or `list` operations. It is optional for the `update` operation.
    pub configuration_info: Option<crate::api::content::library::ConfigurationInfo>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for LibraryModel {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<LibraryModel> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    id: ::core::option::Option::None,
                    creation_time: ::core::option::Option::None,
                    description: ::core::option::Option::None,
                    last_modified_time: ::core::option::Option::None,
                    last_sync_time: ::core::option::Option::None,
                    name: ::core::option::Option::None,
                    storage_backings: ::core::option::Option::None,
                    r#type: ::core::option::Option::None,
                    optimization_info: ::core::option::Option::None,
                    version: ::core::option::Option::None,
                    publish_info: ::core::option::Option::None,
                    subscription_info: ::core::option::Option::None,
                    server_guid: ::core::option::Option::None,
                    security_policy_id: ::core::option::Option::None,
                    unset_security_policy_id: ::core::option::Option::None,
                    state_info: ::core::option::Option::None,
                    configuration_info: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<LibraryModel>,
        id: ::core::option::Option<::core::option::Option<String>>,
        creation_time: ::core::option::Option<::core::option::Option<String>>,
        description: ::core::option::Option<::core::option::Option<String>>,
        last_modified_time: ::core::option::Option<::core::option::Option<String>>,
        last_sync_time: ::core::option::Option<::core::option::Option<String>>,
        name: ::core::option::Option<::core::option::Option<String>>,
        storage_backings: ::core::option::Option<
            ::core::option::Option<Vec<crate::api::content::library::StorageBacking>>,
        >,
        r#type: ::core::option::Option<
            ::core::option::Option<crate::api::content::library_model::LibraryType>,
        >,
        optimization_info: ::core::option::Option<
            ::core::option::Option<crate::api::content::library::OptimizationInfo>,
        >,
        version: ::core::option::Option<::core::option::Option<String>>,
        publish_info: ::core::option::Option<
            ::core::option::Option<crate::api::content::library::PublishInfo>,
        >,
        subscription_info: ::core::option::Option<
            ::core::option::Option<crate::api::content::library::SubscriptionInfo>,
        >,
        server_guid: ::core::option::Option<::core::option::Option<String>>,
        security_policy_id: ::core::option::Option<::core::option::Option<String>>,
        unset_security_policy_id: ::core::option::Option<::core::option::Option<bool>>,
        state_info: ::core::option::Option<
            ::core::option::Option<crate::api::content::library::StateInfo>,
        >,
        configuration_info: ::core::option::Option<
            ::core::option::Option<crate::api::content::library::ConfigurationInfo>,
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
                ("configuration_info", 16usize),
                ("creation_time", 1usize),
                ("description", 2usize),
                ("id", 0usize),
                ("last_modified_time", 3usize),
                ("last_sync_time", 4usize),
                ("name", 5usize),
                ("optimization_info", 8usize),
                ("publish_info", 10usize),
                ("security_policy_id", 13usize),
                ("server_guid", 12usize),
                ("state_info", 15usize),
                ("storage_backings", 6usize),
                ("subscription_info", 11usize),
                ("type", 7usize),
                ("unset_security_policy_id", 14usize),
                ("version", 9usize),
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
                "id" if self.id.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.id),
                    )
                }
                "id" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "creation_time" if self.creation_time.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.creation_time),
                    )
                }
                "creation_time" => {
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
                "last_modified_time" if self.last_modified_time.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.last_modified_time),
                    )
                }
                "last_modified_time" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "last_sync_time" if self.last_sync_time.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.last_sync_time),
                    )
                }
                "last_sync_time" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "name" if self.name.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.name),
                    )
                }
                "name" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "storage_backings" if self.storage_backings.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.storage_backings),
                    )
                }
                "storage_backings" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "type" if self.r#type.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.r#type),
                    )
                }
                "type" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "optimization_info" if self.optimization_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.optimization_info),
                    )
                }
                "optimization_info" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "version" if self.version.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.version),
                    )
                }
                "version" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "publish_info" if self.publish_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.publish_info),
                    )
                }
                "publish_info" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "subscription_info" if self.subscription_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.subscription_info),
                    )
                }
                "subscription_info" => {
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
                "server_guid" if self.server_guid.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.server_guid),
                    )
                }
                "server_guid" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "security_policy_id" if self.security_policy_id.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.security_policy_id),
                    )
                }
                "security_policy_id" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "unset_security_policy_id" if self.unset_security_policy_id.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.unset_security_policy_id,
                        ),
                    )
                }
                "unset_security_policy_id" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "state_info" if self.state_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.state_info),
                    )
                }
                "state_info" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "configuration_info" if self.configuration_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.configuration_info),
                    )
                }
                "configuration_info" => {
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
            *self.midiserde_out = ::core::option::Option::Some(LibraryModel {
                id: self.id.take().flatten(),
                creation_time: self.creation_time.take().flatten(),
                description: self.description.take().flatten(),
                last_modified_time: self.last_modified_time.take().flatten(),
                last_sync_time: self.last_sync_time.take().flatten(),
                name: self.name.take().flatten(),
                storage_backings: self.storage_backings.take().flatten(),
                r#type: self.r#type.take().flatten(),
                optimization_info: self.optimization_info.take().flatten(),
                version: self.version.take().flatten(),
                publish_info: self.publish_info.take().flatten(),
                subscription_info: self.subscription_info.take().flatten(),
                server_guid: self.server_guid.take().flatten(),
                security_policy_id: self.security_policy_id.take().flatten(),
                unset_security_policy_id: self.unset_security_policy_id.take().flatten(),
                state_info: self.state_info.take().flatten(),
                configuration_info: self.configuration_info.take().flatten(),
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
            "configuration_info",
            "creation_time",
            "description",
            "id",
            "last_modified_time",
            "last_sync_time",
            "name",
            "optimization_info",
            "publish_info",
            "security_policy_id",
            "server_guid",
            "state_info",
            "storage_backings",
            "subscription_info",
            "type",
            "unset_security_policy_id",
            "version",
        ];
        KEYS.binary_search(&midiserde_key3).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b LibraryModel,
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
                0usize => self.midiserde_data.id.is_some(),
                1usize => self.midiserde_data.creation_time.is_some(),
                2usize => self.midiserde_data.description.is_some(),
                3usize => self.midiserde_data.last_modified_time.is_some(),
                4usize => self.midiserde_data.last_sync_time.is_some(),
                5usize => self.midiserde_data.name.is_some(),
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
                        .id
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("id"),
                            midiserde_value17,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value18) = self
                        .midiserde_data
                        .creation_time
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("creation_time"),
                            midiserde_value18,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value19) = self
                        .midiserde_data
                        .description
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("description"),
                            midiserde_value19,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value20) = self
                        .midiserde_data
                        .last_modified_time
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("last_modified_time"),
                            midiserde_value20,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value21) = self
                        .midiserde_data
                        .last_sync_time
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("last_sync_time"),
                            midiserde_value21,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value22) = self
                        .midiserde_data
                        .name
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("name"),
                            midiserde_value22,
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
                6usize => self.midiserde_data.storage_backings.is_some(),
                7usize => self.midiserde_data.r#type.is_some(),
                8usize => self.midiserde_data.optimization_info.is_some(),
                9usize => self.midiserde_data.version.is_some(),
                10usize => self.midiserde_data.publish_info.is_some(),
                11usize => self.midiserde_data.subscription_info.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value23) = self
                        .midiserde_data
                        .storage_backings
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("storage_backings"),
                            midiserde_value23,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value24) = self
                        .midiserde_data
                        .r#type
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("type"),
                            midiserde_value24,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    if let ::core::option::Option::Some(ref midiserde_value25) = self
                        .midiserde_data
                        .optimization_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("optimization_info"),
                            midiserde_value25,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                9usize => {
                    if let ::core::option::Option::Some(ref midiserde_value26) = self
                        .midiserde_data
                        .version
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("version"),
                            midiserde_value26,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                10usize => {
                    if let ::core::option::Option::Some(ref midiserde_value27) = self
                        .midiserde_data
                        .publish_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("publish_info"),
                            midiserde_value27,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                11usize => {
                    if let ::core::option::Option::Some(ref midiserde_value28) = self
                        .midiserde_data
                        .subscription_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("subscription_info"),
                            midiserde_value28,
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
                12usize => self.midiserde_data.server_guid.is_some(),
                13usize => self.midiserde_data.security_policy_id.is_some(),
                14usize => self.midiserde_data.unset_security_policy_id.is_some(),
                15usize => self.midiserde_data.state_info.is_some(),
                16usize => self.midiserde_data.configuration_info.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value29) = self
                        .midiserde_data
                        .server_guid
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("server_guid"),
                            midiserde_value29,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                13usize => {
                    if let ::core::option::Option::Some(ref midiserde_value30) = self
                        .midiserde_data
                        .security_policy_id
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("security_policy_id"),
                            midiserde_value30,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                14usize => {
                    if let ::core::option::Option::Some(ref midiserde_value31) = self
                        .midiserde_data
                        .unset_security_policy_id
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("unset_security_policy_id"),
                            midiserde_value31,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                15usize => {
                    if let ::core::option::Option::Some(ref midiserde_value32) = self
                        .midiserde_data
                        .state_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("state_info"),
                            midiserde_value32,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                16usize => {
                    if let ::core::option::Option::Some(ref midiserde_value33) = self
                        .midiserde_data
                        .configuration_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("configuration_info"),
                            midiserde_value33,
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
    impl ::midiserde::Serialize for LibraryModel {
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

