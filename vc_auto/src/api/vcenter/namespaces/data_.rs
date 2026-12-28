// Auto-generated data structures

/// The Vcenter.Namespaces.ResourceQuotaOptionsV1 schema represents the resource quota limits which can be applied on the namespace. Refer to [](https://kubernetes.io/docs/concepts/policy/resource-quotas) for information related to the properties of this object and what they map to.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug, Default)]
pub struct ResourceQuotaOptionsV1 {
    /// This is equivalent to 'limits.memory' option which is the maximum memory limit (in mebibytes) across all pods which exist in a non-terminal state in the namespace. This value translates to the memory limit on the ResourcePool in vCenter Server created for the namespace.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no memory limits are set on the ResourcePool for the namespace.
    pub memory_limit: Option<i64>,
    /// This represents the default memory limit (in mebibytes) for containers in the pod. This translates to default memory limit in a LimitRange object. Refer [ for information about LimitRange.](https://kubernetes.io/docs/tasks/administer-cluster/manage-resources/memory-default-namespace/)
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no default memory limits are set on containers in the pod.
    pub memory_limit_default: Option<i64>,
    /// This represents the default memory request (in mebibytes) for containers in the pod. This translates to default memory request in a LimitRange object. Refer [ for information about LimitRange.](https://kubernetes.io/docs/tasks/administer-cluster/manage-resources/memory-default-namespace/)
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no default memory requests are set on containers in the pod.
    pub memory_request_default: Option<i64>,
    /// This is equivalent to 'limits.cpu' option which is the maximum CPU limit (in MHz) across all pods which exist in a non-terminal state in the namespace. If specified, this limit should be at least 10 MHz. This value translates to the CPU limit on the ResourcePool in vCenter Server created for the namespace.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no CPU limits are set on the ResourcePool for the namespace.
    pub cpu_limit: Option<i64>,
    /// This represents the default cpu limit (in MHz) for containers in the pod.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no default CPU limits are set on containers in the pod. Refer [ for information about LimitRange. If specified, this limit should be at least 10 MHz.](https://kubernetes.io/docs/tasks/administer-cluster/manage-resources/memory-default-namespace/)
    pub cpu_limit_default: Option<i64>,
    /// This represents the default CPU request (in MHz) for containers in the pod.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no default CPU requests are set on containers in the pod. Refer [ for information about LimitRange. If specified, this field should be at least 10 MHz.](https://kubernetes.io/docs/tasks/administer-cluster/manage-resources/cpu-default-namespace/)
    pub cpu_request_default: Option<i64>,
    /// This represents 'requests.storage' option which is the maximum storage request (in mebibytes) across all persistent volume claims from pods which exist in a non-terminal state in the namespace.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no storage request limits are set on the namespace.
    pub storage_request_limit: Option<i64>,
    /// This represents 'pods' option which is the maximum number of pods which exist in a non-terminal state in the namespace.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no pod limits are set on the namespace.
    pub pod_count: Option<i64>,
    /// This represents 'count/services' option which is the maximum number of services in the namespace.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no service limits are set on the namespace.
    pub service_count: Option<i64>,
    /// This represents 'count/deployments.apps' option which is the maximum number of deployments in the namespace.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no deployment limits are set on the namespace.
    pub deployment_count: Option<i64>,
    /// This represents 'count/daemonsets.apps' option which is the maximum number of DaemonSets in the namespace.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no daemonset limits are set on the namespace.
    pub daemon_set_count: Option<i64>,
    /// This represents 'count/replicasets.apps' option which is the maximum number of ReplicaSets in the namespace.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no replicaset limits are set on the namespace.
    pub replica_set_count: Option<i64>,
    /// This represents 'count/replicationcontrollers' option which is the maximum number of ReplicationControllers in the namespace.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no replicationcontroller limits are set on the namespace.
    pub replication_controller_count: Option<i64>,
    /// This represents 'count/statefulsets.apps' option which is the maximum number of StatefulSets in the namespace.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no statefulset limits are set on the namespace.
    pub stateful_set_count: Option<i64>,
    /// This represents 'count/configmaps' option which is the maximum number of ConfigMaps in the namespace.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no configmap limits are set on the namespace.
    pub config_map_count: Option<i64>,
    /// This represents 'count/secrets' option which is the maximum number of secrets in the namespace.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no secret limits are set on the namespace.
    pub secret_count: Option<i64>,
    /// This represents 'count/persistentvolumeclaims' option which is the maximum number of PersistentVolumeClaims in the namespace.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no persistentvolumeclaim limits are set on the namespace.
    pub persistent_volume_claim_count: Option<i64>,
    /// This represents 'count/jobs.batch' option which is the maximum number jobs in the namespace.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, no job limits are set on the namespace.
    pub job_count: Option<i64>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ResourceQuotaOptionsV1 {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ResourceQuotaOptionsV1> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    memory_limit: ::core::option::Option::None,
                    memory_limit_default: ::core::option::Option::None,
                    memory_request_default: ::core::option::Option::None,
                    cpu_limit: ::core::option::Option::None,
                    cpu_limit_default: ::core::option::Option::None,
                    cpu_request_default: ::core::option::Option::None,
                    storage_request_limit: ::core::option::Option::None,
                    pod_count: ::core::option::Option::None,
                    service_count: ::core::option::Option::None,
                    deployment_count: ::core::option::Option::None,
                    daemon_set_count: ::core::option::Option::None,
                    replica_set_count: ::core::option::Option::None,
                    replication_controller_count: ::core::option::Option::None,
                    stateful_set_count: ::core::option::Option::None,
                    config_map_count: ::core::option::Option::None,
                    secret_count: ::core::option::Option::None,
                    persistent_volume_claim_count: ::core::option::Option::None,
                    job_count: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<ResourceQuotaOptionsV1>,
        memory_limit: ::core::option::Option<::core::option::Option<i64>>,
        memory_limit_default: ::core::option::Option<::core::option::Option<i64>>,
        memory_request_default: ::core::option::Option<::core::option::Option<i64>>,
        cpu_limit: ::core::option::Option<::core::option::Option<i64>>,
        cpu_limit_default: ::core::option::Option<::core::option::Option<i64>>,
        cpu_request_default: ::core::option::Option<::core::option::Option<i64>>,
        storage_request_limit: ::core::option::Option<::core::option::Option<i64>>,
        pod_count: ::core::option::Option<::core::option::Option<i64>>,
        service_count: ::core::option::Option<::core::option::Option<i64>>,
        deployment_count: ::core::option::Option<::core::option::Option<i64>>,
        daemon_set_count: ::core::option::Option<::core::option::Option<i64>>,
        replica_set_count: ::core::option::Option<::core::option::Option<i64>>,
        replication_controller_count: ::core::option::Option<
            ::core::option::Option<i64>,
        >,
        stateful_set_count: ::core::option::Option<::core::option::Option<i64>>,
        config_map_count: ::core::option::Option<::core::option::Option<i64>>,
        secret_count: ::core::option::Option<::core::option::Option<i64>>,
        persistent_volume_claim_count: ::core::option::Option<
            ::core::option::Option<i64>,
        >,
        job_count: ::core::option::Option<::core::option::Option<i64>>,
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
                ("config_map_count", 14usize),
                ("cpu_limit", 3usize),
                ("cpu_limit_default", 4usize),
                ("cpu_request_default", 5usize),
                ("daemon_set_count", 10usize),
                ("deployment_count", 9usize),
                ("job_count", 17usize),
                ("memory_limit", 0usize),
                ("memory_limit_default", 1usize),
                ("memory_request_default", 2usize),
                ("persistent_volume_claim_count", 16usize),
                ("pod_count", 7usize),
                ("replica_set_count", 11usize),
                ("replication_controller_count", 12usize),
                ("secret_count", 15usize),
                ("service_count", 8usize),
                ("stateful_set_count", 13usize),
                ("storage_request_limit", 6usize),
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
                "memory_limit" if self.memory_limit.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.memory_limit),
                    )
                }
                "memory_limit" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "memory_limit_default" if self.memory_limit_default.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.memory_limit_default),
                    )
                }
                "memory_limit_default" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "memory_request_default" if self.memory_request_default.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.memory_request_default),
                    )
                }
                "memory_request_default" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "cpu_limit" if self.cpu_limit.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cpu_limit),
                    )
                }
                "cpu_limit" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "cpu_limit_default" if self.cpu_limit_default.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cpu_limit_default),
                    )
                }
                "cpu_limit_default" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "cpu_request_default" if self.cpu_request_default.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cpu_request_default),
                    )
                }
                "cpu_request_default" => {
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
                "storage_request_limit" if self.storage_request_limit.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.storage_request_limit),
                    )
                }
                "storage_request_limit" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "pod_count" if self.pod_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.pod_count),
                    )
                }
                "pod_count" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "service_count" if self.service_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.service_count),
                    )
                }
                "service_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "deployment_count" if self.deployment_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.deployment_count),
                    )
                }
                "deployment_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "daemon_set_count" if self.daemon_set_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.daemon_set_count),
                    )
                }
                "daemon_set_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "replica_set_count" if self.replica_set_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.replica_set_count),
                    )
                }
                "replica_set_count" => {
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
                "replication_controller_count" if self
                    .replication_controller_count
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.replication_controller_count,
                        ),
                    )
                }
                "replication_controller_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "stateful_set_count" if self.stateful_set_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.stateful_set_count),
                    )
                }
                "stateful_set_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "config_map_count" if self.config_map_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.config_map_count),
                    )
                }
                "config_map_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "secret_count" if self.secret_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.secret_count),
                    )
                }
                "secret_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "persistent_volume_claim_count" if self
                    .persistent_volume_claim_count
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.persistent_volume_claim_count,
                        ),
                    )
                }
                "persistent_volume_claim_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "job_count" if self.job_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.job_count),
                    )
                }
                "job_count" => ::core::result::Result::Err(::midiserde::protocol::Error),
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
            *self.midiserde_out = ::core::option::Option::Some(ResourceQuotaOptionsV1 {
                memory_limit: self.memory_limit.take().flatten(),
                memory_limit_default: self.memory_limit_default.take().flatten(),
                memory_request_default: self.memory_request_default.take().flatten(),
                cpu_limit: self.cpu_limit.take().flatten(),
                cpu_limit_default: self.cpu_limit_default.take().flatten(),
                cpu_request_default: self.cpu_request_default.take().flatten(),
                storage_request_limit: self.storage_request_limit.take().flatten(),
                pod_count: self.pod_count.take().flatten(),
                service_count: self.service_count.take().flatten(),
                deployment_count: self.deployment_count.take().flatten(),
                daemon_set_count: self.daemon_set_count.take().flatten(),
                replica_set_count: self.replica_set_count.take().flatten(),
                replication_controller_count: self
                    .replication_controller_count
                    .take()
                    .flatten(),
                stateful_set_count: self.stateful_set_count.take().flatten(),
                config_map_count: self.config_map_count.take().flatten(),
                secret_count: self.secret_count.take().flatten(),
                persistent_volume_claim_count: self
                    .persistent_volume_claim_count
                    .take()
                    .flatten(),
                job_count: self.job_count.take().flatten(),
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
            "config_map_count",
            "cpu_limit",
            "cpu_limit_default",
            "cpu_request_default",
            "daemon_set_count",
            "deployment_count",
            "job_count",
            "memory_limit",
            "memory_limit_default",
            "memory_request_default",
            "persistent_volume_claim_count",
            "pod_count",
            "replica_set_count",
            "replication_controller_count",
            "secret_count",
            "service_count",
            "stateful_set_count",
            "storage_request_limit",
        ];
        KEYS.binary_search(&midiserde_key3).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ResourceQuotaOptionsV1,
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
                0usize => self.midiserde_data.memory_limit.is_some(),
                1usize => self.midiserde_data.memory_limit_default.is_some(),
                2usize => self.midiserde_data.memory_request_default.is_some(),
                3usize => self.midiserde_data.cpu_limit.is_some(),
                4usize => self.midiserde_data.cpu_limit_default.is_some(),
                5usize => self.midiserde_data.cpu_request_default.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value18) = self
                        .midiserde_data
                        .memory_limit
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("memory_limit"),
                            midiserde_value18,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value19) = self
                        .midiserde_data
                        .memory_limit_default
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("memory_limit_default"),
                            midiserde_value19,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value20) = self
                        .midiserde_data
                        .memory_request_default
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("memory_request_default"),
                            midiserde_value20,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value21) = self
                        .midiserde_data
                        .cpu_limit
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("cpu_limit"),
                            midiserde_value21,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value22) = self
                        .midiserde_data
                        .cpu_limit_default
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("cpu_limit_default"),
                            midiserde_value22,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value23) = self
                        .midiserde_data
                        .cpu_request_default
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("cpu_request_default"),
                            midiserde_value23,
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
                6usize => self.midiserde_data.storage_request_limit.is_some(),
                7usize => self.midiserde_data.pod_count.is_some(),
                8usize => self.midiserde_data.service_count.is_some(),
                9usize => self.midiserde_data.deployment_count.is_some(),
                10usize => self.midiserde_data.daemon_set_count.is_some(),
                11usize => self.midiserde_data.replica_set_count.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value24) = self
                        .midiserde_data
                        .storage_request_limit
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("storage_request_limit"),
                            midiserde_value24,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value25) = self
                        .midiserde_data
                        .pod_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("pod_count"),
                            midiserde_value25,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    if let ::core::option::Option::Some(ref midiserde_value26) = self
                        .midiserde_data
                        .service_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("service_count"),
                            midiserde_value26,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                9usize => {
                    if let ::core::option::Option::Some(ref midiserde_value27) = self
                        .midiserde_data
                        .deployment_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("deployment_count"),
                            midiserde_value27,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                10usize => {
                    if let ::core::option::Option::Some(ref midiserde_value28) = self
                        .midiserde_data
                        .daemon_set_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("daemon_set_count"),
                            midiserde_value28,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                11usize => {
                    if let ::core::option::Option::Some(ref midiserde_value29) = self
                        .midiserde_data
                        .replica_set_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("replica_set_count"),
                            midiserde_value29,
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
                12usize => self.midiserde_data.replication_controller_count.is_some(),
                13usize => self.midiserde_data.stateful_set_count.is_some(),
                14usize => self.midiserde_data.config_map_count.is_some(),
                15usize => self.midiserde_data.secret_count.is_some(),
                16usize => self.midiserde_data.persistent_volume_claim_count.is_some(),
                17usize => self.midiserde_data.job_count.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value30) = self
                        .midiserde_data
                        .replication_controller_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("replication_controller_count"),
                            midiserde_value30,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                13usize => {
                    if let ::core::option::Option::Some(ref midiserde_value31) = self
                        .midiserde_data
                        .stateful_set_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("stateful_set_count"),
                            midiserde_value31,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                14usize => {
                    if let ::core::option::Option::Some(ref midiserde_value32) = self
                        .midiserde_data
                        .config_map_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("config_map_count"),
                            midiserde_value32,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                15usize => {
                    if let ::core::option::Option::Some(ref midiserde_value33) = self
                        .midiserde_data
                        .secret_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("secret_count"),
                            midiserde_value33,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                16usize => {
                    if let ::core::option::Option::Some(ref midiserde_value34) = self
                        .midiserde_data
                        .persistent_volume_claim_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "persistent_volume_claim_count",
                            ),
                            midiserde_value34,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                17usize => {
                    if let ::core::option::Option::Some(ref midiserde_value35) = self
                        .midiserde_data
                        .job_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("job_count"),
                            midiserde_value35,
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
                if midiserde_index >= 18usize {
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
    impl ::midiserde::Serialize for ResourceQuotaOptionsV1 {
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

/// The Vcenter.Namespaces.ResourceQuotaOptionsV1Update schema represents the changes to resource quota limits which are set on the namespace. Refer to [ <\a> Kubernetes Resource Quota](https://kubernetes.io/docs/concepts/policy/resource-quotas) for information related to the properties of this object and what they map to.
///
/// This schema was added in __vSphere API 7.0.0.0__.
#[derive(Debug, Default)]
pub struct ResourceQuotaOptionsV1Update {
    /// This represents the new value for 'limits.memory' option which is equivalent to the maximum memory limit (in mebibytes) across all pods in the namespace. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_limit_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing memory limit on the ResourcePool will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_limit_unset* is missing or `null` or set to `false`.
    pub memory_limit: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_limit*. If this field is set to `true`, the existing memory limit on the ResourcePool is removed. If this field is set to `false`, the existing memory limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_limit*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing memory limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_limit*, if any.
    pub memory_limit_unset: Option<bool>,
    /// This represents the new value for the default memory limit (in mebibytes) for containers in the pod. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_limit_default_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing memory limit will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_limit_default_unset* is missing or `null` or set to `false`.
    pub memory_limit_default: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_limit_default*. If this field is set to `true`, the existing default memory limit on containers in the pod is removed. If this field is set to `false`, the existing default memory limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_limit_default*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing default memory limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_limit_default*, if any.
    pub memory_limit_default_unset: Option<bool>,
    /// This represents the new value for the default memory request (in mebibytes) for containers in the pod. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_request_default_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing memory request will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_request_default_unset* is missing or `null` or set to `false`.
    pub memory_request_default: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_request_default*. If this field is set to `true`, the existing default memory request on containers in the pod will be removed. If this field is set to `false`, the existing default memory request will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_request_default*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing default memory request will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_request_default*, if any.
    pub memory_request_default_unset: Option<bool>,
    /// This represents the new value for 'limits.cpu' option which is equivalent to the maximum CPU limit (in MHz) across all pods in the namespace. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.cpu_limit_unset* is set to `true`. If specified, this limit should be at least 10 MHz.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing CPU limit on the ResourcePool will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.cpu_limit_unset* is missing or `null` or set to `false`.
    pub cpu_limit: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.cpu_limit*. If this field is set to `true`, the existing CPU limit on the ResourcePool is removed. If this field is set to `false`, the existing CPU limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.cpu_limit*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing CPU limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.memory_limit*, if any.
    pub cpu_limit_unset: Option<bool>,
    /// This represents the new value for the default CPU limit (in Mhz) for containers in the pod. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.cpu_limit_default_unset* is set to `true`. If specified, this limit should be at least 10 MHz.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing default CPU limit will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.cpu_limit_default_unset* is missing or `null` or set to `false`.
    pub cpu_limit_default: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.cpu_limit_default*. If this field is set to `true`, the existing default CPU limit on containers in the pod is removed. If this field is set to `false`, the existing default CPU limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.cpu_limit_default*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing default CPU limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.cpu_limit_default*, if any.
    pub cpu_limit_default_unset: Option<bool>,
    /// This represents the new value for the default CPU request (in Mhz) for containers in the pod. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.cpu_request_default_unset* is set to `true`. If specified, this field should be at least 10 MHz.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing default CPU request will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.cpu_request_default_unset* is missing or `null` or set to `false`.
    pub cpu_request_default: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.cpu_request_default*. If this field is set to `true`, the existing default CPU request on containers in the pod is removed. If this field is set to `false`, the existing default CPU request will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.cpu_request_default*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing default CPU request will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.cpu_request_default*, if any.
    pub cpu_request_default_unset: Option<bool>,
    /// This represents the new value for 'requests.storage' which is the limit on storage requests (in mebibytes) across all persistent volume claims from pods in the namespace. This field is ignored if if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.storage_request_limit_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing storage request limit will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.storage_request_limit_unset* is missing or `null` or set to `false`. the namespace.
    pub storage_request_limit: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.storage_request_limit*. If this field is set to `true`, the existing storage request limit will be reset. If this field is set to `false`, the existing storage request limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.storage_request_limit*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing storage request limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.storage_request_limit*, if any.
    pub storage_request_limit_unset: Option<bool>,
    /// This represents the new value for 'podCount' option which is the maximum number of pods in the namespace. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.pod_count_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'podCount' limit will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.pod_count_unset* is missing or `null` or set to `false`.
    pub pod_count: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.pod_count*. If this field is set to `true`, the existing 'podCount' limit on the namespace will be reset. If this field is set to `false`, the existing CPU limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.pod_count*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'podCount' limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.pod_count*, if any.
    pub pod_count_unset: Option<bool>,
    /// This represents the new value for 'serviceCount' option which is the maximum number of services in the namespace. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.service_count_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'serviceCount' limit will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.service_count_unset* is missing or `null` or set to `false`.
    pub service_count: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.service_count*. If this field is set to `true`, the existing 'serviceCount' limit on the namespace will be reset. If this field is set to `false`, the existing service count limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.service_count*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'serviceCount' limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.service_count*, if any.
    pub service_count_unset: Option<bool>,
    /// This represents the new value for 'deploymentCount' option which is the maximum number of deployments in the namespace. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.deployment_count_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'deploymentCount' limit will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.deployment_count_unset* is missing or `null` or set to `false`.
    pub deployment_count: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.deployment_count*. If this field is set to `true`, the existing 'deploymentCount' limit on the namespace will be reset. If this field is set to `false`, the existing deployment count limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.deployment_count*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'deploymentCount' limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.deployment_count*, if any.
    pub deployment_count_unset: Option<bool>,
    /// This represents the new value for 'daemonSetCount' option which is the maximum number of DaemonSets in the namespace. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.daemon_set_count_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'daemonSetCount' limit will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.daemon_set_count_unset* is missing or `null` or set to `false`.
    pub daemon_set_count: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.daemon_set_count*. If this field is set to `true`, the existing 'daemonSetCount' limit on the namespace will be reset. If this field is set to `false`, the existing daemonset count limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.daemon_set_count*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'daemonSetCount' limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.daemon_set_count*, if any.
    pub daemon_set_count_unset: Option<bool>,
    /// This represents the new value for 'replicaSetCount' option which is the maximum number of ReplicaSets in the namespace. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.replica_set_count_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'replicaSetCount' limit will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.replica_set_count_unset* is missing or `null` or set to `false`.
    pub replica_set_count: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.replica_set_count*. If this field is set to `true`, the existing 'replicaSetCount' limit on the namespace will be reset. If this field is set to `false`, the existing replicaset count limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.replica_set_count*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'replicaSetCount' limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.replica_set_count*, if any.
    pub replica_set_count_unset: Option<bool>,
    /// This represents the new value for 'replicationControllerCount' option which is the maximum number of ReplicationControllers in the namespace. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.replication_controller_count_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'replicationControllerCount' limit will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.replication_controller_count_unset* is missing or `null` or set to `false`.
    pub replication_controller_count: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.replication_controller_count*. If this field is set to `true`, the existing 'replicationControllerCount' limit on the namespace will be reset. If this field is set to `false`, the existing replicationcontroller count limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.replication_controller_count*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'replicationControllerCount' limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.replication_controller_count*, if any.
    pub replication_controller_count_unset: Option<bool>,
    /// This represents the new value for 'statefulSetCount' option which is the maximum number of StatefulSets in the namespace. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.stateful_set_count_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'statefulSetCount' limit will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.stateful_set_count_unset* is missing or `null` or set to `false`.
    pub stateful_set_count: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.stateful_set_count*. If this field is set to `true`, the existing 'statefulSetCount' limit on the namespace will be reset. If this field is set to `false`, the existing statefulset count limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.stateful_set_count*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'statefulSetCount' limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.stateful_set_count*, if any.
    pub stateful_set_count_unset: Option<bool>,
    /// This represents the new value for 'configMapCount' option which is the maximum number of ConfigMaps in the namespace. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.config_map_count_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'configMapCount' limit will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.config_map_count_unset* is missing or `null` or set to `false`.
    pub config_map_count: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.config_map_count*. If this field is set to `true`, the existing 'configMapCount' limit on the namespace will be reset. If this field is set to `false`, the existing configmap count limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.config_map_count*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'configMapCount' limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.config_map_count*, if any.
    pub config_map_count_unset: Option<bool>,
    /// This represents the new value for 'secretCount' option which is the maximum number of secrets in the namespace. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.secret_count_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'secretCount' limit will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.secret_count_unset* is missing or `null` or set to `false`.
    pub secret_count: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.secret_count*. If this field is set to `true`, the existing 'secretCount' limit on the namespace will be reset. If this field is set to `false`, the existing secret count limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.secret_count*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'secretCount' limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.secret_count*, if any.
    pub secret_count_unset: Option<bool>,
    /// This represents the new value for 'persistentVolumeClaimCount' option which is the maximum number of PersistentVolumeClaims in the namespace. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.persistent_volume_claim_count_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'persistentVolumeClaimCount' limit will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.persistent_volume_claim_count_unset* is missing or `null` or set to `false`.
    pub persistent_volume_claim_count: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.persistent_volume_claim_count*. If this field is set to `true`, the existing 'persistentVolumeClaimCount' limit on the namespace will be reset. If this field is set to `false`, the existing replicationcontroller count limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.persistent_volume_claim_count*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'persistentVolumeClaimCount' limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.persistent_volume_claim_count*, if any.
    pub persistent_volume_claim_count_unset: Option<bool>,
    /// This represents the new value for 'jobCount' option which is the maximum number of jobs in the namespace. This field is ignored if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.job_count_unset* is set to `true`.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'jobCount' limit will be unchanged if *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.job_count_unset* is missing or `null` or set to `false`.
    pub job_count: Option<i64>,
    /// This represents the intent of the change to *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.job_count*. If this field is set to `true`, the existing 'jobCount' limit on the namespace will be reset. If this field is set to `false`, the existing secret count limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.job_count*, if any.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null`, the existing 'jobCount' limit will be changed to the value specified in *Vcenter.Namespaces.ResourceQuotaOptionsV1Update.job_count*, if any.
    pub job_count_unset: Option<bool>,
    /// Additional properties not defined in the schema.
    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown_fields: capture
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    impl ::midiserde::Deserialize for ResourceQuotaOptionsV1Update {
        fn begin(
            midiserde_out: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_out)
        }
    }
    impl ::midiserde::protocol::de::Visitor
    for MidiserdePlace<ResourceQuotaOptionsV1Update> {
        fn map(
            &mut self,
        ) -> ::midiserde::protocol::Result<
            ::std::boxed::Box<dyn ::midiserde::protocol::de::Map + '_>,
        > {
            ::core::result::Result::Ok(
                ::std::boxed::Box::new(MidiserdeRead {
                    midiserde_out: &mut self.out,
                    memory_limit: ::core::option::Option::None,
                    memory_limit_unset: ::core::option::Option::None,
                    memory_limit_default: ::core::option::Option::None,
                    memory_limit_default_unset: ::core::option::Option::None,
                    memory_request_default: ::core::option::Option::None,
                    memory_request_default_unset: ::core::option::Option::None,
                    cpu_limit: ::core::option::Option::None,
                    cpu_limit_unset: ::core::option::Option::None,
                    cpu_limit_default: ::core::option::Option::None,
                    cpu_limit_default_unset: ::core::option::Option::None,
                    cpu_request_default: ::core::option::Option::None,
                    cpu_request_default_unset: ::core::option::Option::None,
                    storage_request_limit: ::core::option::Option::None,
                    storage_request_limit_unset: ::core::option::Option::None,
                    pod_count: ::core::option::Option::None,
                    pod_count_unset: ::core::option::Option::None,
                    service_count: ::core::option::Option::None,
                    service_count_unset: ::core::option::Option::None,
                    deployment_count: ::core::option::Option::None,
                    deployment_count_unset: ::core::option::Option::None,
                    daemon_set_count: ::core::option::Option::None,
                    daemon_set_count_unset: ::core::option::Option::None,
                    replica_set_count: ::core::option::Option::None,
                    replica_set_count_unset: ::core::option::Option::None,
                    replication_controller_count: ::core::option::Option::None,
                    replication_controller_count_unset: ::core::option::Option::None,
                    stateful_set_count: ::core::option::Option::None,
                    stateful_set_count_unset: ::core::option::Option::None,
                    config_map_count: ::core::option::Option::None,
                    config_map_count_unset: ::core::option::Option::None,
                    secret_count: ::core::option::Option::None,
                    secret_count_unset: ::core::option::Option::None,
                    persistent_volume_claim_count: ::core::option::Option::None,
                    persistent_volume_claim_count_unset: ::core::option::Option::None,
                    job_count: ::core::option::Option::None,
                    job_count_unset: ::core::option::Option::None,
                    additional_properties_: ::std::collections::BTreeMap::new(),
                    midiserde_pending: ::core::option::Option::None,
                }),
            )
        }
    }
    struct MidiserdeRead<'midiserde_a> {
        midiserde_out: &'midiserde_a mut ::core::option::Option<
            ResourceQuotaOptionsV1Update,
        >,
        memory_limit: ::core::option::Option<::core::option::Option<i64>>,
        memory_limit_unset: ::core::option::Option<::core::option::Option<bool>>,
        memory_limit_default: ::core::option::Option<::core::option::Option<i64>>,
        memory_limit_default_unset: ::core::option::Option<::core::option::Option<bool>>,
        memory_request_default: ::core::option::Option<::core::option::Option<i64>>,
        memory_request_default_unset: ::core::option::Option<
            ::core::option::Option<bool>,
        >,
        cpu_limit: ::core::option::Option<::core::option::Option<i64>>,
        cpu_limit_unset: ::core::option::Option<::core::option::Option<bool>>,
        cpu_limit_default: ::core::option::Option<::core::option::Option<i64>>,
        cpu_limit_default_unset: ::core::option::Option<::core::option::Option<bool>>,
        cpu_request_default: ::core::option::Option<::core::option::Option<i64>>,
        cpu_request_default_unset: ::core::option::Option<::core::option::Option<bool>>,
        storage_request_limit: ::core::option::Option<::core::option::Option<i64>>,
        storage_request_limit_unset: ::core::option::Option<
            ::core::option::Option<bool>,
        >,
        pod_count: ::core::option::Option<::core::option::Option<i64>>,
        pod_count_unset: ::core::option::Option<::core::option::Option<bool>>,
        service_count: ::core::option::Option<::core::option::Option<i64>>,
        service_count_unset: ::core::option::Option<::core::option::Option<bool>>,
        deployment_count: ::core::option::Option<::core::option::Option<i64>>,
        deployment_count_unset: ::core::option::Option<::core::option::Option<bool>>,
        daemon_set_count: ::core::option::Option<::core::option::Option<i64>>,
        daemon_set_count_unset: ::core::option::Option<::core::option::Option<bool>>,
        replica_set_count: ::core::option::Option<::core::option::Option<i64>>,
        replica_set_count_unset: ::core::option::Option<::core::option::Option<bool>>,
        replication_controller_count: ::core::option::Option<
            ::core::option::Option<i64>,
        >,
        replication_controller_count_unset: ::core::option::Option<
            ::core::option::Option<bool>,
        >,
        stateful_set_count: ::core::option::Option<::core::option::Option<i64>>,
        stateful_set_count_unset: ::core::option::Option<::core::option::Option<bool>>,
        config_map_count: ::core::option::Option<::core::option::Option<i64>>,
        config_map_count_unset: ::core::option::Option<::core::option::Option<bool>>,
        secret_count: ::core::option::Option<::core::option::Option<i64>>,
        secret_count_unset: ::core::option::Option<::core::option::Option<bool>>,
        persistent_volume_claim_count: ::core::option::Option<
            ::core::option::Option<i64>,
        >,
        persistent_volume_claim_count_unset: ::core::option::Option<
            ::core::option::Option<bool>,
        >,
        job_count: ::core::option::Option<::core::option::Option<i64>>,
        job_count_unset: ::core::option::Option<::core::option::Option<bool>>,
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
                ("config_map_count", 28usize),
                ("config_map_count_unset", 29usize),
                ("cpu_limit", 6usize),
                ("cpu_limit_default", 8usize),
                ("cpu_limit_default_unset", 9usize),
                ("cpu_limit_unset", 7usize),
                ("cpu_request_default", 10usize),
                ("cpu_request_default_unset", 11usize),
                ("daemon_set_count", 20usize),
                ("daemon_set_count_unset", 21usize),
                ("deployment_count", 18usize),
                ("deployment_count_unset", 19usize),
                ("job_count", 34usize),
                ("job_count_unset", 35usize),
                ("memory_limit", 0usize),
                ("memory_limit_default", 2usize),
                ("memory_limit_default_unset", 3usize),
                ("memory_limit_unset", 1usize),
                ("memory_request_default", 4usize),
                ("memory_request_default_unset", 5usize),
                ("persistent_volume_claim_count", 32usize),
                ("persistent_volume_claim_count_unset", 33usize),
                ("pod_count", 14usize),
                ("pod_count_unset", 15usize),
                ("replica_set_count", 22usize),
                ("replica_set_count_unset", 23usize),
                ("replication_controller_count", 24usize),
                ("replication_controller_count_unset", 25usize),
                ("secret_count", 30usize),
                ("secret_count_unset", 31usize),
                ("service_count", 16usize),
                ("service_count_unset", 17usize),
                ("stateful_set_count", 26usize),
                ("stateful_set_count_unset", 27usize),
                ("storage_request_limit", 12usize),
                ("storage_request_limit_unset", 13usize),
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
                "memory_limit" if self.memory_limit.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.memory_limit),
                    )
                }
                "memory_limit" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "memory_limit_unset" if self.memory_limit_unset.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.memory_limit_unset),
                    )
                }
                "memory_limit_unset" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "memory_limit_default" if self.memory_limit_default.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.memory_limit_default),
                    )
                }
                "memory_limit_default" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "memory_limit_default_unset" if self
                    .memory_limit_default_unset
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.memory_limit_default_unset,
                        ),
                    )
                }
                "memory_limit_default_unset" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "memory_request_default" if self.memory_request_default.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.memory_request_default),
                    )
                }
                "memory_request_default" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "memory_request_default_unset" if self
                    .memory_request_default_unset
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.memory_request_default_unset,
                        ),
                    )
                }
                "memory_request_default_unset" => {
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
                "cpu_limit" if self.cpu_limit.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cpu_limit),
                    )
                }
                "cpu_limit" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "cpu_limit_unset" if self.cpu_limit_unset.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cpu_limit_unset),
                    )
                }
                "cpu_limit_unset" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "cpu_limit_default" if self.cpu_limit_default.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cpu_limit_default),
                    )
                }
                "cpu_limit_default" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "cpu_limit_default_unset" if self.cpu_limit_default_unset.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.cpu_limit_default_unset,
                        ),
                    )
                }
                "cpu_limit_default_unset" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "cpu_request_default" if self.cpu_request_default.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.cpu_request_default),
                    )
                }
                "cpu_request_default" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "cpu_request_default_unset" if self
                    .cpu_request_default_unset
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.cpu_request_default_unset,
                        ),
                    )
                }
                "cpu_request_default_unset" => {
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
                "storage_request_limit" if self.storage_request_limit.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.storage_request_limit),
                    )
                }
                "storage_request_limit" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "storage_request_limit_unset" if self
                    .storage_request_limit_unset
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.storage_request_limit_unset,
                        ),
                    )
                }
                "storage_request_limit_unset" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "pod_count" if self.pod_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.pod_count),
                    )
                }
                "pod_count" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "pod_count_unset" if self.pod_count_unset.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.pod_count_unset),
                    )
                }
                "pod_count_unset" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "service_count" if self.service_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.service_count),
                    )
                }
                "service_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "service_count_unset" if self.service_count_unset.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.service_count_unset),
                    )
                }
                "service_count_unset" => {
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
                "deployment_count" if self.deployment_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.deployment_count),
                    )
                }
                "deployment_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "deployment_count_unset" if self.deployment_count_unset.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.deployment_count_unset),
                    )
                }
                "deployment_count_unset" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "daemon_set_count" if self.daemon_set_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.daemon_set_count),
                    )
                }
                "daemon_set_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "daemon_set_count_unset" if self.daemon_set_count_unset.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.daemon_set_count_unset),
                    )
                }
                "daemon_set_count_unset" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "replica_set_count" if self.replica_set_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.replica_set_count),
                    )
                }
                "replica_set_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "replica_set_count_unset" if self.replica_set_count_unset.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.replica_set_count_unset,
                        ),
                    )
                }
                "replica_set_count_unset" => {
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
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "replication_controller_count" if self
                    .replication_controller_count
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.replication_controller_count,
                        ),
                    )
                }
                "replication_controller_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "replication_controller_count_unset" if self
                    .replication_controller_count_unset
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.replication_controller_count_unset,
                        ),
                    )
                }
                "replication_controller_count_unset" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "stateful_set_count" if self.stateful_set_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.stateful_set_count),
                    )
                }
                "stateful_set_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "stateful_set_count_unset" if self.stateful_set_count_unset.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.stateful_set_count_unset,
                        ),
                    )
                }
                "stateful_set_count_unset" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "config_map_count" if self.config_map_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.config_map_count),
                    )
                }
                "config_map_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "config_map_count_unset" if self.config_map_count_unset.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.config_map_count_unset),
                    )
                }
                "config_map_count_unset" => {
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
        fn midiserde_keys6(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match midiserde_key {
                "secret_count" if self.secret_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.secret_count),
                    )
                }
                "secret_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "secret_count_unset" if self.secret_count_unset.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.secret_count_unset),
                    )
                }
                "secret_count_unset" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "persistent_volume_claim_count" if self
                    .persistent_volume_claim_count
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.persistent_volume_claim_count,
                        ),
                    )
                }
                "persistent_volume_claim_count" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "persistent_volume_claim_count_unset" if self
                    .persistent_volume_claim_count_unset
                    .is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(
                            &mut self.persistent_volume_claim_count_unset,
                        ),
                    )
                }
                "persistent_volume_claim_count_unset" => {
                    ::core::result::Result::Err(::midiserde::protocol::Error)
                }
                "job_count" if self.job_count.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.job_count),
                    )
                }
                "job_count" => ::core::result::Result::Err(::midiserde::protocol::Error),
                "job_count_unset" if self.job_count_unset.is_none() => {
                    ::core::result::Result::Ok(
                        ::midiserde::Deserialize::begin(&mut self.job_count_unset),
                    )
                }
                "job_count_unset" => {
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
        fn midiserde_keys7(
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
        fn midiserde_keys8(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key2: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 6usize {
                self.midiserde_keys1(midiserde_key2)
            } else {
                self.midiserde_keys7(midiserde_slot4, midiserde_key2)
            }
        }
        fn midiserde_keys9(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key3: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 30usize {
                self.midiserde_keys5(midiserde_key3)
            } else {
                self.midiserde_keys6(midiserde_key3)
            }
        }
        fn midiserde_keys10(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key4: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 24usize {
                self.midiserde_keys4(midiserde_key4)
            } else {
                self.midiserde_keys9(midiserde_slot4, midiserde_key4)
            }
        }
        fn midiserde_keys11(
            &mut self,
            midiserde_slot4: ::core::primitive::usize,
            midiserde_key5: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            if midiserde_slot4 < 18usize {
                self.midiserde_keys8(midiserde_slot4, midiserde_key5)
            } else {
                self.midiserde_keys10(midiserde_slot4, midiserde_key5)
            }
        }
        fn midiserde_keys(
            &mut self,
            midiserde_key: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<&mut dyn ::midiserde::protocol::de::Visitor> {
            match Self::midiserde_slot3(midiserde_key) {
                ::core::option::Option::Some(ref midiserde_slot4) => {
                    self.midiserde_keys11(*midiserde_slot4, midiserde_key)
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
            *self.midiserde_out = ::core::option::Option::Some(ResourceQuotaOptionsV1Update {
                memory_limit: self.memory_limit.take().flatten(),
                memory_limit_unset: self.memory_limit_unset.take().flatten(),
                memory_limit_default: self.memory_limit_default.take().flatten(),
                memory_limit_default_unset: self
                    .memory_limit_default_unset
                    .take()
                    .flatten(),
                memory_request_default: self.memory_request_default.take().flatten(),
                memory_request_default_unset: self
                    .memory_request_default_unset
                    .take()
                    .flatten(),
                cpu_limit: self.cpu_limit.take().flatten(),
                cpu_limit_unset: self.cpu_limit_unset.take().flatten(),
                cpu_limit_default: self.cpu_limit_default.take().flatten(),
                cpu_limit_default_unset: self.cpu_limit_default_unset.take().flatten(),
                cpu_request_default: self.cpu_request_default.take().flatten(),
                cpu_request_default_unset: self
                    .cpu_request_default_unset
                    .take()
                    .flatten(),
                storage_request_limit: self.storage_request_limit.take().flatten(),
                storage_request_limit_unset: self
                    .storage_request_limit_unset
                    .take()
                    .flatten(),
                pod_count: self.pod_count.take().flatten(),
                pod_count_unset: self.pod_count_unset.take().flatten(),
                service_count: self.service_count.take().flatten(),
                service_count_unset: self.service_count_unset.take().flatten(),
                deployment_count: self.deployment_count.take().flatten(),
                deployment_count_unset: self.deployment_count_unset.take().flatten(),
                daemon_set_count: self.daemon_set_count.take().flatten(),
                daemon_set_count_unset: self.daemon_set_count_unset.take().flatten(),
                replica_set_count: self.replica_set_count.take().flatten(),
                replica_set_count_unset: self.replica_set_count_unset.take().flatten(),
                replication_controller_count: self
                    .replication_controller_count
                    .take()
                    .flatten(),
                replication_controller_count_unset: self
                    .replication_controller_count_unset
                    .take()
                    .flatten(),
                stateful_set_count: self.stateful_set_count.take().flatten(),
                stateful_set_count_unset: self.stateful_set_count_unset.take().flatten(),
                config_map_count: self.config_map_count.take().flatten(),
                config_map_count_unset: self.config_map_count_unset.take().flatten(),
                secret_count: self.secret_count.take().flatten(),
                secret_count_unset: self.secret_count_unset.take().flatten(),
                persistent_volume_claim_count: self
                    .persistent_volume_claim_count
                    .take()
                    .flatten(),
                persistent_volume_claim_count_unset: self
                    .persistent_volume_claim_count_unset
                    .take()
                    .flatten(),
                job_count: self.job_count.take().flatten(),
                job_count_unset: self.job_count_unset.take().flatten(),
                additional_properties_: ::core::mem::take(
                    &mut self.additional_properties_,
                ),
            });
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_reserved(
        midiserde_key6: &::core::primitive::str,
    ) -> ::core::primitive::bool {
        const KEYS: &[&::core::primitive::str] = &[
            "config_map_count",
            "config_map_count_unset",
            "cpu_limit",
            "cpu_limit_default",
            "cpu_limit_default_unset",
            "cpu_limit_unset",
            "cpu_request_default",
            "cpu_request_default_unset",
            "daemon_set_count",
            "daemon_set_count_unset",
            "deployment_count",
            "deployment_count_unset",
            "job_count",
            "job_count_unset",
            "memory_limit",
            "memory_limit_default",
            "memory_limit_default_unset",
            "memory_limit_unset",
            "memory_request_default",
            "memory_request_default_unset",
            "persistent_volume_claim_count",
            "persistent_volume_claim_count_unset",
            "pod_count",
            "pod_count_unset",
            "replica_set_count",
            "replica_set_count_unset",
            "replication_controller_count",
            "replication_controller_count_unset",
            "secret_count",
            "secret_count_unset",
            "service_count",
            "service_count_unset",
            "stateful_set_count",
            "stateful_set_count_unset",
            "storage_request_limit",
            "storage_request_limit_unset",
        ];
        KEYS.binary_search(&midiserde_key6).is_ok()
    }
    struct MidiserdeMap<'midiserde_b> {
        midiserde_data: &'midiserde_b ResourceQuotaOptionsV1Update,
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
                0usize => self.midiserde_data.memory_limit.is_some(),
                1usize => self.midiserde_data.memory_limit_unset.is_some(),
                2usize => self.midiserde_data.memory_limit_default.is_some(),
                3usize => self.midiserde_data.memory_limit_default_unset.is_some(),
                4usize => self.midiserde_data.memory_request_default.is_some(),
                5usize => self.midiserde_data.memory_request_default_unset.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value36) = self
                        .midiserde_data
                        .memory_limit
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("memory_limit"),
                            midiserde_value36,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                1usize => {
                    if let ::core::option::Option::Some(ref midiserde_value37) = self
                        .midiserde_data
                        .memory_limit_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("memory_limit_unset"),
                            midiserde_value37,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                2usize => {
                    if let ::core::option::Option::Some(ref midiserde_value38) = self
                        .midiserde_data
                        .memory_limit_default
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("memory_limit_default"),
                            midiserde_value38,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                3usize => {
                    if let ::core::option::Option::Some(ref midiserde_value39) = self
                        .midiserde_data
                        .memory_limit_default_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("memory_limit_default_unset"),
                            midiserde_value39,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                4usize => {
                    if let ::core::option::Option::Some(ref midiserde_value40) = self
                        .midiserde_data
                        .memory_request_default
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("memory_request_default"),
                            midiserde_value40,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                5usize => {
                    if let ::core::option::Option::Some(ref midiserde_value41) = self
                        .midiserde_data
                        .memory_request_default_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("memory_request_default_unset"),
                            midiserde_value41,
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
                6usize => self.midiserde_data.cpu_limit.is_some(),
                7usize => self.midiserde_data.cpu_limit_unset.is_some(),
                8usize => self.midiserde_data.cpu_limit_default.is_some(),
                9usize => self.midiserde_data.cpu_limit_default_unset.is_some(),
                10usize => self.midiserde_data.cpu_request_default.is_some(),
                11usize => self.midiserde_data.cpu_request_default_unset.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value42) = self
                        .midiserde_data
                        .cpu_limit
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("cpu_limit"),
                            midiserde_value42,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                7usize => {
                    if let ::core::option::Option::Some(ref midiserde_value43) = self
                        .midiserde_data
                        .cpu_limit_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("cpu_limit_unset"),
                            midiserde_value43,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                8usize => {
                    if let ::core::option::Option::Some(ref midiserde_value44) = self
                        .midiserde_data
                        .cpu_limit_default
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("cpu_limit_default"),
                            midiserde_value44,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                9usize => {
                    if let ::core::option::Option::Some(ref midiserde_value45) = self
                        .midiserde_data
                        .cpu_limit_default_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("cpu_limit_default_unset"),
                            midiserde_value45,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                10usize => {
                    if let ::core::option::Option::Some(ref midiserde_value46) = self
                        .midiserde_data
                        .cpu_request_default
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("cpu_request_default"),
                            midiserde_value46,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                11usize => {
                    if let ::core::option::Option::Some(ref midiserde_value47) = self
                        .midiserde_data
                        .cpu_request_default_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("cpu_request_default_unset"),
                            midiserde_value47,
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
                12usize => self.midiserde_data.storage_request_limit.is_some(),
                13usize => self.midiserde_data.storage_request_limit_unset.is_some(),
                14usize => self.midiserde_data.pod_count.is_some(),
                15usize => self.midiserde_data.pod_count_unset.is_some(),
                16usize => self.midiserde_data.service_count.is_some(),
                17usize => self.midiserde_data.service_count_unset.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value48) = self
                        .midiserde_data
                        .storage_request_limit
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("storage_request_limit"),
                            midiserde_value48,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                13usize => {
                    if let ::core::option::Option::Some(ref midiserde_value49) = self
                        .midiserde_data
                        .storage_request_limit_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("storage_request_limit_unset"),
                            midiserde_value49,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                14usize => {
                    if let ::core::option::Option::Some(ref midiserde_value50) = self
                        .midiserde_data
                        .pod_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("pod_count"),
                            midiserde_value50,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                15usize => {
                    if let ::core::option::Option::Some(ref midiserde_value51) = self
                        .midiserde_data
                        .pod_count_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("pod_count_unset"),
                            midiserde_value51,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                16usize => {
                    if let ::core::option::Option::Some(ref midiserde_value52) = self
                        .midiserde_data
                        .service_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("service_count"),
                            midiserde_value52,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                17usize => {
                    if let ::core::option::Option::Some(ref midiserde_value53) = self
                        .midiserde_data
                        .service_count_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("service_count_unset"),
                            midiserde_value53,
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
                18usize => self.midiserde_data.deployment_count.is_some(),
                19usize => self.midiserde_data.deployment_count_unset.is_some(),
                20usize => self.midiserde_data.daemon_set_count.is_some(),
                21usize => self.midiserde_data.daemon_set_count_unset.is_some(),
                22usize => self.midiserde_data.replica_set_count.is_some(),
                23usize => self.midiserde_data.replica_set_count_unset.is_some(),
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
                    if let ::core::option::Option::Some(ref midiserde_value54) = self
                        .midiserde_data
                        .deployment_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("deployment_count"),
                            midiserde_value54,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                19usize => {
                    if let ::core::option::Option::Some(ref midiserde_value55) = self
                        .midiserde_data
                        .deployment_count_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("deployment_count_unset"),
                            midiserde_value55,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                20usize => {
                    if let ::core::option::Option::Some(ref midiserde_value56) = self
                        .midiserde_data
                        .daemon_set_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("daemon_set_count"),
                            midiserde_value56,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                21usize => {
                    if let ::core::option::Option::Some(ref midiserde_value57) = self
                        .midiserde_data
                        .daemon_set_count_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("daemon_set_count_unset"),
                            midiserde_value57,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                22usize => {
                    if let ::core::option::Option::Some(ref midiserde_value58) = self
                        .midiserde_data
                        .replica_set_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("replica_set_count"),
                            midiserde_value58,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                23usize => {
                    if let ::core::option::Option::Some(ref midiserde_value59) = self
                        .midiserde_data
                        .replica_set_count_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("replica_set_count_unset"),
                            midiserde_value59,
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
            match midiserde_index {
                24usize => self.midiserde_data.replication_controller_count.is_some(),
                25usize => {
                    self.midiserde_data.replication_controller_count_unset.is_some()
                }
                26usize => self.midiserde_data.stateful_set_count.is_some(),
                27usize => self.midiserde_data.stateful_set_count_unset.is_some(),
                28usize => self.midiserde_data.config_map_count.is_some(),
                29usize => self.midiserde_data.config_map_count_unset.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps5(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                24usize => {
                    if let ::core::option::Option::Some(ref midiserde_value60) = self
                        .midiserde_data
                        .replication_controller_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("replication_controller_count"),
                            midiserde_value60,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                25usize => {
                    if let ::core::option::Option::Some(ref midiserde_value61) = self
                        .midiserde_data
                        .replication_controller_count_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "replication_controller_count_unset",
                            ),
                            midiserde_value61,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                26usize => {
                    if let ::core::option::Option::Some(ref midiserde_value62) = self
                        .midiserde_data
                        .stateful_set_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("stateful_set_count"),
                            midiserde_value62,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                27usize => {
                    if let ::core::option::Option::Some(ref midiserde_value63) = self
                        .midiserde_data
                        .stateful_set_count_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("stateful_set_count_unset"),
                            midiserde_value63,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                28usize => {
                    if let ::core::option::Option::Some(ref midiserde_value64) = self
                        .midiserde_data
                        .config_map_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("config_map_count"),
                            midiserde_value64,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                29usize => {
                    if let ::core::option::Option::Some(ref midiserde_value65) = self
                        .midiserde_data
                        .config_map_count_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("config_map_count_unset"),
                            midiserde_value65,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready6(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            match midiserde_index {
                30usize => self.midiserde_data.secret_count.is_some(),
                31usize => self.midiserde_data.secret_count_unset.is_some(),
                32usize => self.midiserde_data.persistent_volume_claim_count.is_some(),
                33usize => {
                    self.midiserde_data.persistent_volume_claim_count_unset.is_some()
                }
                34usize => self.midiserde_data.job_count.is_some(),
                35usize => self.midiserde_data.job_count_unset.is_some(),
                _ => false,
            }
        }
        fn midiserde_steps6(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            match midiserde_index {
                30usize => {
                    if let ::core::option::Option::Some(ref midiserde_value66) = self
                        .midiserde_data
                        .secret_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("secret_count"),
                            midiserde_value66,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                31usize => {
                    if let ::core::option::Option::Some(ref midiserde_value67) = self
                        .midiserde_data
                        .secret_count_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("secret_count_unset"),
                            midiserde_value67,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                32usize => {
                    if let ::core::option::Option::Some(ref midiserde_value68) = self
                        .midiserde_data
                        .persistent_volume_claim_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "persistent_volume_claim_count",
                            ),
                            midiserde_value68,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                33usize => {
                    if let ::core::option::Option::Some(ref midiserde_value69) = self
                        .midiserde_data
                        .persistent_volume_claim_count_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed(
                                "persistent_volume_claim_count_unset",
                            ),
                            midiserde_value69,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                34usize => {
                    if let ::core::option::Option::Some(ref midiserde_value70) = self
                        .midiserde_data
                        .job_count
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("job_count"),
                            midiserde_value70,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                35usize => {
                    if let ::core::option::Option::Some(ref midiserde_value71) = self
                        .midiserde_data
                        .job_count_unset
                    {
                        ::core::option::Option::Some((
                            ::std::borrow::Cow::Borrowed("job_count_unset"),
                            midiserde_value71,
                        ))
                    } else {
                        ::core::option::Option::None
                    }
                }
                _ => ::core::option::Option::None,
            }
        }
        fn midiserde_ready7(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 12usize {
                self.midiserde_ready2(midiserde_index)
            } else {
                self.midiserde_ready3(midiserde_index)
            }
        }
        fn midiserde_ready8(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 6usize {
                self.midiserde_ready1(midiserde_index)
            } else {
                self.midiserde_ready7(midiserde_index)
            }
        }
        fn midiserde_ready9(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 30usize {
                self.midiserde_ready5(midiserde_index)
            } else {
                self.midiserde_ready6(midiserde_index)
            }
        }
        fn midiserde_ready10(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 24usize {
                self.midiserde_ready4(midiserde_index)
            } else {
                self.midiserde_ready9(midiserde_index)
            }
        }
        fn midiserde_ready(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::primitive::bool {
            if midiserde_index < 18usize {
                self.midiserde_ready8(midiserde_index)
            } else {
                self.midiserde_ready10(midiserde_index)
            }
        }
        fn midiserde_steps7(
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
        fn midiserde_steps8(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 6usize {
                self.midiserde_steps1(midiserde_index)
            } else {
                self.midiserde_steps7(midiserde_index)
            }
        }
        fn midiserde_steps9(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 30usize {
                self.midiserde_steps5(midiserde_index)
            } else {
                self.midiserde_steps6(midiserde_index)
            }
        }
        fn midiserde_steps10(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 24usize {
                self.midiserde_steps4(midiserde_index)
            } else {
                self.midiserde_steps9(midiserde_index)
            }
        }
        fn midiserde_steps(
            &self,
            midiserde_index: ::core::primitive::usize,
        ) -> ::core::option::Option<
            (::std::borrow::Cow<'_, ::core::primitive::str>, &dyn ::midiserde::Serialize),
        > {
            if midiserde_index < 18usize {
                self.midiserde_steps8(midiserde_index)
            } else {
                self.midiserde_steps10(midiserde_index)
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
                if midiserde_index >= 36usize {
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
    impl ::midiserde::Serialize for ResourceQuotaOptionsV1Update {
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

