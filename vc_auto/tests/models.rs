use std::collections::BTreeMap;

use vc_auto::bindings::appliance::local_accounts::Config;
use vc_auto::bindings::appliance::timesync::TimeSyncMode;
use vc_auto::bindings::cis::tagging::category::{CreateSpec, UpdateSpec};
use vc_auto::bindings::cis::tagging::category_model::Cardinality;
use vc_auto::bindings::cis::tagging::CategoryModel;
use vc_auto::bindings::content::security_policies::Info as SecurityPolicyInfo;
use vc_auto::bindings::content::SecurityRuleType;
use vc_auto::bindings::esx::settings::{
    AlternativeImageInfo, BaseImageInfo, ComponentCompliance, ComponentInfo, SoftwareInfo,
};
use vc_auto::bindings::oauth_2::errors::error::Type as OauthErrorType;
use vc_auto::bindings::oauth_2::errors::{Error as OauthError, InvalidClient};
use vc_auto::bindings::support_::Base64Bytes;
use vc_auto::bindings::vapi::metadata::metamodel::generic_instantiation::GenericType;
use vc_auto::bindings::vapi::metadata::metamodel::type_::Category as TypeCategory;
use vc_auto::bindings::vapi::metadata::metamodel::{GenericInstantiation, Type as MetaType};
use vc_auto::bindings::vapi::std::errors::error::Type as VapiErrorType;
use vc_auto::bindings::vapi::std::errors::NotFound;
use vc_auto::bindings::vcenter::authorization::roles::ListItem;
use vc_auto::bindings::vcenter::compute::policies::capabilities::vm_vm_anti_affinity::CreateSpec as AntiAffinityCreateSpec;
use vc_auto::bindings::vcenter::compute::policies::CreateSpec as PolicyCreateSpec;
use vc_auto::bindings::vcenter::host::entropy::external_pool::AddSpec;
use vc_auto::bindings::vcenter::storage::policies::compliance::vm::Info as VmComplianceInfo;
use vc_auto::bindings::vcenter::storage::policies::compliance::Summary as ComplianceSummary;
use vc_auto::bindings::vcenter::tokenservice::Error as TokenError;
use vc_auto::bindings::vcenter::trusted_infrastructure::hosts::hardware::tpm::event_log::Info as EventLogInfo;
use vc_auto::bindings::vcenter::trusted_infrastructure::hosts::hardware::tpm::event_log::Type as EventLogType;
use vc_auto::bindings::vcenter::trusted_infrastructure::hosts::hardware::tpm::{
    HashAlgorithm, PcrBank,
};

fn extras() -> BTreeMap<String, midiserde::json::Value> {
    BTreeMap::new()
}

fn key_count(json: &str, key: &str) -> usize {
    json.matches(&format!("\"{key}\":")).count()
}

#[test]
fn category_fixture_reads_and_public_paths() {
    let model: CategoryModel =
        midiserde::json::from_str(include_str!("fixtures/category-1.json")).unwrap();
    assert_eq!(model.id, "category-1");
    assert_eq!(model.cardinality, Cardinality::Single);
    assert_eq!(model.associable_types, vec!["category-1-value".to_string()]);
    assert!(model.used_by.is_empty());

    let ids: Vec<String> = midiserde::json::from_str(include_str!("fixtures/list.json")).unwrap();
    assert_eq!(ids.len(), 6);

    let missing: NotFound =
        midiserde::json::from_str(include_str!("fixtures/missing-error.json")).unwrap();
    assert_eq!(missing.error_type, Some(VapiErrorType::NotFound));
    assert!(missing.messages.is_empty());
}

#[test]
fn unknown_enum_and_extras_round_trip() {
    let model: CategoryModel = midiserde::json::from_str(
        r#"{
            "id":"cat-1","name":"os","description":"guest OS","cardinality":"FUTURE",
            "associable_types":[],"used_by":[],
            "future":{"nested":true,"n":2}
        }"#,
    )
    .unwrap();
    assert_eq!(model.cardinality, Cardinality::Other_("FUTURE".into()));
    let extra = model.additional_properties_.get("future").unwrap();
    match extra {
        midiserde::json::Value::Object(nested) => {
            assert!(matches!(
                nested.get("nested"),
                Some(midiserde::json::Value::Bool(true))
            ));
        }
        other => panic!("{other:?}"),
    }
    let encoded = midiserde::json::to_string(&model);
    assert!(encoded.contains(r#""cardinality":"FUTURE""#));
    assert_eq!(key_count(&encoded, "cardinality"), 1);
}

#[test]
fn patch_omits_unset_fields_and_distinguishes_empty() {
    let spec = UpdateSpec {
        description: Some("changed".into()),
        ..Default::default()
    };
    assert_eq!(
        midiserde::json::to_string(&spec),
        r#"{"description":"changed"}"#
    );

    let empty: CategoryModel = midiserde::json::from_str(
        r#"{"id":"c","name":"n","description":"d","cardinality":"SINGLE","associable_types":[],"used_by":[]}"#,
    )
    .unwrap();
    assert!(empty.associable_types.is_empty());
    assert!(midiserde::json::from_str::<CategoryModel>(
        r#"{"id":"c","name":"n","description":"d","cardinality":"SINGLE","used_by":[]}"#
    )
    .is_err());

    let absent: UpdateSpec = midiserde::json::from_str("{}").unwrap();
    assert_eq!(absent.associable_types, None);
    let empty_patch: UpdateSpec = midiserde::json::from_str(r#"{"associable_types":[]}"#).unwrap();
    assert_eq!(empty_patch.associable_types, Some(vec![]));
}

#[test]
fn required_null_and_duplicate_keys_fail() {
    assert!(midiserde::json::from_str::<CategoryModel>(
        r#"{"id":"c","name":"n","description":"d","cardinality":"SINGLE","associable_types":[]}"#
    )
    .is_err());
    assert!(midiserde::json::from_str::<CategoryModel>(
        r#"{"id":null,"name":"n","description":"d","cardinality":"SINGLE","associable_types":[],"used_by":[]}"#
    )
    .is_err());
    assert!(midiserde::json::from_str::<CategoryModel>(
        r#"{"id":"c","id":"d","name":"n","description":"d","cardinality":"SINGLE","associable_types":[],"used_by":[]}"#
    )
    .is_err());
    assert!(midiserde::json::from_str::<CreateSpec>(
        r#"{"name":"os","description":"guest OS","cardinality":"SINGLE"}"#
    )
    .is_err());
}

#[test]
fn extras_do_not_duplicate_declared_keys() {
    let mut model: CategoryModel =
        midiserde::json::from_str(include_str!("fixtures/category-1.json")).unwrap();
    model.additional_properties_.insert(
        "description".into(),
        midiserde::json::Value::String("shadow".into()),
    );
    let encoded = midiserde::json::to_string(&model);
    assert_eq!(key_count(&encoded, "description"), 1);
    assert!(encoded.contains(r#""description":"category-1-value""#));
}

#[test]
fn typed_maps_and_nullable_collection_values() {
    let info: SoftwareInfo = midiserde::json::from_str(
        r#"{
            "base_image":{"version":"8.0"},
            "components":{"comp-a":{"version":"1.0"},"comp-b":null},
            "solutions":{},
            "removed_components":{"old":null}
        }"#,
    )
    .unwrap();
    assert_eq!(info.base_image.version, "8.0");
    assert!(info.components.get("comp-b").unwrap().is_none());
    assert_eq!(
        info.components
            .get("comp-a")
            .unwrap()
            .as_ref()
            .unwrap()
            .version
            .as_deref(),
        Some("1.0")
    );
    assert!(info
        .removed_components
        .as_ref()
        .unwrap()
        .get("old")
        .unwrap()
        .is_none());

    let alt: AlternativeImageInfo = midiserde::json::from_str(
        r#"{
            "base_image":{"version":"8.0"},
            "components":{"comp-a":{"version":"1.0"},"comp-b":null},
            "solutions":{},
            "display_name":"alt",
            "selection_criteria":{"selection_type":"HOST_UUID"}
        }"#,
    )
    .unwrap();
    assert!(alt.components.get("comp-b").unwrap().is_none());
    assert_eq!(
        alt.components
            .get("comp-a")
            .unwrap()
            .as_ref()
            .unwrap()
            .version
            .as_deref(),
        Some("1.0")
    );

    let compliance: ComponentCompliance = midiserde::json::from_str(
        r#"{"status":"COMPLIANT","current":null,"target":{"version":"2.0"},"notifications":{}}"#,
    )
    .unwrap();
    assert!(compliance.current.is_none());
    assert_eq!(
        compliance.target.as_ref().unwrap().version.as_deref(),
        Some("2.0")
    );

    let policy: SecurityPolicyInfo = midiserde::json::from_str(
        r#"{"policy":"p","name":"n","item_type_rules":{"ovf":"OVF_STRICT_VERIFICATION"}}"#,
    )
    .unwrap();
    assert_eq!(
        policy.item_type_rules.get("ovf"),
        Some(&SecurityRuleType::OvfStrictVerification)
    );

    let summary: ComplianceSummary =
        midiserde::json::from_str(r#"{"vm":"vm-1","disks":{"disk-1":"COMPLIANT"}}"#).unwrap();
    assert!(summary.disks.as_ref().unwrap().contains_key("disk-1"));

    let vm: VmComplianceInfo =
        midiserde::json::from_str(r#"{"disks":{"disk-1":"NON_COMPLIANT"}}"#).unwrap();
    assert!(vm.disks.contains_key("disk-1"));
}

#[test]
fn nested_property_allof_and_tokenservice_without_tag() {
    let item: ListItem = midiserde::json::from_str(
        r#"{"role":"r1","info":{"name":"Admin","description":"d","privileges":[],"system":true}}"#,
    )
    .unwrap();
    assert_eq!(item.role, "r1");
    assert_eq!(item.info.name, "Admin");
    assert!(item.info.system);

    let err: TokenError = midiserde::json::from_str(r#"{"messages":[]}"#).unwrap();
    assert!(err.messages.is_empty());
}

#[test]
fn recursive_metadata_round_trip() {
    let json = r#"{
        "category":"GENERIC",
        "generic_instantiation":{
            "generic_type":"LIST",
            "element_type":{"category":"BUILTIN","builtin_type":"STRING"}
        }
    }"#;
    let ty: MetaType = midiserde::json::from_str(json).unwrap();
    assert_eq!(ty.category, TypeCategory::Generic);
    let inst = ty.generic_instantiation.as_ref().unwrap();
    assert_eq!(inst.generic_type, GenericType::List);
    assert_eq!(
        inst.element_type.as_ref().unwrap().category,
        TypeCategory::Builtin
    );
    let encoded = midiserde::json::to_string(&ty);
    let again: MetaType = midiserde::json::from_str(&encoded).unwrap();
    assert_eq!(again.category, TypeCategory::Generic);

    let _: GenericInstantiation = midiserde::json::from_str(
        r#"{"generic_type":"OPTIONAL","element_type":{"category":"GENERIC","generic_instantiation":{"generic_type":"SET","element_type":{"category":"BUILTIN","builtin_type":"LONG"}}}}"#,
    )
    .unwrap();
}

#[test]
fn base64_fields_and_pcr_map() {
    let add: AddSpec = midiserde::json::from_str(r#"{"data":"AQID"}"#).unwrap();
    assert_eq!(add.data, vec![1, 2, 3]);
    assert_eq!(midiserde::json::to_string(&add), r#"{"data":"AQID"}"#);

    let log: EventLogInfo = midiserde::json::from_str(
        r#"{"type":"EFI_TCG2_EVENT_LOG_FORMAT_TCG_2","data":"qg==","truncated":false,"banks":[]}"#,
    )
    .unwrap();
    assert_eq!(log.r#type, EventLogType::EfiTcg2EventLogFormatTcg2);
    assert_eq!(log.data, Some(vec![0xaa]));

    let bank: PcrBank =
        midiserde::json::from_str(r#"{"algorithm":"SHA256","pcrs":{"0":"AQID","7":"qg=="}}"#)
            .unwrap();
    assert_eq!(bank.algorithm, HashAlgorithm::Sha256);
    assert_eq!(bank.pcrs.get("0"), Some(&Base64Bytes(vec![1, 2, 3])));
    let encoded = midiserde::json::to_string(&bank);
    assert!(encoded.contains(r#""0":"AQID""#));
    assert!(!encoded.contains("[1,2,3]"));

    assert!(midiserde::json::from_str::<AddSpec>(r#"{"data":"%%%"}"#).is_err());
    assert!(
        midiserde::json::from_str::<PcrBank>(r#"{"algorithm":"SHA256","pcrs":{"0":"%%%"}}"#)
            .is_err()
    );
}

#[test]
fn oauth_tag_order_and_caller_mismatch() {
    let first: InvalidClient =
        midiserde::json::from_str(r#"{"error":"invalid_client","challenge":"abc"}"#).unwrap();
    let last: InvalidClient =
        midiserde::json::from_str(r#"{"challenge":"abc","error":"invalid_client"}"#).unwrap();
    assert_eq!(first.error, OauthErrorType::InvalidClient);
    assert_eq!(last.error, OauthErrorType::InvalidClient);
    assert_eq!(first.challenge, "abc");

    let mismatched: OauthError =
        midiserde::json::from_str(r#"{"error":"invalid_request"}"#).unwrap();
    assert_eq!(mismatched.error, OauthErrorType::InvalidRequest);
    let converted: Result<InvalidClient, _> =
        midiserde::from_value(&midiserde::to_value(&mismatched));
    assert!(converted.is_err());
}

#[test]
fn legacy_vapi_error_and_compute_policy_round_trip() {
    let legacy: NotFound = midiserde::json::from_str(r#"{"messages":[]}"#).unwrap();
    assert_eq!(legacy.error_type, None);
    assert!(legacy.messages.is_empty());

    let child = AntiAffinityCreateSpec {
        capability: "com.vmware.vcenter.compute.policies.capabilities.vm_vm_anti_affinity".into(),
        name: "anti".into(),
        description: "d".into(),
        managed_by: None,
        vm_tag: "tag-1".into(),
        additional_properties_: extras(),
    };
    let as_base: PolicyCreateSpec = midiserde::from_value(&midiserde::to_value(&child)).unwrap();
    assert_eq!(
        as_base.capability.as_deref(),
        Some("com.vmware.vcenter.compute.policies.capabilities.vm_vm_anti_affinity")
    );
    let encoded = midiserde::json::to_string(&as_base);
    assert_eq!(key_count(&encoded, "capability"), 1);
    assert!(encoded.contains("vm_tag") || encoded.contains("anti"));

    let future: PolicyCreateSpec = midiserde::json::from_str(
        r#"{"capability":"com.example.future","name":"n","description":"d"}"#,
    )
    .unwrap();
    assert_eq!(future.capability.as_deref(), Some("com.example.future"));

    let inferred: PolicyCreateSpec =
        midiserde::json::from_str(r#"{"name":"n","description":"d"}"#).unwrap();
    assert_eq!(inferred.capability, None);
}

#[test]
fn password_debug_redacts_sentinel() {
    let cfg = Config {
        password: "SENTINEL_SECRET".into(),
        old_password: Some("OLD_SENTINEL".into()),
        full_name: Some("Pat".into()),
        email: None,
        roles: vec!["admin".into()],
        enabled: Some(true),
        password_expires: None,
        password_expires_at: None,
        inactive_after_password_expiration: None,
        days_after_password_expiration: None,
        min_days_between_password_change: None,
        max_days_between_password_change: None,
        warn_days_before_password_expiration: None,
        additional_properties_: extras(),
    };
    let json = midiserde::json::to_string(&cfg);
    assert!(json.contains("SENTINEL_SECRET"));
    let debug = format!("{cfg:?}");
    assert!(!debug.contains("SENTINEL_SECRET"));
    assert!(!debug.contains("OLD_SENTINEL"));
    assert!(debug.contains("<redacted>"));
}

#[test]
fn response_enum_decodes_timesync_mode() {
    let mode: TimeSyncMode = midiserde::json::from_str(r#""NTP""#).unwrap();
    assert_eq!(mode, TimeSyncMode::Ntp);
    assert_eq!(midiserde::json::to_string(&mode), r#""NTP""#);
}

#[test]
fn independent_serde_json_cross_check() {
    let raw = include_str!("fixtures/category-1.json");
    let model: CategoryModel = midiserde::json::from_str(raw).unwrap();
    let encoded = midiserde::json::to_string(&model);
    let via_serde: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(via_serde["id"], "category-1");
    assert_eq!(via_serde["cardinality"], "SINGLE");
    let _keep = (
        BaseImageInfo {
            details: None,
            version: "1".into(),
            additional_properties_: extras(),
        },
        ComponentInfo {
            version: None,
            details: None,
            additional_properties_: extras(),
        },
    );
}

#[test]
fn constructors_set_required_fields_and_omit_the_rest() {
    let category = CreateSpec::new("os", "Guest OS", Cardinality::Single, vec![]);
    assert_eq!(
        midiserde::json::to_string(&category),
        r#"{"name":"os","description":"Guest OS","cardinality":"SINGLE","associable_types":[]}"#
    );

    let vm = vc_auto::bindings::vcenter::vm::CreateSpec {
        name: Some("db 3".into()),
        ..vc_auto::bindings::vcenter::vm::CreateSpec::new(
            vc_auto::bindings::vcenter::vm::GuestOs::OtherLinux64,
        )
    };
    assert_eq!(
        midiserde::json::to_string(&vm),
        r#"{"guest_OS":"OTHER_LINUX_64","name":"db 3"}"#
    );
}

/// Captured from a vCenter 8, with other IDs. The published spec has `guest_os` and `size_mib`.
#[test]
fn acronyms_in_field_names_keep_their_capitals() {
    use vc_auto::bindings::vcenter::vm_template::library_items::Info;

    let template: Info = midiserde::json::from_str(
        r#"{"memory":{"size_MiB":7168},"disks":{"2000":{"disk_storage":{"datastore":"datastore-1"},"capacity":53687091200}},"nics":{"4000":{"mac_type":"ASSIGNED","backing_type":"DISTRIBUTED_PORTGROUP","network":"dvportgroup-1"}},"cpu":{"count":2,"cores_per_socket":1},"vm_home_storage":{"datastore":"datastore-1"},"guest_OS":"FREEBSD_13_64","vm_template":"vm-1"}"#,
    )
    .unwrap();
    assert_eq!(template.guest_os, vc_auto::bindings::vcenter::vm::GuestOs::Freebsd1364);
    assert_eq!(template.memory.size_mib, 7168);
    assert!(template.additional_properties_.is_empty());

    // An optional field with the wrong name would be empty instead of an error
    let vm: vc_auto::bindings::vcenter::vm::Summary = midiserde::json::from_str(
        r#"{"memory_size_MiB":7168,"vm":"vm-1","name":"bsd2","power_state":"POWERED_OFF","cpu_count":2}"#,
    )
    .unwrap();
    assert_eq!(vm.memory_size_mib, Some(7168));
}
