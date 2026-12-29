use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::SystemTime;

use openapi30::OpenAPI;
use serde_json::Value;
use tempfile::TempDir;

use crate::auto_model::loader::enum_recovery::parse_enum_hint;
use crate::auto_model::model::{ApiModel, DataType};
use crate::generator::emit::emit_bindings;
use crate::generator::engine::{GenerateOptions, generate};
use crate::generator::names::{rust_field_name, rust_path_for, rust_type_name};
use crate::generator::publish::{BindingsManifest, MANIFEST_NAME, list_relative_files};

const SMALL_SPEC: &str = r##"{
  "openapi": "3.0.0",
  "info": { "title": "t", "version": "1" },
  "paths": {},
  "components": {
    "schemas": {
      "Test.Kind": { "type": "string", "enum": ["A", "B"] },
      "Test.Holder": {
        "type": "object",
        "properties": {
          "kind": { "$ref": "#/components/schemas/Test.Kind" },
          "name": { "type": "string" }
        },
        "required": ["kind"]
      }
    }
  }
}"##;

fn spec_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/vcenter.json")
}

fn committed_json() -> &'static str {
    static JSON: OnceLock<String> = OnceLock::new();
    JSON.get_or_init(|| fs::read_to_string(spec_path()).expect("read committed spec"))
}

fn committed_raw() -> &'static Value {
    static RAW: OnceLock<Value> = OnceLock::new();
    RAW.get_or_init(|| serde_json::from_str(committed_json()).expect("parse committed spec"))
}

fn committed_model() -> &'static ApiModel {
    static MODEL: OnceLock<ApiModel> = OnceLock::new();
    MODEL.get_or_init(|| {
        let openapi: OpenAPI = serde_json::from_str(committed_json()).expect("parse OpenAPI");
        ApiModel::try_from(openapi).expect("load committed model")
    })
}

fn parse_openapi(json: &str) -> OpenAPI {
    serde_json::from_str(json).expect("fixture OpenAPI")
}

fn load_fixture(json: &str) -> Result<ApiModel, anyhow::Error> {
    ApiModel::try_from(parse_openapi(json))
}

fn expect_err<T>(result: Result<T, anyhow::Error>) -> String {
    match result {
        Ok(_) => panic!("expected an error"),
        Err(err) => err.to_string(),
    }
}

fn crate_root() -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("src")).unwrap();
    dir
}

fn write_small_spec(dir: &Path) -> PathBuf {
    let path = dir.join("spec.json");
    fs::write(&path, SMALL_SPEC).unwrap();
    path
}

fn generate_spec(spec: &Path, out: &Path, check: bool) -> Result<(), anyhow::Error> {
    let sweep = sweep_root_for(out);
    generate(&GenerateOptions {
        spec: spec.to_path_buf(),
        out: out.to_path_buf(),
        sweep_out: sweep,
        check,
    })
    .map(|_| ())
}

fn sweep_root_for(out: &Path) -> PathBuf {
    let sweep = out.join(".sweep-crate");
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let generator = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if out.exists() && out != repo && out != generator {
        let _ = fs::create_dir_all(sweep.join("src"));
    }
    sweep
}

fn generate_small(out: &Path, check: bool) -> Result<(), anyhow::Error> {
    let spec_dir = out.parent().unwrap_or(out);
    let spec = spec_dir.join("small-spec.json");
    if !spec.exists() {
        fs::write(&spec, SMALL_SPEC).unwrap();
    }
    generate_spec(&spec, out, check)
}

fn generate_full(out: &Path, check: bool) -> Result<(), anyhow::Error> {
    generate_spec(&spec_path(), out, check)
}

fn snapshot_tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    for rel in list_relative_files(root).unwrap() {
        out.insert(rel.clone(), fs::read(root.join(rel)).unwrap());
    }
    out
}

fn mtimes(root: &Path) -> BTreeMap<String, SystemTime> {
    let mut out = BTreeMap::new();
    for rel in list_relative_files(root).unwrap() {
        out.insert(
            rel.clone(),
            fs::metadata(root.join(rel)).unwrap().modified().unwrap(),
        );
    }
    out
}

fn independent_inventory(raw: &Value) -> (BTreeSet<String>, BTreeSet<String>) {
    let schemas = raw["components"]["schemas"].as_object().unwrap();
    let mut structs = BTreeSet::new();
    let mut enums = BTreeSet::new();
    for (name, schema) in schemas {
        if schema.get("enum").is_some() {
            enums.insert(name.clone());
        } else {
            structs.insert(name.clone());
        }
    }
    (structs, enums)
}

fn possible_value_literals(description: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut in_block = false;
    let normalized = description.replace("\r\n", "\n");
    for line in normalized.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("Possible values:") {
            in_block = true;
            continue;
        }
        if !in_block {
            continue;
        }
        if trimmed.starts_with("For more information see:") {
            break;
        }
        if !trimmed.starts_with('-') {
            continue;
        }
        if let Some(start) = trimmed.find('`') {
            if let Some(end) = trimmed[start + 1..].find('`') {
                out.insert(trimmed[start + 1..start + 1 + end].to_string());
            }
        }
    }
    out
}

fn independent_hint_count(raw: &Value) -> usize {
    let mut count = 0;
    if let Some(schemas) = raw["components"]["schemas"].as_object() {
        for schema in schemas.values() {
            if let Some(props) = schema.get("properties").and_then(Value::as_object) {
                for prop in props.values() {
                    if let Some(desc) = prop.get("description").and_then(Value::as_str) {
                        if parse_enum_hint(desc).ok().flatten().is_some() {
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    if let Some(paths) = raw["paths"].as_object() {
        for item in paths.values() {
            let path_params = item
                .get("parameters")
                .cloned()
                .unwrap_or(Value::Array(vec![]));
            for method in [
                "get", "put", "post", "delete", "options", "head", "patch", "trace",
            ] {
                let Some(op) = item.get(method) else { continue };
                let mut params = path_params.as_array().cloned().unwrap_or_default();
                if let Some(op_params) = op.get("parameters").and_then(Value::as_array) {
                    params.extend(op_params.iter().cloned());
                }
                for param in params {
                    let param = resolve_component(raw, &param, "parameters");
                    if let Some(desc) = param.get("description").and_then(Value::as_str) {
                        if parse_enum_hint(desc).ok().flatten().is_some() {
                            count += 1;
                        }
                    }
                }
                if let Some(responses) = op.get("responses").and_then(Value::as_object) {
                    for response in responses.values() {
                        let response = resolve_component(raw, response, "responses");
                        if let Some(desc) = response.get("description").and_then(Value::as_str) {
                            if parse_enum_hint(desc).ok().flatten().is_some() {
                                count += 1;
                            }
                        }
                    }
                }
                if let Some(body) = op.get("requestBody") {
                    let body = resolve_component(raw, body, "requestBodies");
                    if let Some(schema) = body.pointer("/content/application~1json/schema") {
                        if let Some(props) = schema.get("properties").and_then(Value::as_object) {
                            for prop in props.values() {
                                if let Some(desc) = prop.get("description").and_then(Value::as_str)
                                {
                                    if parse_enum_hint(desc).ok().flatten().is_some() {
                                        count += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    count
}

fn recovery_description(raw: &Value, recovery: &crate::auto_model::model::EnumRecovery) -> String {
    if let Some((schema, field)) = recovery.site.rsplit_once('.') {
        if recovery.kind == "scalar" || recovery.kind == "array" || recovery.kind == "map" {
            return raw["components"]["schemas"][schema]["properties"][field]["description"]
                .as_str()
                .unwrap_or("")
                .to_string();
        }
    }
    if let Some((op_id, rest)) = recovery.site.split_once(".parameter.") {
        return operation_parameter_description(raw, op_id, rest);
    }
    if let Some((op_id, status)) = recovery.site.split_once(".response.") {
        return operation_response_description(raw, op_id, status);
    }
    if let Some((op_id, prop)) = recovery.site.split_once(".request.") {
        return operation_request_description(raw, op_id, prop);
    }
    String::new()
}

fn find_operation<'a>(raw: &'a Value, op_id: &str) -> Option<&'a Value> {
    let paths = raw.get("paths")?.as_object()?;
    for item in paths.values() {
        for method in [
            "get", "put", "post", "delete", "options", "head", "patch", "trace",
        ] {
            if let Some(op) = item.get(method) {
                if op.get("operationId").and_then(Value::as_str) == Some(op_id) {
                    return Some(op);
                }
            }
        }
    }
    None
}

fn operation_parameter_description(raw: &Value, op_id: &str, name: &str) -> String {
    let Some(paths) = raw.get("paths").and_then(Value::as_object) else {
        return String::new();
    };
    for item in paths.values() {
        let path_params = item
            .get("parameters")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for method in [
            "get", "put", "post", "delete", "options", "head", "patch", "trace",
        ] {
            let Some(op) = item.get(method) else { continue };
            if op.get("operationId").and_then(Value::as_str) != Some(op_id) {
                continue;
            }
            let mut params = path_params.clone();
            if let Some(op_params) = op.get("parameters").and_then(Value::as_array) {
                params.extend(op_params.iter().cloned());
            }
            for param in params {
                let param = resolve_component(raw, &param, "parameters");
                if param.get("name").and_then(Value::as_str) == Some(name) {
                    return param
                        .get("description")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                }
            }
        }
    }
    String::new()
}

fn operation_response_description(raw: &Value, op_id: &str, status: &str) -> String {
    let Some(op) = find_operation(raw, op_id) else {
        return String::new();
    };
    let Some(response) = op.pointer(&format!("/responses/{status}")) else {
        return String::new();
    };
    resolve_component(raw, response, "responses")
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn operation_request_description(raw: &Value, op_id: &str, prop: &str) -> String {
    let Some(op) = find_operation(raw, op_id) else {
        return String::new();
    };
    let Some(body) = op.get("requestBody") else {
        return String::new();
    };
    let body = resolve_component(raw, body, "requestBodies");
    body.pointer(&format!(
        "/content/application~1json/schema/properties/{prop}/description"
    ))
    .and_then(Value::as_str)
    .unwrap_or("")
    .to_string()
}

fn resolve_component<'a>(raw: &'a Value, node: &'a Value, section: &str) -> &'a Value {
    if let Some(reference) = node.get("$ref").and_then(Value::as_str) {
        let name = reference.rsplit('/').next().unwrap();
        raw.pointer(&format!("/components/{section}/{name}"))
            .unwrap_or(node)
    } else {
        node
    }
}

#[test]
fn names_escape_keywords_digits_and_oauth() {
    assert_eq!(rust_field_name("type"), "r#type");
    assert_eq!(rust_field_name("2fa"), "_2fa");
    assert_eq!(rust_field_name("size_MiB"), "size_mib");
    assert_eq!(rust_type_name("Oauth2.Errors.Error"), "Error");
    assert_eq!(
        rust_path_for("Oauth2.Errors.Error"),
        "crate::api::oauth_2::errors::Error"
    );
}

#[test]
fn fixture_rejects_bad_reference() {
    let err = expect_err(load_fixture(
        r##"{
          "openapi":"3.0.0","info":{"title":"t","version":"1"},"paths":{},
          "components":{"schemas":{
            "Test.Holder":{"type":"object","properties":{"item":{"$ref":"#/components/schemas/Missing.Type"}},"required":["item"]}
          }}
        }"##,
    ));
    assert!(
        err.contains("Could not resolve schema reference 'Missing.Type'"),
        "{err}"
    );
}

#[test]
fn fixture_rejects_inheritance_loop() {
    let err = expect_err(load_fixture(
        r##"{
          "openapi":"3.0.0","info":{"title":"t","version":"1"},"paths":{},
          "components":{"schemas":{
            "Test.A":{"allOf":[{"$ref":"#/components/schemas/Test.B"}],"type":"object","properties":{"a":{"type":"string"}}},
            "Test.B":{"allOf":[{"$ref":"#/components/schemas/Test.A"}],"type":"object","properties":{"b":{"type":"string"}}}
          }}
        }"##,
    ));
    assert!(err.contains("Inheritance cycle involving schema"), "{err}");
}

#[test]
fn fixture_rejects_invalid_enum_hint() {
    let err = expect_err(load_fixture(
        r#"{
          "openapi":"3.0.0","info":{"title":"t","version":"1"},"paths":{},
          "components":{"schemas":{
            "Test.Kind":{"type":"string","enum":["A"]},
            "Test.Holder":{"type":"object","properties":{
              "kind":{"type":"string","description":"For more information see: *Does.Not.Exist*."}
            },"required":["kind"]}
          }}
        }"#,
    ));
    assert!(
        err.contains("Unresolved enum hint on Test.Holder.kind: 'Does.Not.Exist'"),
        "{err}"
    );
}

#[test]
fn fixture_rejects_unsupported_shape() {
    let err = expect_err(load_fixture(
        r#"{
          "openapi":"3.0.0","info":{"title":"t","version":"1"},"paths":{},
          "components":{"schemas":{
            "Test.Choice":{"oneOf":[{"type":"string"},{"type":"integer"}]}
          }}
        }"#,
    ));
    assert!(
        err.contains("Unsupported 'oneOf' construct found in schema 'Test.Choice'"),
        "{err}"
    );
}

#[test]
fn fixture_rejects_required_nullable_member() {
    let err = expect_err(load_fixture(
        r#"{
          "openapi":"3.0.0","info":{"title":"t","version":"1"},"paths":{},
          "components":{"schemas":{
            "Test.Holder":{"type":"object","properties":{
              "name":{"type":"string","nullable":true}
            },"required":["name"]}
          }}
        }"#,
    ));
    assert!(
        err.contains("Unsupported required-nullable member 'Test.Holder.name'"),
        "{err}"
    );
}

#[test]
fn fixture_recovers_enum_and_keeps_property_allof() {
    let model = load_fixture(
        r##"{
          "openapi":"3.0.0","info":{"title":"t","version":"1"},"paths":{},
          "components":{"schemas":{
            "Test.Kind":{"type":"string","enum":["A","B"]},
            "Test.Info":{"type":"object","properties":{"id":{"type":"string"}},"required":["id"]},
            "Test.Holder":{"type":"object","properties":{
              "kind":{"type":"string","description":"Possible values:\n  - `A`: first\n\nFor more information see: *Test.Kind*."},
              "info":{"allOf":[{"$ref":"#/components/schemas/Test.Info"}],"description":"nested"}
            },"required":["kind","info"]}
          }}
        }"##,
    )
    .unwrap();
    let holder = &model.structs["Test.Holder"];
    assert!(matches!(holder.fields["kind"].data_type, DataType::Enum(ref n) if n == "Test.Kind"));
    assert!(matches!(holder.fields["info"].data_type, DataType::Object(ref n) if n == "Test.Info"));
}

#[test]
fn fixture_wraps_nullable_array_items_and_byte_arrays() {
    let model = load_fixture(
        r#"{
          "openapi":"3.0.0","info":{"title":"t","version":"1"},"paths":{},
          "components":{"schemas":{
            "Test.Holder":{"type":"object","properties":{
              "names":{"type":"array","items":{"type":"string","nullable":true}},
              "blobs":{"type":"array","items":{"type":"string","format":"byte"}}
            },"required":["names","blobs"]}
          }}
        }"#,
    )
    .unwrap();
    match &model.structs["Test.Holder"].fields["names"].data_type {
        DataType::Array(inner) => match inner.as_ref() {
            DataType::Optional(item) => {
                assert!(matches!(
                    item.as_ref(),
                    DataType::Primitive(crate::auto_model::model::PrimitiveType::String)
                ));
            }
            other => panic!("nullable items = {other:?}"),
        },
        other => panic!("names = {other:?}"),
    }
    match &model.structs["Test.Holder"].fields["blobs"].data_type {
        DataType::Array(inner) => assert!(matches!(
            inner.as_ref(),
            DataType::Primitive(crate::auto_model::model::PrimitiveType::Binary)
        )),
        other => panic!("blobs = {other:?}"),
    }
    let tree = emit_bindings(&model).unwrap();
    let data = tree
        .files
        .values()
        .find(|contents| contents.contains("pub struct Holder"))
        .unwrap();
    assert!(data.contains("pub names: Vec<Option<String>>"), "{data}");
    assert!(
        data.contains("pub blobs: Vec<crate::api::support_::Base64Bytes>"),
        "{data}"
    );
}

#[test]
fn emit_rejects_normalized_field_collision() {
    let model = load_fixture(
        r#"{
          "openapi":"3.0.0","info":{"title":"t","version":"1"},"paths":{},
          "components":{"schemas":{
            "Test.Holder":{"type":"object","properties":{
              "2fa":{"type":"string"},
              "_2fa":{"type":"string"}
            },"required":["2fa","_2fa"]}
          }}
        }"#,
    )
    .unwrap();
    let err = expect_err(emit_bindings(&model));
    assert!(err.contains("Normalized field collision '_2fa'"), "{err}");
}

#[test]
fn committed_inventory_matches_emitted_symbols() {
    let (structs, enums) = independent_inventory(committed_raw());
    assert_eq!(structs.len(), 2127);
    assert_eq!(enums.len(), 547);
    let model = committed_model();
    assert_eq!(
        model.structs.keys().cloned().collect::<BTreeSet<_>>(),
        structs
    );
    assert_eq!(model.enums.keys().cloned().collect::<BTreeSet<_>>(), enums);

    let tree = emit_bindings(model).unwrap();
    let mut emitted_structs = BTreeSet::new();
    let mut emitted_enums = BTreeSet::new();
    for (name, symbol) in &tree.symbols {
        match symbol.kind.as_str() {
            "struct" => {
                emitted_structs.insert(name.clone());
            }
            "enum" => {
                emitted_enums.insert(name.clone());
            }
            _ => {}
        }
    }
    assert_eq!(emitted_structs, structs);
    assert_eq!(emitted_enums, enums);
    assert!(!tree.files.keys().any(|p| p.ends_with("proxies_.rs")));
    for contents in tree.files.values() {
        let without_midiserde = contents.replace("midiserde::", "");
        assert!(!without_midiserde.contains("serde::"));
        assert!(!contents.contains("midiserde::codegen"));
        assert!(!contents.contains("miniserde::"));
        assert!(!contents.contains("serde_json"));
        assert!(!contents.contains("IndexMap"));
        assert!(!contents.contains("file:// /"));
    }

    let manifest: BindingsManifest = serde_json::from_slice(
        &crate::generator::publish::manifest_bytes(&crate::generator::publish::manifest_for(&tree))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(manifest.files.len(), tree.files.len());
    let value: Value =
        serde_json::from_slice(&crate::generator::publish::manifest_bytes(&manifest).unwrap())
            .unwrap();
    assert!(value.get("symbols").is_none());
    assert!(value.get("scope").is_none());
}

#[test]
fn committed_enum_recovery_inventory_and_literals() {
    let model = committed_model();
    assert_eq!(independent_hint_count(committed_raw()), 876);
    assert_eq!(model.enum_recoveries.len(), 876);
    let distinct: BTreeSet<_> = model
        .enum_recoveries
        .iter()
        .map(|r| r.target.clone())
        .collect();
    assert_eq!(distinct.len(), 532);

    let mut kinds = BTreeMap::<&str, usize>::new();
    for recovery in &model.enum_recoveries {
        *kinds.entry(recovery.kind.as_str()).or_default() += 1;
    }
    let operation_sites = model
        .enum_recoveries
        .iter()
        .filter(|r| matches!(r.kind.as_str(), "parameter" | "response" | "inline-request"))
        .count();
    assert_eq!(operation_sites, 40, "kinds={kinds:?}");

    let raw = committed_raw();
    let mut response_sites = 0usize;
    let mut parameter_sites = 0usize;
    for recovery in &model.enum_recoveries {
        let desc = recovery_description(raw, recovery);
        let documented = possible_value_literals(&desc);
        if !documented.is_empty() {
            let declared: BTreeSet<_> = model.enums[&recovery.target]
                .values
                .iter()
                .map(|v| v.name.clone())
                .collect();
            assert_eq!(
                documented, declared,
                "Possible values mismatch at {}",
                recovery.site
            );
        }
        match recovery.kind.as_str() {
            "response" => {
                response_sites += 1;
                let op_id = recovery.site.split(".response.").next().unwrap();
                let loaded = model
                    .interfaces
                    .values()
                    .find_map(|iface| iface.operations.get(op_id))
                    .unwrap_or_else(|| panic!("missing operation {op_id}"));
                let content = loaded
                    .output
                    .as_ref()
                    .unwrap_or_else(|| panic!("missing success response for {op_id}"));
                assert!(
                    matches!(content, DataType::Enum(name) if name == &recovery.target)
                        || matches!(content, DataType::Optional(inner) if matches!(inner.as_ref(), DataType::Enum(name) if name == &recovery.target)),
                    "{op_id} success type {:?} != {}",
                    content,
                    recovery.target
                );
            }
            "parameter" => {
                parameter_sites += 1;
                let (op_id, param) = recovery.site.split_once(".parameter.").unwrap();
                let loaded = model
                    .interfaces
                    .values()
                    .find_map(|iface| iface.operations.get(op_id))
                    .and_then(|op| op.parameters.get(param))
                    .unwrap_or_else(|| panic!("missing parameter {op_id}.{param}"));
                let ty = match &loaded.data_type {
                    DataType::Optional(inner) => inner.as_ref(),
                    other => other,
                };
                let promoted = match ty {
                    DataType::Enum(name) => name == &recovery.target,
                    DataType::Array(inner) | DataType::Set(inner) => {
                        matches!(inner.as_ref(), DataType::Enum(name) if name == &recovery.target)
                    }
                    _ => false,
                };
                assert!(
                    promoted,
                    "{op_id}.{param} type {:?} was not promoted to {}",
                    loaded.data_type, recovery.target
                );
            }
            _ => {}
        }
    }
    assert_eq!(response_sites, 10);
    assert_eq!(parameter_sites, 25);
    let timesync = model.interfaces["Appliance.Timesync"]
        .operations
        .get("Appliance.Timesync_get")
        .unwrap();
    assert!(matches!(
        timesync.output.as_ref().unwrap(),
        DataType::Enum(name) if name == "Appliance.Timesync.TimeSyncMode"
    ));

    for schema in [
        "Cis.Tagging.CategoryModel",
        "Cis.Tagging.Category.CreateSpec",
        "Cis.Tagging.Category.UpdateSpec",
    ] {
        let field = &model.structs[schema].fields["cardinality"];
        let ty = match &field.data_type {
            DataType::Optional(inner) => inner.as_ref(),
            other => other,
        };
        assert!(
            matches!(ty, DataType::Enum(name) if name == "Cis.Tagging.CategoryModel.Cardinality"),
            "{schema}.cardinality = {:?}",
            field.data_type
        );
    }
}

#[test]
fn committed_inheritance_and_compatibility() {
    let model = committed_model();
    let invalid = &model.structs["Oauth2.Errors.InvalidClient"];
    assert!(matches!(
        invalid.fields["error"].data_type,
        DataType::Enum(ref n) if n == "Oauth2.Errors.Error.Type"
    ));
    assert!(matches!(
        invalid.fields["challenge"].data_type,
        DataType::Primitive(_)
    ));
    let not_found = &model.structs["Vapi.Std.Errors.NotFound"];
    assert!(matches!(
        not_found.fields["error_type"].data_type,
        DataType::Optional(_)
    ));
    match &not_found.fields["error_type"].data_type {
        DataType::Optional(inner) => {
            assert!(
                matches!(inner.as_ref(), DataType::Enum(n) if n == "Vapi.Std.Errors.Error.Type")
            );
        }
        other => panic!("{other:?}"),
    }
    assert!(matches!(
        model.structs["Vcenter.Compute.Policies.CreateSpec"].fields["capability"].data_type,
        DataType::Optional(_)
    ));
    assert!(matches!(
        model.structs["Vcenter.Compute.Policies.Capabilities.VmVmAntiAffinity.CreateSpec"].fields
            ["capability"]
            .data_type,
        DataType::Primitive(_)
    ));
    match &model.structs["Vapi.Metadata.Metamodel.Type"].fields["generic_instantiation"].data_type {
        DataType::Optional(inner) => assert!(matches!(inner.as_ref(), DataType::Boxed(_))),
        other => panic!("{other:?}"),
    }
    match &model.structs["Vapi.Metadata.Metamodel.GenericInstantiation"].fields["element_type"]
        .data_type
    {
        DataType::Optional(inner) => assert!(matches!(inner.as_ref(), DataType::Object(_))),
        other => panic!("{other:?}"),
    }

    let oauth_keys: BTreeSet<_> =
        committed_raw()["components"]["schemas"]["Oauth2.Errors.Error"]["discriminator"]["mapping"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
    let oauth_enum: BTreeSet<_> = model.enums["Oauth2.Errors.Error.Type"]
        .values
        .iter()
        .map(|v| v.name.clone())
        .collect();
    assert_eq!(oauth_keys, oauth_enum);
    assert_eq!(oauth_keys.len(), 7);

    let vapi_keys: BTreeSet<_> = committed_raw()["components"]["schemas"]["Vapi.Std.Errors.Error"]
        ["discriminator"]["mapping"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    let vapi_enum: BTreeSet<_> = model.enums["Vapi.Std.Errors.Error.Type"]
        .values
        .iter()
        .map(|v| v.name.clone())
        .collect();
    assert_eq!(vapi_keys, vapi_enum);
    assert_eq!(vapi_keys.len(), 25);
    assert!(vapi_keys.contains("ERROR"));

    let relaxed: Vec<_> = model
        .decisions
        .iter()
        .filter(|d| d.contains("Relaxed"))
        .cloned()
        .collect();
    assert_eq!(relaxed.len(), 2, "{relaxed:?}");
}

#[test]
fn full_generation_is_deterministic() {
    let a = crate_root();
    let b = crate_root();
    generate_full(a.path(), false).unwrap();
    generate_full(b.path(), false).unwrap();
    let left = snapshot_tree(&a.path().join("src/api"));
    let right = snapshot_tree(&b.path().join("src/api"));
    assert_eq!(left, right);
}

#[test]
fn small_spec_check_detects_drift_without_writes() {
    let a = crate_root();
    generate_small(a.path(), false).unwrap();
    generate_small(a.path(), true).unwrap();

    let target = a.path().join("src/api/mod.rs");
    let original = fs::read(&target).unwrap();
    fs::write(&target, b"changed\n").unwrap();
    let err = expect_err(generate_small(a.path(), true));
    assert!(err.contains("changed"), "{err}");
    assert_eq!(fs::read(&target).unwrap(), b"changed\n");
    fs::write(&target, original).unwrap();

    fs::remove_file(a.path().join("src/api/test/mod.rs")).unwrap();
    let err = expect_err(generate_small(a.path(), true));
    assert!(err.contains("missing"), "{err}");
    generate_small(a.path(), false).unwrap();

    fs::write(a.path().join("src/api/foreign.rs"), "fn x() {}\n").unwrap();
    let err = expect_err(generate_small(a.path(), true));
    assert!(err.contains("extra") && err.contains("foreign.rs"), "{err}");
    fs::remove_file(a.path().join("src/api/foreign.rs")).unwrap();

    let missing = TempDir::new().unwrap();
    let spec = write_small_spec(missing.path());
    let err = generate_spec(&spec, missing.path(), true)
        .unwrap_err()
        .to_string();
    assert!(err.contains("is missing"), "{err}");
    assert!(!missing.path().join("src/api").exists());

    let after = mtimes(&a.path().join("src/api"));
    generate_small(a.path(), true).unwrap();
    let checked = mtimes(&a.path().join("src/api"));
    assert_eq!(after, checked);
}

#[test]
fn unmarked_tree_is_rejected() {
    let root = crate_root();
    let bindings = root.path().join("src/api");
    fs::create_dir_all(&bindings).unwrap();
    fs::write(bindings.join("mod.rs"), "// user work\n").unwrap();
    let err = generate_small(root.path(), false).unwrap_err().to_string();
    assert!(err.contains("unmarked nonempty bindings"), "{err}");
    assert_eq!(
        fs::read_to_string(bindings.join("mod.rs")).unwrap(),
        "// user work\n"
    );
}

#[test]
fn unknown_manifest_version_preserves_existing_tree() {
    let root = crate_root();
    generate_small(root.path(), false).unwrap();
    let manifest = root.path().join("src/api").join(MANIFEST_NAME);
    let mut future: BindingsManifest =
        serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    future.format_version += 1;
    let bytes = serde_json::to_vec(&future).unwrap();
    fs::write(&manifest, &bytes).unwrap();
    let err = expect_err(generate_small(root.path(), false));
    assert!(
        err.contains("Unsupported bindings manifest version"),
        "{err}"
    );
    assert_eq!(fs::read(manifest).unwrap(), bytes);
}

#[test]
fn rejects_unsafe_output_before_loading() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let missing_spec = PathBuf::from("/no/such/spec.json");
    let err = generate_spec(&missing_spec, &repo, false)
        .unwrap_err()
        .to_string();
    assert!(err.contains("repository root"), "{err}");
    let err = generate_spec(&missing_spec, Path::new(env!("CARGO_MANIFEST_DIR")), false)
        .unwrap_err()
        .to_string();
    assert!(err.contains("generator root"), "{err}");
}

#[test]
fn parse_enum_hint_accepts_crlf_and_rejects_ambiguous() {
    assert_eq!(
        parse_enum_hint("For more information see: *Test.Kind*.\r\n")
            .unwrap()
            .as_deref(),
        Some("Test.Kind")
    );
    assert!(
        parse_enum_hint("For more information see: *A.B*.\nFor more information see: *C.D*.")
            .is_err()
    );
}

#[test]
fn possible_values_keep_literals_after_version_notes() {
    let desc = "Possible values:\n  - `NFS`: nfs\n\nThis constant was added in vSphere 6.7.2.\n  - `SMB`: smb\n\nFor more information see: *X.Y*.";
    let got = possible_value_literals(desc);
    assert!(got.contains("NFS"));
    assert!(got.contains("SMB"));
}

#[test]
fn invalid_generated_path_does_not_replace_live_tree() {
    let root = crate_root();
    generate_small(root.path(), false).unwrap();
    let live = root.path().join("src/api");
    let before = snapshot_tree(&live);
    let mut tree = emit_bindings(&load_fixture(SMALL_SPEC).unwrap()).unwrap();
    tree.files.insert("../lib.rs".into(), "// wrong\n".into());
    let err = expect_err(crate::generator::publish::publish_tree(
        root.path(),
        &tree,
        "src/api",
    ));
    assert!(
        err.contains("Invalid generated file path '../lib.rs'"),
        "{err}"
    );
    assert_eq!(snapshot_tree(&live), before);
}
