use vc_auto::api::cis::tagging::CategoryModel;
use vc_auto::api::vcenter::storage::policies::compliance::vm::{FilterSpec, Status};
use vc_auto::api::vcenter::vm::hardware::disk::{
    BackingInfo, BackingType, HostBusAdapterType, Info,
};
use vc_auto::api::vcenter::vm::hardware::{Disk, ScsiAddressInfo};
use vc_auto::api::vcenter::vm::storage::policy::compliance::{
    Info as ComplianceInfo, Status as ComplianceStatus, VmComplianceInfo,
};
use vc_auto::{Call, Limits, Response, SansIo};
use vc_sweep::scan::{scan, Finding};

fn decode_category(body: &str) -> CategoryModel {
    decode(
        vc_auto::api::cis::tagging::Category::new(&SansIo).get("id"),
        body,
    )
}

fn decode_disk(body: &str) -> Info {
    decode(Disk::new(&SansIo).get("vm", "disk"), body)
}

fn decode<T>(call: Call<T>, body: &str) -> T {
    let (_request, decoder) = call.into_parts().expect("call");
    let mut response = Response::new(
        200,
        vec![("content-type".into(), "application/json".into())],
        Limits::default(),
    );
    assert!(response.push(body.as_bytes()));
    decoder.decode(response).expect("decode")
}

#[test]
fn nested_option_struct_has_no_findings() {
    let mut info = Info::new(
        "disk",
        HostBusAdapterType::Scsi,
        BackingInfo::new(BackingType::VmdkFile),
    );
    info.scsi = Some(ScsiAddressInfo {
        bus: 0,
        unit: 1,
        additional_properties_: Default::default(),
    });
    assert!(scan(&format!("{info:?}")).is_empty());
}

#[test]
fn vec_of_structs_walks_indexes() {
    let items = vec![
        vc_auto::api::vcenter::vm::hardware::disk::Summary::new("a"),
        vc_auto::api::vcenter::vm::hardware::disk::Summary::new("b"),
    ];
    assert!(scan(&format!("{items:?}")).is_empty());
}

#[test]
fn btree_map_field_uses_keys() {
    let mut disks = std::collections::BTreeMap::new();
    disks.insert(
        "disk-1".into(),
        VmComplianceInfo::new(ComplianceStatus::Compliant, "now", Vec::new()),
    );
    let info = ComplianceInfo::new(ComplianceStatus::Compliant, disks);
    assert!(scan(&format!("{info:?}")).is_empty());
}

#[test]
fn extras_two_levels_down_with_nested_value() {
    let info = decode_disk(
        r#"{
            "label":"d",
            "type":"SCSI",
            "backing":{"type":"VMDK_FILE","extra_nested":{"a":[1,{"b":true}]}},
            "capacity":1
        }"#,
    );
    let findings = scan(&format!("{info:?}"));
    assert!(
        findings.iter().any(|finding| matches!(
            finding,
            Finding::UnknownField { path, key } if path == "backing" && key == "extra_nested"
        )),
        "{findings:?} debug={info:?}"
    );
}

#[test]
fn raw_type_field_is_stripped() {
    let backing = BackingInfo::new(BackingType::Other_("NVME_FILE".into()));
    let findings = scan(&format!("{backing:?}"));
    assert!(
        findings.iter().any(|finding| matches!(
            finding,
            Finding::UnknownVariant { path, value } if path == "type" && value == "NVME_FILE"
        )),
        "{findings:?} debug={backing:?}"
    );
}

#[test]
fn other_inside_vec() {
    let spec = FilterSpec::new(vec![Status::Other_("WEIRD".into())]);
    let findings = scan(&format!("{spec:?}"));
    assert!(
        findings.iter().any(|finding| matches!(
            finding,
            Finding::UnknownVariant { path, value } if path == "status[0]" && value == "WEIRD"
        )),
        "{findings:?}"
    );
}

#[test]
fn none_adds_nothing() {
    let info = Info::new(
        "disk",
        HostBusAdapterType::Scsi,
        BackingInfo::new(BackingType::VmdkFile),
    );
    assert!(info.scsi.is_none());
    assert!(scan(&format!("{info:?}")).is_empty());
}

#[test]
fn string_syntax_does_not_produce_findings() {
    let model = decode_category(
        r#"{"id":"x","name":"n { } [ \" \\ Other_(nope)","description":"d","cardinality":"SINGLE","associable_types":[],"used_by":[]}"#,
    );
    let findings = scan(&format!("{model:?}"));
    assert!(findings.is_empty(), "{findings:?} debug={model:?}");
}
