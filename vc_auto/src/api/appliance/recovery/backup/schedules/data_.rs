// Auto-generated data structures

/// The Appliance.Recovery.Backup.Schedules.CreateSpec schema contains fields to be specified for creating a new schedule. The structure includes parts, location information, encryption password and enable flag.
///
/// This schema was added in __vSphere API 6.7__.
pub struct CreateSpec {
    /// List of optional parts to be backed up. Use the *GET /appliance/recovery/backup/parts* operation to get information about the supported parts.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` all the optional parts will not be backed up.
    pub parts: Option<Vec<String>>,
    /// Password for a backup piece. The backupPassword must adhere to the following password requirements: At least 8 characters, cannot be more than 20 characters in length. At least 1 uppercase letter. At least 1 lowercase letter. At least 1 numeric digit. At least 1 special character (i.e. any character not in [0-9,a-z,A-Z]). Only visible ASCII characters (for example, no space).
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` the backup piece will not be encrypted.
    pub backup_password: Option<String>,
    /// URL of the backup location.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub location: String,
    /// Username for the given location.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` authentication will not be used for the specified location.
    pub location_user: Option<String>,
    /// Password for the given location.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` authentication will not be used for the specified location.
    pub location_password: Option<String>,
    /// Enable or disable a schedule.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` the schedule will be enabled.
    pub enable: Option<bool>,
    /// Recurrence information for the schedule.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` backup job will not be scheduled. See *Appliance.Recovery.Backup.Schedules.RecurrenceInfo*
    pub recurrence_info: Option<crate::api::appliance::recovery::backup::schedules::RecurrenceInfo>,
    /// Retention information for the schedule.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` all the completed backup jobs will be retained forever. See *Appliance.Recovery.Backup.Schedules.RetentionInfo*
    pub retention_info: Option<crate::api::appliance::recovery::backup::schedules::RetentionInfo>,
    /// Option to enable Postgres DB/ VCDB fast backup
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` backup will proceed at slow rate
    pub fast_backup: Option<bool>,
    /// Whether the appliance verifies the backup server's identity - the TLS certificate for FTPS and HTTPS, or the SSH host key for SFTP - for backups on this schedule.
    ///
    /// This property was added in __vSphere API 9.1.2.0__.
    ///
    /// If missing or `null`, the appliance-wide certificate validation setting applies.
    pub verify_server_identity: Option<bool>,
    /// The backup server's identity, confirmed out-of-band by the administrator: for FTPS and HTTPS the leaf certificate, for SFTP the host key lines joined by newlines. Submit the value *POST /appliance/recovery/backup?action=get-server-identity* returned, unmodified.
    ///
    /// This property was added in __vSphere API 9.1.2.0__.
    ///
    /// Only read when verify_server_identity is true. For FTPS and HTTPS, missing or `null` means the server has to validate against a certificate authority the appliance trusts. SFTP has no certificate authority to validate against, so the first connection to an SFTP server always needs a confirmed value.
    pub server_identity: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

impl std::fmt::Debug for CreateSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreateSpec")
            .field("parts", &self.parts)
            .field("backup_password", &"<redacted>")
            .field("location", &self.location)
            .field("location_user", &self.location_user)
            .field("location_password", &"<redacted>")
            .field("enable", &self.enable)
            .field("recurrence_info", &self.recurrence_info)
            .field("retention_info", &self.retention_info)
            .field("fast_backup", &self.fast_backup)
            .field("verify_server_identity", &self.verify_server_identity)
            .field("server_identity", &self.server_identity)
            .finish_non_exhaustive()
    }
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
                    parts: ::core::option::Option::None,
                    backup_password: ::core::option::Option::None,
                    location: ::core::option::Option::None,
                    location_user: ::core::option::Option::None,
                    location_password: ::core::option::Option::None,
                    enable: ::core::option::Option::None,
                    recurrence_info: ::core::option::Option::None,
                    retention_info: ::core::option::Option::None,
                    fast_backup: ::core::option::Option::None,
                    verify_server_identity: ::core::option::Option::None,
                    server_identity: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<CreateSpec>,
        parts: ::core::option::Option<::core::option::Option<Vec<String>>>,
        backup_password: ::core::option::Option<::core::option::Option<String>>,
        location: ::core::option::Option<String>,
        location_user: ::core::option::Option<::core::option::Option<String>>,
        location_password: ::core::option::Option<::core::option::Option<String>>,
        enable: ::core::option::Option<::core::option::Option<bool>>,
        recurrence_info: ::core::option::Option<
            ::core::option::Option<
                crate::api::appliance::recovery::backup::schedules::RecurrenceInfo,
            >,
        >,
        retention_info: ::core::option::Option<
            ::core::option::Option<
                crate::api::appliance::recovery::backup::schedules::RetentionInfo,
            >,
        >,
        fast_backup: ::core::option::Option<::core::option::Option<bool>>,
        verify_server_identity: ::core::option::Option<::core::option::Option<bool>>,
        server_identity: ::core::option::Option<::core::option::Option<String>>,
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
                ("backup_password", 1usize),
                ("enable", 5usize),
                ("fast_backup", 8usize),
                ("location", 2usize),
                ("location_password", 4usize),
                ("location_user", 3usize),
                ("parts", 0usize),
                ("recurrence_info", 6usize),
                ("retention_info", 7usize),
                ("server_identity", 10usize),
                ("verify_server_identity", 9usize),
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
                "parts" if self.parts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.parts),
                    )
                }
                "parts" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "backup_password" if self.backup_password.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.backup_password),
                    )
                }
                "backup_password" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "location" if self.location.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.location),
                    )
                }
                "location" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "location_user" if self.location_user.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.location_user),
                    )
                }
                "location_user" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "location_password" if self.location_password.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.location_password),
                    )
                }
                "location_password" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "enable" if self.enable.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.enable),
                    )
                }
                "enable" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "recurrence_info" if self.recurrence_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.recurrence_info),
                    )
                }
                "recurrence_info" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "retention_info" if self.retention_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.retention_info),
                    )
                }
                "retention_info" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "fast_backup" if self.fast_backup.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.fast_backup),
                    )
                }
                "fast_backup" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "verify_server_identity" if self.verify_server_identity.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.verify_server_identity),
                    )
                }
                "verify_server_identity" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "server_identity" if self.server_identity.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.server_identity),
                    )
                }
                "server_identity" => {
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
                parts: self.parts.take().flatten(),
                backup_password: self.backup_password.take().flatten(),
                location: self.location.take().ok_or(::midiserde::protocol::Error)?,
                location_user: self.location_user.take().flatten(),
                location_password: self.location_password.take().flatten(),
                enable: self.enable.take().flatten(),
                recurrence_info: self.recurrence_info.take().flatten(),
                retention_info: self.retention_info.take().flatten(),
                fast_backup: self.fast_backup.take().flatten(),
                verify_server_identity: self.verify_server_identity.take().flatten(),
                server_identity: self.server_identity.take().flatten(),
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
            "backup_password",
            "enable",
            "fast_backup",
            "location",
            "location_password",
            "location_user",
            "parts",
            "recurrence_info",
            "retention_info",
            "server_identity",
            "verify_server_identity",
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
                0usize => self.midiserde_data.parts.is_some(),
                1usize => self.midiserde_data.backup_password.is_some(),
                2usize => true,
                3usize => self.midiserde_data.location_user.is_some(),
                4usize => self.midiserde_data.location_password.is_some(),
                5usize => self.midiserde_data.enable.is_some(),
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
                        .parts
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("parts"),
                            midiserde_value11,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .backup_password
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("backup_password"),
                            midiserde_value12,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("location"),
                        &self.midiserde_data.location,
                    ))
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value13) = self
                        .midiserde_data
                        .location_user
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("location_user"),
                            midiserde_value13,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value14) = self
                        .midiserde_data
                        .location_password
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("location_password"),
                            midiserde_value14,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value15) = self
                        .midiserde_data
                        .enable
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("enable"),
                            midiserde_value15,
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
                6usize => self.midiserde_data.recurrence_info.is_some(),
                7usize => self.midiserde_data.retention_info.is_some(),
                8usize => self.midiserde_data.fast_backup.is_some(),
                9usize => self.midiserde_data.verify_server_identity.is_some(),
                10usize => self.midiserde_data.server_identity.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value16) = self
                        .midiserde_data
                        .recurrence_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("recurrence_info"),
                            midiserde_value16,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value17) = self
                        .midiserde_data
                        .retention_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("retention_info"),
                            midiserde_value17,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    if let ::core::option::Option::Some(ref midiserde_value18) = self
                        .midiserde_data
                        .fast_backup
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("fast_backup"),
                            midiserde_value18,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                9usize => {
                    if let ::core::option::Option::Some(ref midiserde_value19) = self
                        .midiserde_data
                        .verify_server_identity
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("verify_server_identity"),
                            midiserde_value19,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                10usize => {
                    if let ::core::option::Option::Some(ref midiserde_value20) = self
                        .midiserde_data
                        .server_identity
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("server_identity"),
                            midiserde_value20,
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
    pub fn new(location: impl Into<String>) -> Self {
        Self {
            parts: None,
            backup_password: None,
            location: location.into(),
            location_user: None,
            location_password: None,
            enable: None,
            recurrence_info: None,
            retention_info: None,
            fast_backup: None,
            verify_server_identity: None,
            server_identity: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Appliance.Recovery.Backup.Schedules.Info schema contains information about an existing schedule. The structure includes Schedule ID, parts, location information, encryption password, enable flag, recurrence and retention information.
///
/// This schema was added in __vSphere API 6.7__.
#[derive(Debug)]
pub struct Info {
    /// List of optional parts that will be included in backups based on this schedule details. Use the *GET /appliance/recovery/backup/parts* operation to get information about the supported parts.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub parts: Vec<String>,
    /// URL of the backup location.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub location: String,
    /// Username for the given location.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` location user will not be used.
    pub location_user: Option<String>,
    /// Enable or disable a schedule, by default when created a schedule will be enabled.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub enable: bool,
    /// Recurrence information for the schedule.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` backup job is not scheduled. See *Appliance.Recovery.Backup.Schedules.RecurrenceInfo*
    pub recurrence_info: Option<crate::api::appliance::recovery::backup::schedules::RecurrenceInfo>,
    /// Retention information for the schedule.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` all the completed backup jobs are retained forever. See *Appliance.Recovery.Backup.Schedules.RetentionInfo*
    pub retention_info: Option<crate::api::appliance::recovery::backup::schedules::RetentionInfo>,
    /// Option to enable Postgres DB/ VCDB fast backup
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` backup will proceed at slow rate
    pub fast_backup: Option<bool>,
    /// Whether the appliance verifies the backup server's identity - the TLS certificate for FTPS and HTTPS, or the SSH host key for SFTP - for backups on this schedule. 
    ///
    /// The identity the schedule has recorded is not reported here. *POST /appliance/recovery/backup?action=get-server-identity* reports what the server presents now and how it stands against that record, which is what an administrator reopening the schedule needs to see.
    ///
    /// This property was added in __vSphere API 9.1.2.0__.
    ///
    /// missing or `null` when the schedule records no choice, in which case the appliance-wide certificate validation setting applies.
    pub verify_server_identity: Option<bool>,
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
                    parts: ::core::option::Option::None,
                    location: ::core::option::Option::None,
                    location_user: ::core::option::Option::None,
                    enable: ::core::option::Option::None,
                    recurrence_info: ::core::option::Option::None,
                    retention_info: ::core::option::Option::None,
                    fast_backup: ::core::option::Option::None,
                    verify_server_identity: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<Info>,
        parts: ::core::option::Option<Vec<String>>,
        location: ::core::option::Option<String>,
        location_user: ::core::option::Option<::core::option::Option<String>>,
        enable: ::core::option::Option<bool>,
        recurrence_info: ::core::option::Option<
            ::core::option::Option<
                crate::api::appliance::recovery::backup::schedules::RecurrenceInfo,
            >,
        >,
        retention_info: ::core::option::Option<
            ::core::option::Option<
                crate::api::appliance::recovery::backup::schedules::RetentionInfo,
            >,
        >,
        fast_backup: ::core::option::Option<::core::option::Option<bool>>,
        verify_server_identity: ::core::option::Option<::core::option::Option<bool>>,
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
                ("enable", 3usize),
                ("fast_backup", 6usize),
                ("location", 1usize),
                ("location_user", 2usize),
                ("parts", 0usize),
                ("recurrence_info", 4usize),
                ("retention_info", 5usize),
                ("verify_server_identity", 7usize),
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
                "parts" if self.parts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.parts),
                    )
                }
                "parts" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "location" if self.location.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.location),
                    )
                }
                "location" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "location_user" if self.location_user.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.location_user),
                    )
                }
                "location_user" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "enable" if self.enable.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.enable),
                    )
                }
                "enable" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "recurrence_info" if self.recurrence_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.recurrence_info),
                    )
                }
                "recurrence_info" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "retention_info" if self.retention_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.retention_info),
                    )
                }
                "retention_info" => {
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
                "fast_backup" if self.fast_backup.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.fast_backup),
                    )
                }
                "fast_backup" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "verify_server_identity" if self.verify_server_identity.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.verify_server_identity),
                    )
                }
                "verify_server_identity" => {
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
                parts: self.parts.take().ok_or(::midiserde::protocol::Error)?,
                location: self.location.take().ok_or(::midiserde::protocol::Error)?,
                location_user: self.location_user.take().flatten(),
                enable: self.enable.take().ok_or(::midiserde::protocol::Error)?,
                recurrence_info: self.recurrence_info.take().flatten(),
                retention_info: self.retention_info.take().flatten(),
                fast_backup: self.fast_backup.take().flatten(),
                verify_server_identity: self.verify_server_identity.take().flatten(),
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
            "enable",
            "fast_backup",
            "location",
            "location_user",
            "parts",
            "recurrence_info",
            "retention_info",
            "verify_server_identity",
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
                2usize => self.midiserde_data.location_user.is_some(),
                3usize => true,
                4usize => self.midiserde_data.recurrence_info.is_some(),
                5usize => self.midiserde_data.retention_info.is_some(),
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
                        ::std::borrow::Cow::Borrowed("parts"),
                        &self.midiserde_data.parts,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("location"),
                        &self.midiserde_data.location,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value8) = self
                        .midiserde_data
                        .location_user
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("location_user"),
                            midiserde_value8,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("enable"),
                        &self.midiserde_data.enable,
                    ))
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value9) = self
                        .midiserde_data
                        .recurrence_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("recurrence_info"),
                            midiserde_value9,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value10) = self
                        .midiserde_data
                        .retention_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("retention_info"),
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
                6usize => self.midiserde_data.fast_backup.is_some(),
                7usize => self.midiserde_data.verify_server_identity.is_some(),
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
                        .fast_backup
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("fast_backup"),
                            midiserde_value11,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .verify_server_identity
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("verify_server_identity"),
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
        parts: Vec<String>,
        location: impl Into<String>,
        enable: bool,
    ) -> Self {
        Self {
            parts,
            location: location.into(),
            location_user: None,
            enable,
            recurrence_info: None,
            retention_info: None,
            fast_backup: None,
            verify_server_identity: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Appliance.Recovery.Backup.Schedules.RecurrenceInfo schema contains the recurrence information associated with a schedule.
///
/// This schema was added in __vSphere API 6.7__.
#[derive(Debug)]
pub struct RecurrenceInfo {
    /// Minute when backup should run.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub minute: i64,
    /// Hour when backup should run. The hour should be specified in 24-hour clock format.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub hour: i64,
    /// Day of week when the backup should be run. Days can be specified as list of days.
    ///
    /// Possible values:
    ///   - `MONDAY`: Monday
    ///   - `TUESDAY`: Tuesday
    ///   - `WEDNESDAY`: Wednesday
    ///   - `THURSDAY`: Thursday
    ///   - `FRIDAY`: Friday
    ///   - `SATURDAY`: Saturday
    ///   - `SUNDAY`: Sunday
    ///
    ///
    /// For more information see: *Appliance.Recovery.Backup.Schedules.DayOfWeek*.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` the backup will be run everyday.
    pub days: Option<Vec<crate::api::appliance::recovery::backup::schedules::DayOfWeek>>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for RecurrenceInfo {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<RecurrenceInfo> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    minute: ::core::option::Option::None,
                    hour: ::core::option::Option::None,
                    days: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<RecurrenceInfo>,
        minute: ::core::option::Option<i64>,
        hour: ::core::option::Option<i64>,
        days: ::core::option::Option<
            ::core::option::Option<
                Vec<crate::api::appliance::recovery::backup::schedules::DayOfWeek>,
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
                "minute" if self.minute.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.minute),
                    )
                }
                "minute" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "hour" if self.hour.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.hour),
                    )
                }
                "hour" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "days" if self.days.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.days),
                    )
                }
                "days" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(RecurrenceInfo {
                minute: self.minute.take().ok_or(::midiserde::protocol::Error)?,
                hour: self.hour.take().ok_or(::midiserde::protocol::Error)?,
                days: self.days.take().flatten(),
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
        const KEYS: &[&::core::primitive::str] = &["days", "hour", "minute"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b RecurrenceInfo,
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
                2usize => self.midiserde_data.days.is_some(),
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
                        ::std::borrow::Cow::Borrowed("minute"),
                        &self.midiserde_data.minute,
                    ))
                }
                1usize => {
                    ::core::option::Option::Some((
                        ::std::borrow::Cow::Borrowed("hour"),
                        &self.midiserde_data.hour,
                    ))
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value3) = self
                        .midiserde_data
                        .days
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("days"),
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
    impl ::midiserde::Serialize for RecurrenceInfo {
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

impl RecurrenceInfo {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(minute: i64, hour: i64) -> Self {
        Self {
            minute,
            hour,
            days: None,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Appliance.Recovery.Backup.Schedules.RetentionInfo schema contains retention information associated with a schedule.
///
/// This schema was added in __vSphere API 6.7__.
#[derive(Debug)]
pub struct RetentionInfo {
    /// Number of backups which should be retained. If retention is not set, all the backups will be retained forever.
    ///
    /// This property was added in __vSphere API 6.7__.
    pub max_count: i64,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for RetentionInfo {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<RetentionInfo> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    max_count: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<RetentionInfo>,
        max_count: ::core::option::Option<i64>,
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
                "max_count" if self.max_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.max_count),
                    )
                }
                "max_count" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(RetentionInfo {
                max_count: self.max_count.take().ok_or(::midiserde::protocol::Error)?,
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
        const KEYS: &[&::core::primitive::str] = &["max_count"];
        KEYS.binary_search(&midiserde_key1).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b RetentionInfo,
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
                        ::std::borrow::Cow::Borrowed("max_count"),
                        &self.midiserde_data.max_count,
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
    impl ::midiserde::Serialize for RetentionInfo {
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

impl RetentionInfo {
    /// Sets the required fields. Optional fields are unset.
    pub fn new(max_count: i64) -> Self {
        Self {
            max_count,
            additional_properties_: ::std::collections::BTreeMap::new(),
        }
    }
}

/// The Appliance.Recovery.Backup.Schedules.UpdateSpec schema contains the fields of the existing schedule which can be updated.
///
/// This schema was added in __vSphere API 6.7__.
#[derive(Default)]
pub struct UpdateSpec {
    /// List of optional parts. Use the *GET /appliance/recovery/backup/parts* operation to get information about the supported parts.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` the value will not be changed.
    pub parts: Option<Vec<String>>,
    /// Password for a backup piece. The backupPassword must adhere to the following password requirements: At least 8 characters, cannot be more than 20 characters in length. At least 1 uppercase letter. At least 1 lowercase letter. At least 1 numeric digit. At least 1 special character (i.e. any character not in [0-9,a-z,A-Z]). Only visible ASCII characters (for example, no space).
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` the value will not be changed.
    pub backup_password: Option<String>,
    /// URL of the backup location.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` the value will not be changed.
    pub location: Option<String>,
    /// Username for the given location.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` the value will not be changed.
    pub location_user: Option<String>,
    /// Password for the given location.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` the value will not be changed.
    pub location_password: Option<String>,
    /// Enable or disable a schedule.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` the value will not be changed.
    pub enable: Option<bool>,
    /// Recurrence information for the schedule.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` the infomration will not be changed. See *Appliance.Recovery.Backup.Schedules.RecurrenceInfo*
    pub recurrence_info: Option<crate::api::appliance::recovery::backup::schedules::RecurrenceInfo>,
    /// Retention information for the schedule.
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` the information will not be changed. See *Appliance.Recovery.Backup.Schedules.RetentionInfo*
    pub retention_info: Option<crate::api::appliance::recovery::backup::schedules::RetentionInfo>,
    /// Option to enable Postgres DB/ VCDB fast backup
    ///
    /// This property was added in __vSphere API 6.7__.
    ///
    /// If missing or `null` backup will proceed at slow rate
    pub fast_backup: Option<bool>,
    /// Whether the appliance verifies the backup server's identity - the TLS certificate for FTPS and HTTPS, or the SSH host key for SFTP - for backups on this schedule.
    ///
    /// This property was added in __vSphere API 9.1.2.0__.
    ///
    /// If missing or `null`, the value is not changed.
    pub verify_server_identity: Option<bool>,
    /// The backup server's identity, confirmed out-of-band by the administrator: for FTPS and HTTPS the leaf certificate, for SFTP the host key lines joined by newlines. Submit the value *POST /appliance/recovery/backup?action=get-server-identity* returned, unmodified.
    ///
    /// This property was added in __vSphere API 9.1.2.0__.
    ///
    /// If missing or `null`, the recorded identity is not changed - unless this update moves the schedule to a different protocol, host or port, in which case the recorded identity belongs to the previous server and is discarded.
    pub server_identity: Option<String>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

impl std::fmt::Debug for UpdateSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateSpec")
            .field("parts", &self.parts)
            .field("backup_password", &"<redacted>")
            .field("location", &self.location)
            .field("location_user", &self.location_user)
            .field("location_password", &"<redacted>")
            .field("enable", &self.enable)
            .field("recurrence_info", &self.recurrence_info)
            .field("retention_info", &self.retention_info)
            .field("fast_backup", &self.fast_backup)
            .field("verify_server_identity", &self.verify_server_identity)
            .field("server_identity", &self.server_identity)
            .finish_non_exhaustive()
    }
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
                    parts: ::core::option::Option::None,
                    backup_password: ::core::option::Option::None,
                    location: ::core::option::Option::None,
                    location_user: ::core::option::Option::None,
                    location_password: ::core::option::Option::None,
                    enable: ::core::option::Option::None,
                    recurrence_info: ::core::option::Option::None,
                    retention_info: ::core::option::Option::None,
                    fast_backup: ::core::option::Option::None,
                    verify_server_identity: ::core::option::Option::None,
                    server_identity: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<UpdateSpec>,
        parts: ::core::option::Option<::core::option::Option<Vec<String>>>,
        backup_password: ::core::option::Option<::core::option::Option<String>>,
        location: ::core::option::Option<::core::option::Option<String>>,
        location_user: ::core::option::Option<::core::option::Option<String>>,
        location_password: ::core::option::Option<::core::option::Option<String>>,
        enable: ::core::option::Option<::core::option::Option<bool>>,
        recurrence_info: ::core::option::Option<
            ::core::option::Option<
                crate::api::appliance::recovery::backup::schedules::RecurrenceInfo,
            >,
        >,
        retention_info: ::core::option::Option<
            ::core::option::Option<
                crate::api::appliance::recovery::backup::schedules::RetentionInfo,
            >,
        >,
        fast_backup: ::core::option::Option<::core::option::Option<bool>>,
        verify_server_identity: ::core::option::Option<::core::option::Option<bool>>,
        server_identity: ::core::option::Option<::core::option::Option<String>>,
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
                ("backup_password", 1usize),
                ("enable", 5usize),
                ("fast_backup", 8usize),
                ("location", 2usize),
                ("location_password", 4usize),
                ("location_user", 3usize),
                ("parts", 0usize),
                ("recurrence_info", 6usize),
                ("retention_info", 7usize),
                ("server_identity", 10usize),
                ("verify_server_identity", 9usize),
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
                "parts" if self.parts.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.parts),
                    )
                }
                "parts" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "backup_password" if self.backup_password.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.backup_password),
                    )
                }
                "backup_password" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "location" if self.location.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.location),
                    )
                }
                "location" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "location_user" if self.location_user.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.location_user),
                    )
                }
                "location_user" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "location_password" if self.location_password.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.location_password),
                    )
                }
                "location_password" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "enable" if self.enable.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.enable),
                    )
                }
                "enable" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
                "recurrence_info" if self.recurrence_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.recurrence_info),
                    )
                }
                "recurrence_info" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "retention_info" if self.retention_info.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.retention_info),
                    )
                }
                "retention_info" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "fast_backup" if self.fast_backup.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.fast_backup),
                    )
                }
                "fast_backup" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "verify_server_identity" if self.verify_server_identity.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.verify_server_identity),
                    )
                }
                "verify_server_identity" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "server_identity" if self.server_identity.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.server_identity),
                    )
                }
                "server_identity" => {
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
            *self.midiserde_out = ::core::option::Option::Some(UpdateSpec {
                parts: self.parts.take().flatten(),
                backup_password: self.backup_password.take().flatten(),
                location: self.location.take().flatten(),
                location_user: self.location_user.take().flatten(),
                location_password: self.location_password.take().flatten(),
                enable: self.enable.take().flatten(),
                recurrence_info: self.recurrence_info.take().flatten(),
                retention_info: self.retention_info.take().flatten(),
                fast_backup: self.fast_backup.take().flatten(),
                verify_server_identity: self.verify_server_identity.take().flatten(),
                server_identity: self.server_identity.take().flatten(),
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
            "backup_password",
            "enable",
            "fast_backup",
            "location",
            "location_password",
            "location_user",
            "parts",
            "recurrence_info",
            "retention_info",
            "server_identity",
            "verify_server_identity",
        ];
        KEYS.binary_search(&midiserde_key2).is_ok()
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
        fn midiserde_ready1(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                0usize => self.midiserde_data.parts.is_some(),
                1usize => self.midiserde_data.backup_password.is_some(),
                2usize => self.midiserde_data.location.is_some(),
                3usize => self.midiserde_data.location_user.is_some(),
                4usize => self.midiserde_data.location_password.is_some(),
                5usize => self.midiserde_data.enable.is_some(),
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
                        .parts
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("parts"),
                            midiserde_value11,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value12) = self
                        .midiserde_data
                        .backup_password
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("backup_password"),
                            midiserde_value12,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value13) = self
                        .midiserde_data
                        .location
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("location"),
                            midiserde_value13,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value14) = self
                        .midiserde_data
                        .location_user
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("location_user"),
                            midiserde_value14,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value15) = self
                        .midiserde_data
                        .location_password
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("location_password"),
                            midiserde_value15,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value16) = self
                        .midiserde_data
                        .enable
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("enable"),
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
                6usize => self.midiserde_data.recurrence_info.is_some(),
                7usize => self.midiserde_data.retention_info.is_some(),
                8usize => self.midiserde_data.fast_backup.is_some(),
                9usize => self.midiserde_data.verify_server_identity.is_some(),
                10usize => self.midiserde_data.server_identity.is_some(),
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
                        .recurrence_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("recurrence_info"),
                            midiserde_value17,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value18) = self
                        .midiserde_data
                        .retention_info
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("retention_info"),
                            midiserde_value18,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    if let ::core::option::Option::Some(ref midiserde_value19) = self
                        .midiserde_data
                        .fast_backup
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("fast_backup"),
                            midiserde_value19,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                9usize => {
                    if let ::core::option::Option::Some(ref midiserde_value20) = self
                        .midiserde_data
                        .verify_server_identity
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("verify_server_identity"),
                            midiserde_value20,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                10usize => {
                    if let ::core::option::Option::Some(ref midiserde_value21) = self
                        .midiserde_data
                        .server_identity
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("server_identity"),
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

