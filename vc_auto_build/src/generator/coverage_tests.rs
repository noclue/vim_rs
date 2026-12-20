//! Independent coverage of generated operations against the raw spec.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use crate::auto_model::model::ApiModel;
use crate::generator::emit::emit_bindings;
use crate::generator::names::{operation_arg_name, operation_method_name, rust_field_name};

fn spec_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/vcenter.json")
}

fn committed_raw() -> Value {
    serde_json::from_str(&fs::read_to_string(spec_path()).unwrap()).unwrap()
}

fn committed_tree() -> crate::generator::emit::EmittedTree {
    let openapi: openapi30::OpenAPI =
        serde_json::from_str(&fs::read_to_string(spec_path()).unwrap()).unwrap();
    let model = ApiModel::try_from(openapi).unwrap();
    emit_bindings(&model).unwrap()
}

#[test]
fn generated_operations_match_raw_spec() {
    let raw = committed_raw();
    let expected = independent_operations(&raw);
    assert_eq!(expected.len(), 1360);
    let tree = committed_tree();
    let generated = scan_generated(&tree.files);
    assert_eq!(generated.len(), 1360, "generated method count");

    let mut missing = Vec::new();
    for (id, want) in &expected {
        let Some(got) = generated.get(id) else {
            missing.push(id.clone());
            continue;
        };
        assert_eq!(got.method, want.method, "{id} method");
        assert_eq!(got.template, want.template, "{id} template");
        assert_eq!(got.placeholders, want.placeholders, "{id} placeholders");
        assert_eq!(got.finish, want.finish, "{id} finish");
        assert_eq!(got.queries, want.queries, "{id} queries");
        assert_eq!(got.headers, want.headers, "{id} headers");
        assert_eq!(got.fields, want.fields, "{id} fields");
        assert_eq!(got.body, want.body, "{id} body");
        assert_eq!(got.form, want.form, "{id} form");
        assert_eq!(got.has_options, want.has_options, "{id} options");
        assert_eq!(
            got.positional.iter().cloned().collect::<BTreeSet<_>>(),
            want.positional.iter().cloned().collect::<BTreeSet<_>>(),
            "{id} positional"
        );
    }
    assert!(
        missing.is_empty(),
        "missing generated operations: {missing:?}"
    );
}

#[test]
fn optional_body_member_is_not_sent_as_query() {
    let spec = fixture_op(
        r#""post": {
          "tags": ["Test"],
          "operationId": "Test_post",
          "parameters": [{
            "name": "name",
            "in": "query",
            "required": true,
            "schema": { "type": "string" }
          }],
          "requestBody": {
            "required": true,
            "content": {
              "application/json": {
                "schema": {
                  "type": "object",
                  "properties": {
                    "name": { "type": "string" }
                  }
                }
              }
            }
          },
          "responses": { "204": { "description": "OK" } }
        }"#,
    );
    let openapi: openapi30::OpenAPI = serde_json::from_str(&spec).unwrap();
    let model = ApiModel::try_from(openapi).unwrap();
    let tree = emit_bindings(&model).unwrap();
    let generated = tree
        .files
        .values()
        .find(|body| body.contains("Operation ID: `Test_post`"))
        .expect("generated Test_post");
    assert!(
        generated.contains(r#".query("name", &name)"#),
        "{generated}"
    );
    assert!(
        generated.contains(r#".field("name", &options.name)"#),
        "{generated}"
    );
    assert!(
        !generated.contains(r#".query("name", &options.name)"#),
        "{generated}"
    );
}

#[test]
fn generator_failures_name_the_operation() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "unsupported method",
            &fixture_op(
                r#""head": { "tags": ["Test"], "operationId": "Test_head", "responses": { "200": { "description": "OK" } } }"#,
            ),
            "unsupported method HEAD",
        ),
        (
            "tag count",
            &fixture_op(
                r#""get": { "tags": ["Test", "Other"], "operationId": "Test_get", "responses": { "200": { "description": "OK" } } }"#,
            ),
            "must have exactly one tag",
        ),
        (
            "id prefix",
            &fixture_op(
                r#""get": { "tags": ["Test"], "operationId": "Other_get", "responses": { "200": { "description": "OK" } } }"#,
            ),
            "does not start with 'Test_'",
        ),
        (
            "two 2xx",
            &fixture_op(
                r#""get": { "tags": ["Test"], "operationId": "Test_get", "responses": { "200": { "description": "OK" }, "201": { "description": "Created" } } }"#,
            ),
            "must have exactly one 2xx response",
        ),
        (
            "two request content types",
            &fixture_op(
                r#""post": { "tags": ["Test"], "operationId": "Test_post", "requestBody": { "content": { "application/json": { "schema": { "type": "string" } }, "text/plain": { "schema": { "type": "string" } } } }, "responses": { "200": { "description": "OK" } } }"#,
            ),
            "must have exactly one content type",
        ),
        (
            "unsupported request content",
            &fixture_op(
                r#""post": { "tags": ["Test"], "operationId": "Test_post", "requestBody": { "content": { "text/plain": { "schema": { "type": "string" } } } }, "responses": { "200": { "description": "OK" } } }"#,
            ),
            "unsupported",
        ),
        (
            "two success content types",
            &fixture_op(
                r#""get": { "tags": ["Test"], "operationId": "Test_get", "responses": { "200": { "description": "OK", "content": { "application/json": { "schema": { "type": "string" } }, "text/plain": { "schema": { "type": "string" } } } } } }"#,
            ),
            "must have exactly one content type",
        ),
        (
            "unsupported success content",
            &fixture_op(
                r#""get": { "tags": ["Test"], "operationId": "Test_get", "responses": { "200": { "description": "OK", "content": { "text/plain": { "schema": { "type": "string" } } } } } }"#,
            ),
            "unsupported content type",
        ),
        (
            "path mismatch",
            &fixture_path(
                "/test/{id}",
                r#""get": { "tags": ["Test"], "operationId": "Test_get", "parameters": [ { "name": "other", "in": "path", "required": true, "schema": { "type": "string" } } ], "responses": { "200": { "description": "OK" } } }"#,
            ),
            "path placeholders",
        ),
        (
            "unknown error family",
            &fixture_op(
                r##""get": { "tags": ["Test"], "operationId": "Test_get", "responses": { "200": { "description": "OK" }, "400": { "description": "bad", "content": { "application/json": { "schema": { "$ref": "#/components/schemas/Test.OtherError" } } } } } }"##,
            ),
            "Test.OtherError",
        ),
        (
            "method named new",
            &fixture_op(
                r#""get": { "tags": ["Test"], "operationId": "Test_new", "responses": { "200": { "description": "OK" } } }"#,
            ),
            "named 'new'",
        ),
        (
            "duplicate method names",
            &fixture_two(
                r#""get": { "tags": ["Test"], "operationId": "Test_get", "responses": { "200": { "description": "OK" } } }"#,
                r#""post": { "tags": ["Test"], "operationId": "Test_Get", "responses": { "200": { "description": "OK" } } }"#,
            ),
            "same name 'get'",
        ),
        (
            "argument named self",
            &fixture_path(
                "/test/{self}",
                r#""get": { "tags": ["Test"], "operationId": "Test_get", "parameters": [ { "name": "self", "in": "path", "required": true, "schema": { "type": "string" } } ], "responses": { "200": { "description": "OK" } } }"#,
            ),
            "argument named 'self'",
        ),
        (
            "argument named body",
            &fixture_path(
                "/test/{body}",
                r#""get": { "tags": ["Test"], "operationId": "Test_get", "parameters": [ { "name": "body", "in": "path", "required": true, "schema": { "type": "string" } } ], "responses": { "200": { "description": "OK" } } }"#,
            ),
            "argument named 'body'",
        ),
        (
            "argument named options",
            &fixture_path(
                "/test/{options}",
                r#""get": { "tags": ["Test"], "operationId": "Test_get", "parameters": [ { "name": "options", "in": "path", "required": true, "schema": { "type": "string" } }, { "name": "filter", "in": "query", "schema": { "type": "string" } } ], "responses": { "200": { "description": "OK" } } }"#,
            ),
            "argument named 'options'",
        ),
        (
            "duplicate argument names",
            &fixture_path(
                "/test/{foo_bar}",
                r#""get": { "tags": ["Test"], "operationId": "Test_get", "parameters": [ { "name": "foo_bar", "in": "path", "required": true, "schema": { "type": "string" } }, { "name": "foo-bar", "in": "query", "required": true, "schema": { "type": "string" } } ], "responses": { "200": { "description": "OK" } } }"#,
            ),
            "two arguments named 'foo_bar'",
        ),
        (
            "duplicate options members",
            &fixture_op(
                r#""get": { "tags": ["Test"], "operationId": "Test_get", "parameters": [ { "name": "foo_bar", "in": "query", "schema": { "type": "string" } }, { "name": "foo-bar", "in": "header", "schema": { "type": "string" } } ], "responses": { "200": { "description": "OK" } } }"#,
            ),
            "two options members named 'foo_bar'",
        ),
        (
            "duplicate query keys",
            &fixture_with_schema(
                "Test.Filter",
                r#"{ "type": "object", "properties": { "name": { "type": "string" } } }"#,
                r##""get": { "tags": ["Test"], "operationId": "Test_get", "parameters": [ { "name": "name", "in": "query", "required": true, "schema": { "type": "string" } }, { "name": "filter", "in": "query", "required": true, "schema": { "$ref": "#/components/schemas/Test.Filter" } } ], "responses": { "200": { "description": "OK" } } }"##,
            ),
            "two query inputs that produce key 'name'",
        ),
        (
            "query object non-scalar",
            &fixture_with_schemas(
                r##""Test.Nested": { "type": "object", "properties": { "x": { "type": "string" } } }, "Test.Filter": { "type": "object", "properties": { "nested": { "$ref": "#/components/schemas/Test.Nested" } } }"##,
                r##""get": { "tags": ["Test"], "operationId": "Test_get", "parameters": [ { "name": "filter", "in": "query", "required": true, "schema": { "$ref": "#/components/schemas/Test.Filter" } } ], "responses": { "200": { "description": "OK" } } }"##,
            ),
            "must be a primitive type, array of primitive types, or structure with only primitive/array fields",
        ),
        (
            "secret options member",
            &fixture_op(
                r#""get": { "tags": ["Test"], "operationId": "Test_get", "parameters": [ { "name": "password", "in": "query", "schema": { "type": "string", "format": "password" } } ], "responses": { "200": { "description": "OK" } } }"#,
            ),
            "is a secret",
        ),
    ];

    for (name, spec, needle) in cases {
        let err = generate_fixture(spec).expect_err(name);
        assert!(err.contains(needle), "{name}: expected {needle:?} in {err}");
    }
}

fn generate_fixture(spec: &str) -> Result<(), String> {
    let openapi: openapi30::OpenAPI = serde_json::from_str(spec).map_err(|e| e.to_string())?;
    let model = ApiModel::try_from(openapi).map_err(|e| e.to_string())?;
    emit_bindings(&model).map(|_| ()).map_err(|e| e.to_string())
}

fn fixture_op(operation: &str) -> String {
    fixture_path("/test", operation)
}

fn fixture_path(path: &str, operation: &str) -> String {
    format!(
        r##"{{
          "openapi": "3.0.0",
          "info": {{ "title": "t", "version": "1" }},
          "tags": [{{ "name": "Test" }}, {{ "name": "Other" }}],
          "paths": {{ "{path}": {{ {operation} }} }},
          "components": {{
            "schemas": {{
              "Test.OtherError": {{
                "type": "object",
                "properties": {{ "code": {{ "type": "string" }} }}
              }}
            }}
          }}
        }}"##
    )
}

fn fixture_two(first: &str, second: &str) -> String {
    format!(
        r##"{{
          "openapi": "3.0.0",
          "info": {{ "title": "t", "version": "1" }},
          "tags": [{{ "name": "Test" }}],
          "paths": {{
            "/a": {{ {first} }},
            "/b": {{ {second} }}
          }},
          "components": {{ "schemas": {{}} }}
        }}"##
    )
}

fn fixture_with_schema(name: &str, schema: &str, operation: &str) -> String {
    fixture_with_schemas(&format!(r#""{name}": {schema}"#), operation)
}

fn fixture_with_schemas(schemas: &str, operation: &str) -> String {
    format!(
        r##"{{
          "openapi": "3.0.0",
          "info": {{ "title": "t", "version": "1" }},
          "tags": [{{ "name": "Test" }}],
          "paths": {{ "/test": {{ {operation} }} }},
          "components": {{ "schemas": {{ {schemas} }} }}
        }}"##
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ExpectedOp {
    method: String,
    template: String,
    placeholders: usize,
    finish: String,
    queries: BTreeMap<String, bool>,
    headers: BTreeMap<String, bool>,
    fields: BTreeMap<String, bool>,
    body: bool,
    form: bool,
    has_options: bool,
    positional: Vec<String>,
}

fn independent_operations(raw: &Value) -> BTreeMap<String, ExpectedOp> {
    let openapi: openapi30::OpenAPI = serde_json::from_value(raw.clone()).unwrap();
    let mut out = BTreeMap::new();
    let paths = raw["paths"].as_object().unwrap();
    for (path, item) in paths {
        for method in ["get", "post", "put", "patch", "delete"] {
            let Some(op) = item.get(method) else { continue };
            let id = op["operationId"].as_str().unwrap().to_string();
            let tag = op["tags"][0].as_str().unwrap();
            let params = collect_params(raw, item, op);
            let declared: BTreeSet<_> = params.iter().map(|p| p.name.clone()).collect();
            let template = strip_declared_bare_query(path, &declared);
            let placeholders = path_placeholders(path);
            let mut queries = BTreeMap::new();
            let mut headers = BTreeMap::new();
            let mut positional = Vec::new();
            for name in &placeholders {
                positional.push(operation_arg_name(name));
            }
            for param in &params {
                match param.location.as_str() {
                    "query" => {
                        queries.insert(param.name.clone(), !param.required);
                        if param.required {
                            positional.push(operation_arg_name(&param.name));
                        }
                    }
                    "header" => {
                        headers.insert(param.name.clone(), !param.required);
                    }
                    _ => {}
                }
            }
            let mut fields = BTreeMap::new();
            let mut body = false;
            let mut form = false;
            if let Some(rb) = op.get("requestBody") {
                let body_obj = resolve_ref(raw, rb, "requestBodies");
                let content = body_obj["content"].as_object().unwrap();
                let (media, media_obj) = content.iter().next().unwrap();
                let required = body_obj.get("required").and_then(Value::as_bool) == Some(true);
                if media == "application/x-www-form-urlencoded" {
                    form = true;
                    positional.push("body".into());
                } else if is_inline_object(raw, &media_obj["schema"]) {
                    let schema = inline_schema(&openapi, path, method);
                    let required_members: BTreeSet<_> = schema
                        .required
                        .clone()
                        .unwrap_or_default()
                        .into_iter()
                        .collect();
                    if let Some(props) = &schema.properties {
                        for name in props.keys() {
                            let member_required = required_members.contains(name);
                            fields.insert(name.clone(), !member_required);
                            if member_required {
                                positional.push(operation_arg_name(name));
                            }
                        }
                    }
                } else {
                    body = true;
                    positional.push("body".into());
                    let _ = required;
                }
            }
            let has_options = queries.values().any(|opt| *opt)
                || headers.values().any(|opt| *opt)
                || fields.values().any(|opt| *opt);
            if has_options {
                positional.push("options".into());
            }
            let finish = success_finish(raw, op);
            let method_name = rust_field_name(&operation_method_name(tag, &id));
            let _ = method_name;
            out.insert(
                id,
                ExpectedOp {
                    method: method.to_uppercase(),
                    template,
                    placeholders: placeholders.len(),
                    finish,
                    queries,
                    headers,
                    fields,
                    body,
                    form,
                    has_options,
                    positional,
                },
            );
        }
    }
    out
}

struct RawParam {
    name: String,
    location: String,
    required: bool,
}

fn collect_params(raw: &Value, item: &Value, op: &Value) -> Vec<RawParam> {
    let mut out = Vec::new();
    for source in [item.get("parameters"), op.get("parameters")] {
        let Some(list) = source.and_then(Value::as_array) else {
            continue;
        };
        for param in list {
            let param = resolve_ref(raw, param, "parameters");
            let location = param["in"].as_str().unwrap().to_string();
            let required = if location == "path" {
                true
            } else {
                param.get("required").and_then(Value::as_bool) == Some(true)
            };
            out.push(RawParam {
                name: param["name"].as_str().unwrap().to_string(),
                location,
                required,
            });
        }
    }
    out
}

fn success_finish(raw: &Value, op: &Value) -> String {
    let responses = op["responses"].as_object().unwrap();
    for (status, response) in responses {
        let code: u16 = status.parse().unwrap();
        if !(200..300).contains(&code) {
            continue;
        }
        let response = resolve_ref(raw, response, "responses");
        if code == 204 {
            return "empty".into();
        }
        let has_content = response
            .get("content")
            .and_then(Value::as_object)
            .is_some_and(|c| !c.is_empty());
        return if has_content { "json" } else { "empty" }.into();
    }
    "empty".into()
}

fn inline_schema<'a>(
    openapi: &'a openapi30::OpenAPI,
    path: &str,
    method: &str,
) -> &'a openapi30::Schema {
    let item = openapi.paths.get(path).unwrap();
    let op = match method {
        "get" => item.get.as_ref(),
        "post" => item.post.as_ref(),
        "put" => item.put.as_ref(),
        "patch" => item.patch.as_ref(),
        "delete" => item.delete.as_ref(),
        _ => None,
    }
    .unwrap();
    let body = op.request_body.as_ref().unwrap();
    let body = match body {
        openapi30::RefOr::Val(v) => v,
        openapi30::RefOr::Ref { reference, .. } => {
            let name = reference.rsplit('/').next().unwrap();
            match openapi
                .components
                .as_ref()
                .unwrap()
                .request_bodies
                .as_ref()
                .unwrap()
                .get(name)
                .unwrap()
            {
                openapi30::RefOr::Val(v) => v,
                _ => panic!("nested request body ref"),
            }
        }
    };
    let schema = body.content["application/json"].schema.as_ref().unwrap();
    match schema {
        openapi30::RefOr::Val(v) => v,
        openapi30::RefOr::Ref { .. } => panic!("inline body should not be a ref"),
    }
}

fn is_inline_object(raw: &Value, schema: &Value) -> bool {
    if schema.get("$ref").is_some() {
        return false;
    }
    let resolved = resolve_schema(raw, schema);
    resolved.get("properties").is_some()
        && resolved.get("additionalProperties").is_none()
        && resolved.get("allOf").is_none()
}

fn resolve_schema<'a>(raw: &'a Value, schema: &'a Value) -> &'a Value {
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        let name = reference.rsplit('/').next().unwrap();
        &raw["components"]["schemas"][name]
    } else {
        schema
    }
}

fn resolve_ref<'a>(raw: &'a Value, value: &'a Value, section: &str) -> &'a Value {
    if let Some(reference) = value.get("$ref").and_then(Value::as_str) {
        let name = reference.rsplit('/').next().unwrap();
        &raw["components"][section][name]
    } else {
        value
    }
}

fn strip_declared_bare_query(path: &str, declared: &BTreeSet<String>) -> String {
    let Some((base, query)) = path.split_once('?') else {
        return path.to_string();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|part| part.contains('=') || !declared.contains(*part))
        .collect();
    if kept.is_empty() {
        base.to_string()
    } else {
        format!("{base}?{}", kept.join("&"))
    }
}

fn path_placeholders(path: &str) -> Vec<String> {
    let path_only = path.split('?').next().unwrap_or(path);
    let mut names = Vec::new();
    let mut rest = path_only;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else { break };
        names.push(after[..close].to_string());
        rest = &after[close + 1..];
    }
    names
}

#[derive(Debug)]
struct GeneratedOp {
    method: String,
    template: String,
    placeholders: usize,
    finish: String,
    queries: BTreeMap<String, bool>,
    headers: BTreeMap<String, bool>,
    fields: BTreeMap<String, bool>,
    body: bool,
    form: bool,
    has_options: bool,
    positional: Vec<String>,
}

fn scan_generated(files: &BTreeMap<String, String>) -> BTreeMap<String, GeneratedOp> {
    let mut out = BTreeMap::new();
    for (path, contents) in files {
        if !path.ends_with("api_.rs") {
            continue;
        }
        for chunk in contents.split("Operation ID: `").skip(1) {
            let id = chunk.split('`').next().unwrap().to_string();
            let method_src = chunk
                .split("    pub fn ")
                .nth(1)
                .unwrap_or_else(|| panic!("missing method for {id}"));
            let method_src = method_src.split("\n    pub fn ").next().unwrap();
            let http = if method_src.contains("Method::Get") {
                "GET"
            } else if method_src.contains("Method::Post") {
                "POST"
            } else if method_src.contains("Method::Put") {
                "PUT"
            } else if method_src.contains("Method::Patch") {
                "PATCH"
            } else if method_src.contains("Method::Delete") {
                "DELETE"
            } else {
                panic!("{id} has no HTTP method");
            };
            let template = method_src
                .split("crate::core::op(")
                .nth(1)
                .and_then(|s| s.split(", ").nth(1))
                .and_then(|s| s.split(')').next())
                .map(|s| s.trim().trim_matches('"').to_string())
                .unwrap_or_else(|| panic!("{id} has no template"));
            let placeholders = method_src.matches(".path(").count();
            let finish = if method_src.contains(".json()") {
                "json"
            } else if method_src.contains(".empty()") {
                "empty"
            } else {
                panic!("{id} has no finish");
            };
            let queries = named_calls(method_src, ".query(");
            let headers = named_calls(method_src, ".header(");
            let fields = named_calls(method_src, ".field(");
            let body = method_src.contains(".body(");
            let form = method_src.contains(".form(");
            let has_options = method_src.contains("options: &");
            let positional = signature_args(method_src);
            out.insert(
                id,
                GeneratedOp {
                    method: http.into(),
                    template,
                    placeholders,
                    finish: finish.into(),
                    queries,
                    headers,
                    fields,
                    body,
                    form,
                    has_options,
                    positional,
                },
            );
        }
    }
    out
}

fn named_calls(method_src: &str, prefix: &str) -> BTreeMap<String, bool> {
    let mut out = BTreeMap::new();
    for part in method_src.split(prefix).skip(1) {
        let name = part
            .trim_start()
            .strip_prefix('"')
            .and_then(|s| s.split('"').next())
            .unwrap()
            .to_string();
        let optional = part.split(')').next().unwrap_or(part).contains("&options.");
        out.insert(name, optional);
    }
    out
}

fn signature_args(method_src: &str) -> Vec<String> {
    let sig = method_src.split("->").next().unwrap();
    let inside = sig
        .split_once('(')
        .map(|(_, rest)| rest.rsplit_once(')').map(|(a, _)| a).unwrap_or(rest))
        .unwrap_or("");
    let mut args = Vec::new();
    let mut current = String::new();
    let mut depth = 0i32;
    for ch in inside.chars() {
        match ch {
            '<' | '(' | '[' => {
                depth += 1;
                current.push(ch);
            }
            '>' | ')' | ']' => {
                depth -= 1;
                current.push(ch);
            }
            ',' if depth == 0 => {
                push_arg(&mut args, &current);
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    push_arg(&mut args, &current);
    args
}

fn push_arg(args: &mut Vec<String>, raw: &str) {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "&self" {
        return;
    }
    args.push(trimmed.split(':').next().unwrap().trim().to_string());
}
