// Auto-generated data structures

/// The Vcenter.Lcm.Deployment.MigrationUpgrade.Status.Info schema contains properties to describe the state of the appliance.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug)]
pub struct Info {
    /// The map of the upgrade subtasks and their status information.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub subtasks: ::std::collections::BTreeMap<String, crate::api::vcenter::lcm::deployment::migration_upgrade::status::Task>,
    /// The ordered list of subtasks for this upgrade operation.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub subtask_order: Vec<String>,
    /// The current state of migration upgrade process.
    ///
    /// Possible values:
    ///   - `INITIALIZING`: The upgrade process is initializing with the defined migration configuration.
    ///   - `INITIALIZED`: The upgrade process is successfully initialized with the defined migration configuration.
    ///   - `STAGING`: The upgrade process is downloading or deploying the new target appliance version.
    ///   - `STAGED`: The upgrade process deployed the new version and is ready for the next step of the process.
    ///   - `PREPARING`: The upgrade process is replicating the source data to the newly deployed target vCenter.
    ///   - `PREPARED`: The upgrade process has prepared the source vCenter for switchover. Most of the data has been replicated and the remaining part will be replicated during the switchover. There will be only some small delta of the data for replication during switchover and thus it is expected the switchover to be as fast as possible.
    ///   - `SWITCHOVER`: The upgrade process is switching from the source to the target vCenter. This includes disabling the source vCenter (stop and disable services and network adapters), powering it off if requested, migrating the network identity, and starting the services on the target vCenter.
    ///   - `UPGRADED`: The upgrade process promoted the target appliance successfully and the vCenter is successfully running on the new version.
    ///   - `CANCELING`: The upgrade process is canceling. In this state the source vCenter is being reverted to the state as it was before the start of the upgrade process.
    ///   - `CANCELED`: The upgrade has been canceled.
    ///
    ///
    /// For more information see: *Vcenter.Lcm.Deployment.MigrationUpgrade.Status.State*.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` there is no upgrade running in the environment.
    pub current_state: Option<crate::api::vcenter::lcm::deployment::migration_upgrade::status::State>,
    /// Desired state of the migration upgrade process.
    ///
    /// Possible values:
    ///   - `INITIALIZING`: The upgrade process is initializing with the defined migration configuration.
    ///   - `INITIALIZED`: The upgrade process is successfully initialized with the defined migration configuration.
    ///   - `STAGING`: The upgrade process is downloading or deploying the new target appliance version.
    ///   - `STAGED`: The upgrade process deployed the new version and is ready for the next step of the process.
    ///   - `PREPARING`: The upgrade process is replicating the source data to the newly deployed target vCenter.
    ///   - `PREPARED`: The upgrade process has prepared the source vCenter for switchover. Most of the data has been replicated and the remaining part will be replicated during the switchover. There will be only some small delta of the data for replication during switchover and thus it is expected the switchover to be as fast as possible.
    ///   - `SWITCHOVER`: The upgrade process is switching from the source to the target vCenter. This includes disabling the source vCenter (stop and disable services and network adapters), powering it off if requested, migrating the network identity, and starting the services on the target vCenter.
    ///   - `UPGRADED`: The upgrade process promoted the target appliance successfully and the vCenter is successfully running on the new version.
    ///   - `CANCELING`: The upgrade process is canceling. In this state the source vCenter is being reverted to the state as it was before the start of the upgrade process.
    ///   - `CANCELED`: The upgrade has been canceled.
    ///
    ///
    /// For more information see: *Vcenter.Lcm.Deployment.MigrationUpgrade.Status.State*.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` there is no configured upgrade in the environment.
    pub desired_state: Option<crate::api::vcenter::lcm::deployment::migration_upgrade::status::State>,
    /// The progress information of the current upgrade process.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of CommonInfo#status is one of *Vcenter.Lcm.Deployment.Common.Status.RUNNING*, *Vcenter.Lcm.Deployment.Common.Status.BLOCKED*, *Vcenter.Lcm.Deployment.Common.Status.SUCCEEDED*, *Vcenter.Lcm.Deployment.Common.Status.FAILED*, or *Vcenter.Lcm.Deployment.Common.Status.CANCELED*.
    pub progress: Option<crate::api::cis::task::Progress>,
    /// Notifications containing upgrade infos, errors and warnings.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// Only set if an infos, errors or warnings have been reported by the upgrade process.
    pub notifications: Option<crate::api::vcenter::lcm::Notifications>,
    /// The metadata of the upgrade process
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub upgrade_info: crate::api::vcenter::lcm::deployment::migration_upgrade::status::UpgradeInfo,
    /// The time when the status has been updated
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub last_update_time: String,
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
                    subtasks: ::core::option::Option::None,
                    subtask_order: ::core::option::Option::None,
                    current_state: ::core::option::Option::None,
                    desired_state: ::core::option::Option::None,
                    progress: ::core::option::Option::None,
                    notifications: ::core::option::Option::None,
                    upgrade_info: ::core::option::Option::None,
                    last_update_time: ::core::option::Option::None,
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
        midiserde_out: &'midiserde_a mut ::core::option::Option<Info>,
        subtasks: ::core::option::Option<
            ::std::collections::BTreeMap<
                String,
                crate::api::vcenter::lcm::deployment::migration_upgrade::status::Task,
            >,
        >,
        subtask_order: ::core::option::Option<Vec<String>>,
        current_state: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::lcm::deployment::migration_upgrade::status::State,
            >,
        >,
        desired_state: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::lcm::deployment::migration_upgrade::status::State,
            >,
        >,
        progress: ::core::option::Option<
            ::core::option::Option<crate::api::cis::task::Progress>,
        >,
        notifications: ::core::option::Option<
            ::core::option::Option<crate::api::vcenter::lcm::Notifications>,
        >,
        upgrade_info: ::core::option::Option<
            crate::api::vcenter::lcm::deployment::migration_upgrade::status::UpgradeInfo,
        >,
        last_update_time: ::core::option::Option<String>,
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
        fn midiserde_slot3(
            midiserde_key: &::core::primitive::str,
        ) -> ::core::option::Option<::core::primitive::usize> {
            const KEYS: &[(&::core::primitive::str, ::core::primitive::usize)] = &[
                ("cancelable", 10usize),
                ("current_state", 2usize),
                ("description", 8usize),
                ("desired_state", 3usize),
                ("end_time", 13usize),
                ("error", 11usize),
                ("last_update_time", 7usize),
                ("notifications", 5usize),
                ("progress", 4usize),
                ("start_time", 12usize),
                ("status", 9usize),
                ("subtask_order", 1usize),
                ("subtasks", 0usize),
                ("upgrade_info", 6usize),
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
                "subtasks" if self.subtasks.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.subtasks),
                    )
                }
                "subtasks" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "subtask_order" if self.subtask_order.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.subtask_order),
                    )
                }
                "subtask_order" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "current_state" if self.current_state.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.current_state),
                    )
                }
                "current_state" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "desired_state" if self.desired_state.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.desired_state),
                    )
                }
                "desired_state" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "progress" if self.progress.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.progress),
                    )
                }
                "progress" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
        fn midiserde_keys2(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "upgrade_info" if self.upgrade_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.upgrade_info),
                    )
                }
                "upgrade_info" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "last_update_time" if self.last_update_time.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.last_update_time),
                    )
                }
                "last_update_time" => {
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
                subtasks: self.subtasks.take().ok_or(::midiserde::protocol::Error)?,
                subtask_order: self
                    .subtask_order
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                current_state: self.current_state.take().flatten(),
                desired_state: self.desired_state.take().flatten(),
                progress: self.progress.take().flatten(),
                notifications: self.notifications.take().flatten(),
                upgrade_info: self
                    .upgrade_info
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                last_update_time: self
                    .last_update_time
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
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
        midiserde_key3: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "cancelable",
            "current_state",
            "description",
            "desired_state",
            "end_time",
            "error",
            "last_update_time",
            "notifications",
            "progress",
            "start_time",
            "status",
            "subtask_order",
            "subtasks",
            "upgrade_info",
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
                2usize => self.midiserde_data.current_state.is_some(),
                3usize => self.midiserde_data.desired_state.is_some(),
                4usize => self.midiserde_data.progress.is_some(),
                5usize => self.midiserde_data.notifications.is_some(),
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
                        ::std::borrow::Cow::Borrowed("subtasks"),
                        &self.midiserde_data.subtasks,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("subtask_order"),
                        &self.midiserde_data.subtask_order,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value14) = self
                        .midiserde_data
                        .current_state
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("current_state"),
                            midiserde_value14,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value15) = self
                        .midiserde_data
                        .desired_state
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("desired_state"),
                            midiserde_value15,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value16) = self
                        .midiserde_data
                        .progress
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("progress"),
                            midiserde_value16,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value17) = self
                        .midiserde_data
                        .notifications
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("notifications"),
                            midiserde_value17,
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
                6usize => true,
                7usize => true,
                8usize => true,
                9usize => true,
                10usize => true,
                11usize => self.midiserde_data.error.is_some(),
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
                        ::std::borrow::Cow::Borrowed("upgrade_info"),
                        &self.midiserde_data.upgrade_info,
                    ))
                }
                7usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("last_update_time"),
                        &self.midiserde_data.last_update_time,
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
                        ::std::borrow::Cow::Borrowed("status"),
                        &self.midiserde_data.status,
                    ))
                }
                10usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("cancelable"),
                        &self.midiserde_data.cancelable,
                    ))
                }
                11usize => {
                    if let ::core::option::Option::Some(ref midiserde_value18) = self
                        .midiserde_data
                        .error
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error"),
                            midiserde_value18,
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
                12usize => self.midiserde_data.start_time.is_some(),
                13usize => self.midiserde_data.end_time.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value19) = self
                        .midiserde_data
                        .start_time
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("start_time"),
                            midiserde_value19,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                13usize => {
                    if let ::core::option::Option::Some(ref midiserde_value20) = self
                        .midiserde_data
                        .end_time
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("end_time"),
                            midiserde_value20,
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
                if midiserde_index >= 14usize {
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
        subtasks: ::std::collections::BTreeMap<String, crate::api::vcenter::lcm::deployment::migration_upgrade::status::Task>,
        subtask_order: Vec<String>,
        upgrade_info: crate::api::vcenter::lcm::deployment::migration_upgrade::status::UpgradeInfo,
        last_update_time: impl Into<String>,
        description: crate::api::vapi::std::LocalizableMessage,
        status: crate::api::vcenter::lcm::deployment::common::Status,
        cancelable: bool,
    ) -> Self {
        Self {
            subtasks,
            subtask_order,
            current_state: None,
            desired_state: None,
            progress: None,
            notifications: None,
            upgrade_info,
            last_update_time: last_update_time.into(),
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

/// The Vcenter.Lcm.Deployment.MigrationUpgrade.Status.Task schema contains properties to describe a particular deployment task.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug)]
pub struct Task {
    /// The progress info of this deployment task.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property is optional and it is only relevant when the value of CommonInfo#status is one of *Vcenter.Lcm.Deployment.Common.Status.RUNNING*, *Vcenter.Lcm.Deployment.Common.Status.BLOCKED*, *Vcenter.Lcm.Deployment.Common.Status.SUCCEEDED*, *Vcenter.Lcm.Deployment.Common.Status.FAILED*, or *Vcenter.Lcm.Deployment.Common.Status.CANCELED*.
    pub progress: Option<crate::api::cis::task::Progress>,
    /// Result of the task.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// This property will be missing or `null` if result is not available at the current step of the task.
    pub notifications: Option<crate::api::vcenter::lcm::Notifications>,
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
    impl ::midiserde::Deserialize for Task {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<Task> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    progress: ::core::option::Option::None,
                    notifications: ::core::option::Option::None,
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
        midiserde_out: &'midiserde_a mut ::core::option::Option<Task>,
        progress: ::core::option::Option<
            ::core::option::Option<crate::api::cis::task::Progress>,
        >,
        notifications: ::core::option::Option<
            ::core::option::Option<crate::api::vcenter::lcm::Notifications>,
        >,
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
        fn midiserde_slot3(
            midiserde_key: &::core::primitive::str,
        ) -> ::core::option::Option<::core::primitive::usize> {
            const KEYS: &[(&::core::primitive::str, ::core::primitive::usize)] = &[
                ("cancelable", 4usize),
                ("description", 2usize),
                ("end_time", 7usize),
                ("error", 5usize),
                ("notifications", 1usize),
                ("progress", 0usize),
                ("start_time", 6usize),
                ("status", 3usize),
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
                "progress" if self.progress.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.progress),
                    )
                }
                "progress" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "notifications" if self.notifications.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.notifications),
                    )
                }
                "notifications" => {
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
            *self.midiserde_out = ::core::option::Option::Some(Task {
                progress: self.progress.take().flatten(),
                notifications: self.notifications.take().flatten(),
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
        midiserde_key2: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "cancelable",
            "description",
            "end_time",
            "error",
            "notifications",
            "progress",
            "start_time",
            "status",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b Task,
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
                0usize => self.midiserde_data.progress.is_some(),
                1usize => self.midiserde_data.notifications.is_some(),
                2usize => true,
                3usize => true,
                4usize => true,
                5usize => self.midiserde_data.error.is_some(),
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
                        .progress
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("progress"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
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
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("description"),
                        &self.midiserde_data.description,
                    ))
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("status"),
                        &self.midiserde_data.status,
                    ))
                }
                4usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("cancelable"),
                        &self.midiserde_data.cancelable,
                    ))
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value10) = self
                        .midiserde_data
                        .error
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error"),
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
                6usize => self.midiserde_data.start_time.is_some(),
                7usize => self.midiserde_data.end_time.is_some(),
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
                        .start_time
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("start_time"),
                            midiserde_value11,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .end_time
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("end_time"),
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
    impl ::midiserde::Serialize for Task {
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

impl Task {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(
        description: crate::api::vapi::std::LocalizableMessage,
        status: crate::api::vcenter::lcm::deployment::common::Status,
        cancelable: bool,
    ) -> Self {
        Self {
            progress: None,
            notifications: None,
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

/// The Vcenter.Lcm.Deployment.MigrationUpgrade.Status.UpgradeInfo schema contains properties to describe important parameters and state of the upgrade process.
///
/// This schema was added in __vSphere API 9.0.0.0__.
#[derive(Debug)]
pub struct UpgradeInfo {
    /// Indicates to which version the upgrade is being executed or was executed.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` the upgrade process was not initialized.
    pub upgrade_to: Option<String>,
    /// Determines if the upgrade process will start the switchover at a specific time.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` the upgrade process will execute the switchover operation without a delay, once the replication is almost done and the upgrade can be executed with the least possible downtime.
    pub start_switchover: Option<String>,
    /// Determines if the upgrade process is set to pause at a specific point.
    ///
    /// Possible values:
    ///   - `BEFORE_SWITCHOVER`: Instructs the upgrade workflow to stop before the switchover operation. The option cannot be set together with *Vcenter.Lcm.Deployment.MigrationUpgrade.ApplySpec.start_switchover*, if such configuration is attempted will result in *Vapi.Std.Errors.InvalidArgument*. Once the pause point is reach, *POST /vcenter/lcm/deployment/migration-upgrade?action=apply* needs to be called without a pause point (or a pause point that is later in the process) to resume the upgrade. The previous pause point is BEFORE_DATA_REPLICATION. 
    ///
    ///  Stopping before the switchover operation means that the upgrade process will only deploy the target machine and replicate the data, but it will not do the switchover from the source to the target. The data replication continues in the background, so the downtime is minimal once the switchover is requested. 
    ///
    ///  During the switchover the new target vCenter takes control and the old source vCenter is decommissioned. First, the services on the old vCenter are stopped. Second, the source identity (network, certificates and passwords) is transferred to the new machine. Third, the services on the new vCenter are started. Finally post health checks and post-upgrade configurations are executed. The switchover causes downtime from the stop of the services until they are started back on the new vCenter.
    ///
    ///
    /// For more information see: *Vcenter.Lcm.Deployment.MigrationUpgrade.PausePolicy*.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` the upgrade is not configured to pause.
    pub pause: Option<crate::api::vcenter::lcm::deployment::migration_upgrade::PausePolicy>,
    /// Description of the error that cause the upgrade to fail. In case of resume the error is removed. However, in case of cancel the error here is left for historical reasons only.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` the upgrade did not raise any errors.
    pub error: Option<::std::collections::BTreeMap<String, midiserde::json::Value>>,
    /// The size of the data (in MB) that is left to be replicated from the source vCenter to the target vCenter.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    pub remaining_replication_data: i64,
    /// A unique identifier assign to an upgrade run. New upgrade run will assign new ID.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null`, there is no upgrade initialized on the vCenter.
    pub identifier: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for UpgradeInfo {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<UpgradeInfo> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    upgrade_to: ::core::option::Option::None,
                    start_switchover: ::core::option::Option::None,
                    pause: ::core::option::Option::None,
                    error: ::core::option::Option::None,
                    remaining_replication_data: ::core::option::Option::None,
                    identifier: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<UpgradeInfo>,
        upgrade_to: ::core::option::Option<::core::option::Option<String>>,
        start_switchover: ::core::option::Option<::core::option::Option<String>>,
        pause: ::core::option::Option<
            ::core::option::Option<
                crate::api::vcenter::lcm::deployment::migration_upgrade::PausePolicy,
            >,
        >,
        error: ::core::option::Option<
            ::core::option::Option<
                ::std::collections::BTreeMap<String, midiserde::json::Value>,
            >,
        >,
        remaining_replication_data: ::core::option::Option<i64>,
        identifier: ::core::option::Option<::core::option::Option<String>>,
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
                "upgrade_to" if self.upgrade_to.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.upgrade_to),
                    )
                }
                "upgrade_to" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "start_switchover" if self.start_switchover.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.start_switchover),
                    )
                }
                "start_switchover" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "pause" if self.pause.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.pause),
                    )
                }
                "pause" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "error" if self.error.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.error),
                    )
                }
                "error" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "remaining_replication_data" if self
                    .remaining_replication_data
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.remaining_replication_data,
                        ),
                    )
                }
                "remaining_replication_data" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "identifier" if self.identifier.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.identifier),
                    )
                }
                "identifier" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(UpgradeInfo {
                upgrade_to: self.upgrade_to.take().flatten(),
                start_switchover: self.start_switchover.take().flatten(),
                pause: self.pause.take().flatten(),
                error: self.error.take().flatten(),
                remaining_replication_data: self
                    .remaining_replication_data
                    .take()
                    .ok_or(::midiserde::protocol::Error)?,
                identifier: self.identifier.take().flatten(),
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
            "identifier",
            "pause",
            "remaining_replication_data",
            "start_switchover",
            "upgrade_to",
        ];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b UpgradeInfo,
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
                0usize => self.midiserde_data.upgrade_to.is_some(),
                1usize => self.midiserde_data.start_switchover.is_some(),
                2usize => self.midiserde_data.pause.is_some(),
                3usize => self.midiserde_data.error.is_some(),
                4usize => true,
                5usize => self.midiserde_data.identifier.is_some(),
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
                        .upgrade_to
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("upgrade_to"),
                            midiserde_value6,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value7) = self
                        .midiserde_data
                        .start_switchover
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("start_switchover"),
                            midiserde_value7,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .pause
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("pause"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .error
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("error"),
                            midiserde_value9,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("remaining_replication_data"),
                        &self.midiserde_data.remaining_replication_data,
                    ))
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value10) = self
                        .midiserde_data
                        .identifier
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("identifier"),
                            midiserde_value10,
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
    impl ::midiserde::Serialize for UpgradeInfo {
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

impl UpgradeInfo {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(remaining_replication_data: i64) -> Self {
        Self {
            upgrade_to: None,
            start_switchover: None,
            pause: None,
            error: None,
            remaining_replication_data,
            identifier: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

