//! Faults inside of data. SOAP wraps them in a `LocalizedMethodFault`, the bindings don't.
#![cfg(feature = "xml")]

use vim_rs::types::struct_enum::StructType;
use vim_rs::types::structs::{CheckResult, MethodFault, MissingProperty, TaskInfo};
use vim_rs::xml::de::from_xml;

const NS: &str = r#"xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:xsd="http://www.w3.org/2001/XMLSchema""#;

fn message(fault: &MethodFault) -> Option<String> {
    match fault.extra_fields_.get("localizedMessage")? {
        miniserde::json::Value::String(text) => Some(text.clone()),
        other => panic!("{other:?}"),
    }
}

fn missing(fault: &str) -> Option<MethodFault> {
    let xml = format!("<missingSet {NS}><path>name</path>{fault}</missingSet>");
    from_xml::<MissingProperty>(&xml).ok().map(|m| m.fault)
}

#[test]
fn missing_property() {
    let fault = missing(
        r#"<fault><fault xsi:type="NoPermission"><object type="Folder">g</object><privilegeId>System.Read</privilegeId></fault><localizedMessage>a &amp; b</localizedMessage></fault>"#,
    )
    .unwrap();
    assert_eq!(fault.type_, Some(StructType::NoPermission));
    assert!(fault.extra_fields_.contains_key("privilegeId"));
    assert_eq!(message(&fault).as_deref(), Some("a & b"));

    // Without fields, and an empty message or none.
    for rest in [
        "",
        "<localizedMessage/>",
        "<localizedMessage></localizedMessage>",
    ] {
        let xml = format!(r#"<fault><fault xsi:type="SystemError"/>{rest}</fault>"#);
        let fault = missing(&xml).unwrap();
        assert_eq!(fault.type_, Some(StructType::SystemError));
        assert_eq!(message(&fault).unwrap_or_default(), "");
    }
    // Not wrapped.
    let fault = missing(r#"<fault xsi:type="SystemError"/>"#).unwrap();
    assert_eq!(fault.type_, Some(StructType::SystemError));

    assert!(missing("<fault><localizedMessage>m</localizedMessage></fault>").is_none());
}

#[test]
fn failed_task_with_a_cause() {
    let xml = format!(
        r#"<val {NS} xsi:type="TaskInfo"><key>t</key><task type="Task">t</task><descriptionId>d</descriptionId><state>error</state><cancelled>false</cancelled><cancelable>false</cancelable><error><fault xsi:type="InvalidPowerState"><faultCause><fault xsi:type="Timedout"/><localizedMessage>inner</localizedMessage></faultCause><requestedState>poweredOn</requestedState><existingState>poweredOn</existingState></fault><localizedMessage>outer</localizedMessage></error><reason xsi:type="TaskReasonUser"><userName>u</userName></reason><queueTime>2026-01-01T00:00:00Z</queueTime><eventChainId>7</eventChainId></val>"#
    );
    let task = from_xml::<TaskInfo>(&xml).unwrap();
    // What follows the fault is read too.
    assert_eq!(task.event_chain_id, 7);
    let fault = task.error.unwrap();
    assert_eq!(fault.type_, Some(StructType::InvalidPowerState));
    assert_eq!(message(&fault).as_deref(), Some("outer"));
    let cause = fault.fault_cause.unwrap();
    assert_eq!(cause.type_, Some(StructType::Timedout));
    assert_eq!(message(&cause).as_deref(), Some("inner"));
}

#[test]
fn list_of_faults() {
    let error = |name: &str| {
        format!(
            r#"<error><fault xsi:type="{name}"/><localizedMessage>{name}</localizedMessage></error>"#
        )
    };
    let xml = format!(
        r#"<returnval {NS}><vm type="VirtualMachine">1</vm>{}{}</returnval>"#,
        error("Timedout"),
        error("SystemError")
    );
    let errors = from_xml::<CheckResult>(&xml).unwrap().error.unwrap();
    let names: Vec<_> = errors.iter().filter_map(message).collect();
    assert_eq!(names, ["Timedout", "SystemError"]);
}
