use std::fs;
use std::path::PathBuf;

use openapi30::OpenAPI;

use crate::auto_model::model::ApiModel;
use crate::generator::names::{operation_method_name, rust_field_name, rust_type_name};
use crate::generator::sweep::{SWEEP_EXCLUDED, planned_source, sweep_stats};

fn load(json: &str) -> ApiModel {
    let openapi: OpenAPI = serde_json::from_str(json).expect("fixture OpenAPI");
    ApiModel::try_from(openapi).expect("load fixture")
}

fn committed_model() -> ApiModel {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/vcenter.json");
    let json = fs::read_to_string(path).unwrap();
    load(&json)
}

fn spec(paths: &str, schemas: &str) -> String {
    format!(
        r##"{{
          "openapi": "3.0.0",
          "info": {{ "title": "t", "version": "1" }},
          "tags": [
            {{ "name": "Test.Items" }},
            {{ "name": "Test.Item" }}
          ],
          "paths": {{ {paths} }},
          "components": {{ "schemas": {{ {schemas} }} }}
        }}"##
    )
}

fn get_op(id: &str, tag: &str, schema: &str, params: &str) -> String {
    format!(
        r##""get": {{
            "operationId": "{id}",
            "tags": ["{tag}"],
            {params}
            "responses": {{
              "200": {{
                "description": "ok",
                "content": {{ "application/json": {{ "schema": {schema} }} }}
              }}
            }}
        }}"##
    )
}

fn stub_call(tag: &str, operation_id: &str, args: &str) -> String {
    let module = crate::generator::names::module_path_for(tag);
    let mut path = module;
    path.push(rust_type_name(tag));
    let method = rust_field_name(&operation_method_name(tag, operation_id));
    format!(
        "vc_auto::api::{}::new(&c).{}({args})",
        path.join("::"),
        method
    )
}

#[test]
fn vec_string_ids_feed_get() {
    let json = spec(
        &format!(
            r##"
            "/items": {{ {} }},
            "/items/{{item}}": {{ {} }}
            "##,
            get_op(
                "Test.Items_list",
                "Test.Items",
                r#"{ "type": "array", "items": { "type": "string" } }"#,
                ""
            ),
            get_op(
                "Test.Item_get",
                "Test.Item",
                r#"{ "type": "string" }"#,
                r#""parameters": [{ "name": "item", "in": "path", "required": true, "schema": { "type": "string" } }],"#
            )
        ),
        "",
    );
    let src = planned_source(&load(&json)).unwrap();
    assert!(
        src.contains(&stub_call("Test.Items", "Test.Items_list", "")),
        "{src}"
    );
    assert!(
        src.contains("list.iter().map(|s| s.as_str()).collect()"),
        "{src}"
    );
    assert!(
        src.contains(&stub_call("Test.Item", "Test.Item_get", "id")),
        "{src}"
    );
}

#[test]
fn named_field_ids_match_parameter() {
    let json = spec(
        &format!(
            r##"
            "/items": {{ {} }},
            "/items/{{resourcePool}}": {{ {} }}
            "##,
            get_op(
                "Test.Items_list",
                "Test.Items",
                r##"{ "type": "array", "items": { "$ref": "#/components/schemas/Test.Summary" } }"##,
                ""
            ),
            get_op(
                "Test.Item_get",
                "Test.Item",
                r#"{ "type": "string" }"#,
                r#""parameters": [{ "name": "resourcePool", "in": "path", "required": true, "schema": { "type": "string" } }],"#
            )
        ),
        r##"
        "Test.Summary": {
          "type": "object",
          "properties": { "resource_pool": { "type": "string" }, "name": { "type": "string" } },
          "required": ["resource_pool", "name"]
        }
        "##,
    );
    let src = planned_source(&load(&json)).unwrap();
    assert!(
        src.contains("list.iter().map(|s| s.resource_pool.as_str()).collect()"),
        "{src}"
    );
}

#[test]
fn id_field_used_when_parameter_name_missing() {
    let json = spec(
        &format!(
            r##"
            "/items": {{ {} }},
            "/items/{{item}}": {{ {} }}
            "##,
            get_op(
                "Test.Items_list",
                "Test.Items",
                r##"{ "type": "array", "items": { "$ref": "#/components/schemas/Test.Summary" } }"##,
                ""
            ),
            get_op(
                "Test.Item_get",
                "Test.Item",
                r#"{ "type": "string" }"#,
                r#""parameters": [{ "name": "item", "in": "path", "required": true, "schema": { "type": "string" } }],"#
            )
        ),
        r##"
        "Test.Summary": {
          "type": "object",
          "properties": { "id": { "type": "string" }, "name": { "type": "string" } },
          "required": ["id", "name"]
        }
        "##,
    );
    let src = planned_source(&load(&json)).unwrap();
    assert!(
        src.contains("list.iter().map(|s| s.id.as_str()).collect()"),
        "{src}"
    );
}

#[test]
fn map_keys_are_ids() {
    let json = spec(
        &format!(
            r##"
            "/items": {{ {} }},
            "/items/{{item}}": {{ {} }}
            "##,
            get_op(
                "Test.Items_list",
                "Test.Items",
                r##"{ "type": "object", "additionalProperties": { "$ref": "#/components/schemas/Test.Info" } }"##,
                ""
            ),
            get_op(
                "Test.Item_get",
                "Test.Item",
                r#"{ "type": "string" }"#,
                r#""parameters": [{ "name": "item", "in": "path", "required": true, "schema": { "type": "string" } }],"#
            )
        ),
        r##"
        "Test.Info": {
          "type": "object",
          "properties": { "name": { "type": "string" } },
          "required": ["name"]
        }
        "##,
    );
    let src = planned_source(&load(&json)).unwrap();
    assert!(
        src.contains("list.keys().map(|k| k.as_str()).collect()"),
        "{src}"
    );
}

#[test]
fn items_array_uses_inner_rules() {
    let json = spec(
        &format!(
            r##"
            "/items": {{ {} }},
            "/items/{{item}}": {{ {} }}
            "##,
            get_op(
                "Test.Items_list",
                "Test.Items",
                r##"{ "$ref": "#/components/schemas/Test.ListResult" }"##,
                ""
            ),
            get_op(
                "Test.Item_get",
                "Test.Item",
                r#"{ "type": "string" }"#,
                r#""parameters": [{ "name": "item", "in": "path", "required": true, "schema": { "type": "string" } }],"#
            )
        ),
        r##"
        "Test.Summary": {
          "type": "object",
          "properties": { "item": { "type": "string" } },
          "required": ["item"]
        },
        "Test.ListResult": {
          "type": "object",
          "properties": {
            "items": { "type": "array", "items": { "$ref": "#/components/schemas/Test.Summary" } }
          },
          "required": ["items"]
        }
        "##,
    );
    let src = planned_source(&load(&json)).unwrap();
    assert!(
        src.contains("list.items.iter().map(|s| s.item.as_str()).collect()"),
        "{src}"
    );
}

#[test]
fn optional_id_skips_none() {
    let json = spec(
        &format!(
            r##"
            "/items": {{ {} }},
            "/items/{{item}}": {{ {} }}
            "##,
            get_op(
                "Test.Items_list",
                "Test.Items",
                r##"{ "type": "array", "items": { "$ref": "#/components/schemas/Test.Summary" } }"##,
                ""
            ),
            get_op(
                "Test.Item_get",
                "Test.Item",
                r#"{ "type": "string" }"#,
                r#""parameters": [{ "name": "item", "in": "path", "required": true, "schema": { "type": "string" } }],"#
            )
        ),
        r##"
        "Test.Summary": {
          "type": "object",
          "properties": { "item": { "type": "string" } }
        }
        "##,
    );
    let src = planned_source(&load(&json)).unwrap();
    assert!(
        src.contains("list.iter().filter_map(|s| s.item.as_deref()).collect()"),
        "{src}"
    );
}

#[test]
fn integer_id_is_not_covered() {
    let json = spec(
        &format!(
            r##"
            "/items": {{ {} }},
            "/items/{{item}}": {{ {} }}
            "##,
            get_op(
                "Test.Items_list",
                "Test.Items",
                r##"{ "type": "array", "items": { "$ref": "#/components/schemas/Test.Summary" } }"##,
                ""
            ),
            get_op(
                "Test.Item_get",
                "Test.Item",
                r#"{ "type": "string" }"#,
                r#""parameters": [{ "name": "item", "in": "path", "required": true, "schema": { "type": "string" } }],"#
            )
        ),
        r##"
        "Test.Summary": {
          "type": "object",
          "properties": { "item": { "type": "integer", "format": "int64" } },
          "required": ["item"]
        }
        "##,
    );
    let src = planned_source(&load(&json)).unwrap();
    assert!(
        src.contains(r#"p.not_covered("Test.Item_get", "ID is not a string")"#),
        "{src}"
    );
}

#[test]
fn path_without_list_is_not_covered() {
    let json = spec(
        &format!(
            r##""/items/{{item}}": {{ {} }}"##,
            get_op(
                "Test.Item_get",
                "Test.Item",
                r#"{ "type": "string" }"#,
                r#""parameters": [{ "name": "item", "in": "path", "required": true, "schema": { "type": "string" } }],"#
            )
        ),
        "",
    );
    let src = planned_source(&load(&json)).unwrap();
    assert!(
        src.contains(r#"p.not_covered("Test.Item_get", "no input-free list at /items")"#),
        "{src}"
    );
}

#[test]
fn task_get_is_not_covered() {
    let json = spec(
        &format!(
            r##""/items": {{ {} }}"##,
            get_op(
                "Test.Items_get$Task",
                "Test.Items",
                r#"{ "type": "string" }"#,
                ""
            )
        ),
        "",
    );
    let src = planned_source(&load(&json)).unwrap();
    assert!(
        src.contains(r#"p.not_covered("Test.Items_get$Task", "starts a task")"#),
        "{src}"
    );
    assert!(!src.contains("p.call(\"Test.Items_get$Task\""), "{src}");
}

#[test]
fn real_spec_coverage_and_pairing_counts() {
    let model = committed_model();
    let src = planned_source(&model).unwrap();
    let stats = sweep_stats(&model).unwrap();
    assert_eq!(stats.gets, 633);
    assert_eq!(stats.level1_paired, 193);
    assert_eq!(stats.level2_paired, 128);
    assert_eq!(stats.vec_string, 31);
    assert_eq!(stats.named_field, 72);
    assert_eq!(stats.id_field, 2);
    assert_eq!(stats.map_keys, 17);
    assert_eq!(stats.items, 6);
    assert_eq!(stats.unusable, 24);
    assert_eq!(stats.level1_called, 192);
    assert_eq!(stats.level2_called, 121);
    assert_eq!(stats.named_field_called, 65);

    let mut seen = std::collections::BTreeSet::new();
    for line in src.lines() {
        if let Some(idx) = line.find("p.call(\"") {
            let id = line[idx + 8..].split('"').next().unwrap();
            assert!(seen.insert(id.to_string()), "duplicate call {id}");
            assert!(!id.ends_with("$Task"), "{id}");
            assert!(
                !SWEEP_EXCLUDED.iter().any(|(excluded, _)| *excluded == id),
                "{id}"
            );
        }
        if let Some(idx) = line.find("p.not_covered(\"") {
            let id = line[idx + 15..].split('"').next().unwrap();
            assert!(seen.insert(id.to_string()), "duplicate not_covered {id}");
        }
    }
    assert_eq!(seen.len(), 633);
    assert_eq!(stats.calls + stats.not_covered.values().sum::<usize>(), 633);

    // WITH_ID lists exactly the level 2 calls, sorted.
    let start = src.find("pub const WITH_ID").expect("WITH_ID");
    let with_id: Vec<&str> = src[start..]
        .lines()
        .skip(1)
        .take_while(|line| !line.starts_with("];"))
        .map(|line| line.trim().trim_end_matches(',').trim_matches('"'))
        .collect();
    assert_eq!(with_id.len(), 121);
    assert!(with_id.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(with_id.contains(&"Vcenter.Vm.Hardware_get"));
    assert!(!with_id.contains(&"Vcenter.VM_list"));
}
