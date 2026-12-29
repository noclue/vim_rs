use indexmap::IndexMap;
use openapi30::{OpenAPI, RefOr};

use crate::auto_model::loader::type_conversion::{
    get_schemas, map_schema_to_datatype, resolve_schema_ref,
};
use crate::auto_model::model::{ApiModel, DataType, EnumRecovery, PrimitiveType};

const KNOWN_MAP_HINTS: &[(&str, &str)] = &[
    ("Content.SecurityPolicies.Info", "item_type_rules"),
    ("Vcenter.Storage.Policies.Compliance.Summary", "disks"),
    ("Vcenter.Storage.Policies.Compliance.VM.Info", "disks"),
];

/// Match a single documented enum-link line in a decoded description.
pub fn parse_enum_hint(description: &str) -> Result<Option<String>, anyhow::Error> {
    let normalized = description.replace("\r\n", "\n");
    let mut found = Vec::new();
    for line in normalized.lines() {
        let trimmed = line.trim();
        if let Some(name) = match_hint_line(trimmed) {
            found.push(name);
        }
    }
    match found.len() {
        0 => Ok(None),
        1 => Ok(Some(found.remove(0))),
        _ => Err(anyhow::anyhow!(
            "Ambiguous enum hint: multiple 'For more information see' lines"
        )),
    }
}

fn match_hint_line(trimmed: &str) -> Option<String> {
    const PREFIX: &str = "For more information see: *";
    if !trimmed.starts_with(PREFIX) || !trimmed.ends_with("*.") {
        return None;
    }
    let inner = &trimmed[PREFIX.len()..trimmed.len() - 2];
    if inner.is_empty()
        || !inner
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
    {
        return None;
    }
    Some(inner.to_string())
}

pub fn recover_documented_enums(
    api_model: &mut ApiModel,
    openapi: &OpenAPI,
) -> Result<Vec<EnumRecovery>, anyhow::Error> {
    let mut recoveries = Vec::new();
    recover_component_properties(api_model, &mut recoveries)?;
    recover_operation_sites(api_model, openapi, &mut recoveries)?;
    Ok(recoveries)
}

fn recover_component_properties(
    api_model: &mut ApiModel,
    recoveries: &mut Vec<EnumRecovery>,
) -> Result<(), anyhow::Error> {
    let names: Vec<String> = api_model.structs.keys().cloned().collect();
    for schema_name in names {
        let field_names: Vec<String> = api_model.structs[&schema_name]
            .fields
            .keys()
            .cloned()
            .collect();
        for field_name in field_names {
            let field = api_model.structs[&schema_name].fields[&field_name].clone();
            if field.origin_schema != schema_name {
                continue;
            }
            if let Some(target) = resolve_hint(
                api_model,
                &field.description,
                &format!("{schema_name}.{field_name}"),
            )? {
                if already_explicit_enum(&field.data_type) {
                    if explicit_enum_name(&field.data_type).as_deref() != Some(target.as_str()) {
                        return Err(anyhow::anyhow!(
                            "Conflicting enum hint on {}.{}: schema type {:?} vs documented {}",
                            schema_name,
                            field_name,
                            field.data_type,
                            target
                        ));
                    }
                    continue;
                }
                reject_unknown_map_hint(&schema_name, &field_name, &field.data_type)?;
                let promoted = promote_leaf(&field.data_type, &target).map_err(|e| {
                    anyhow::anyhow!(
                        "Incompatible enum hint on {}.{} targeting {}: {}",
                        schema_name,
                        field_name,
                        target,
                        e
                    )
                })?;
                let kind = recovery_kind(&field.data_type);
                api_model
                    .structs
                    .get_mut(&schema_name)
                    .unwrap()
                    .fields
                    .get_mut(&field_name)
                    .unwrap()
                    .data_type = promoted;
                recoveries.push(EnumRecovery {
                    site: format!("{schema_name}.{field_name}"),
                    target,
                    kind,
                });
            }
        }
    }
    Ok(())
}

fn recover_operation_sites(
    api_model: &mut ApiModel,
    openapi: &OpenAPI,
    recoveries: &mut Vec<EnumRecovery>,
) -> Result<(), anyhow::Error> {
    for (path, item) in &openapi.paths {
        let path_params = item.parameters.as_deref().unwrap_or(&[]);
        for (method, operation) in operations(item) {
            let Some(operation) = operation else { continue };
            let op_id = operation
                .operation_id
                .clone()
                .unwrap_or_else(|| format!("{method} {path}"));
            for param in path_params {
                recover_one_parameter(api_model, &op_id, param, recoveries)?;
            }
            if let Some(op_params) = &operation.parameters {
                for param in op_params {
                    let param = resolve_parameter(openapi, param)?;
                    recover_one_parameter(api_model, &op_id, param, recoveries)?;
                }
            }
            for (status, response) in &operation.responses.responses {
                let response = resolve_response(openapi, response)?;
                if let Some(target) = resolve_hint(
                    api_model,
                    response.description.as_str(),
                    &format!("{op_id}.response.{status}"),
                )? {
                    apply_response_recovery(api_model, openapi, &op_id, status, response, &target)?;
                    recoveries.push(EnumRecovery {
                        site: format!("{op_id}.response.{status}"),
                        target,
                        kind: "response".into(),
                    });
                }
            }
            if let Some(body) = &operation.request_body {
                let body = resolve_request_body(openapi, body)?;
                if let Some(media) = body.content.get("application/json") {
                    if let Some(schema) = &media.schema {
                        // Named component request bodies are recovered at the schema
                        // property sites. Only truly inline request objects are extra sites.
                        if matches!(schema, RefOr::Ref { .. }) {
                            continue;
                        }
                        if let Some(properties) = inline_request_properties(openapi, schema)? {
                            for (prop, prop_schema) in properties {
                                let desc = match prop_schema {
                                    RefOr::Val(s) => s.description.clone().unwrap_or_default(),
                                    RefOr::Ref { description, .. } => {
                                        description.clone().unwrap_or_default()
                                    }
                                };
                                if let Some(target) = resolve_hint(
                                    api_model,
                                    &desc,
                                    &format!("{op_id}.request.{prop}"),
                                )? {
                                    validate_inline_leaf(
                                        openapi,
                                        prop_schema,
                                        &target,
                                        &format!("{op_id}.request.{prop}"),
                                    )?;
                                    apply_inline_recovery(api_model, &op_id, prop, &target)?;
                                    recoveries.push(EnumRecovery {
                                        site: format!("{op_id}.request.{prop}"),
                                        target,
                                        kind: "inline-request".into(),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn recover_one_parameter(
    api_model: &mut ApiModel,
    op_id: &str,
    param: &openapi30::Parameter,
    recoveries: &mut Vec<EnumRecovery>,
) -> Result<(), anyhow::Error> {
    if let Some(target) = resolve_hint(
        api_model,
        param.description.as_deref().unwrap_or(""),
        &format!("{op_id}.parameter.{}", param.name),
    )? {
        recoveries.push(EnumRecovery {
            site: format!("{op_id}.parameter.{}", param.name),
            target: target.clone(),
            kind: "parameter".into(),
        });
        apply_parameter_recovery(api_model, op_id, &param.name, &target)?;
    }
    Ok(())
}

fn apply_parameter_recovery(
    api_model: &mut ApiModel,
    op_id: &str,
    param_name: &str,
    target: &str,
) -> Result<(), anyhow::Error> {
    let mut found = false;
    for interface in api_model.interfaces.values_mut() {
        if let Some(operation) = interface.operations.get_mut(op_id) {
            if let Some(parameter) = operation.parameters.get_mut(param_name) {
                found = true;
                promote_checked(
                    &mut parameter.data_type,
                    target,
                    &format!("{op_id}.parameter.{param_name}"),
                )?;
            }
        }
    }
    if !found {
        anyhow::bail!(
            "Enum hint on {op_id}.parameter.{param_name} has no matching loaded parameter"
        );
    }
    Ok(())
}

fn apply_response_recovery(
    api_model: &mut ApiModel,
    openapi: &OpenAPI,
    op_id: &str,
    status: &str,
    response: &openapi30::Response,
    target: &str,
) -> Result<(), anyhow::Error> {
    if !status.starts_with('2') {
        anyhow::bail!("Enum hint on {op_id}.response.{status} is not a successful JSON response");
    }
    let schema = response
        .content
        .as_ref()
        .and_then(|content| content.get("application/json"))
        .and_then(|media| media.schema.as_ref())
        .ok_or_else(|| {
            anyhow::anyhow!(
                "Enum hint on {op_id}.response.{status} has no application/json schema to promote"
            )
        })?;
    let declared = schema_leaf_type(openapi, schema, &format!("{op_id}.response.{status}"))?;
    let mut found = false;
    for interface in api_model.interfaces.values_mut() {
        if let Some(operation) = interface.operations.get_mut(op_id) {
            let output = operation.output.as_mut().ok_or_else(|| {
                anyhow::anyhow!(
                    "Enum hint on {op_id}.response.{status} has no loaded success response"
                )
            })?;
            found = true;
            if !leaf_compatible(output, &declared) {
                anyhow::bail!(
                    "Loaded response type {:?} on {op_id} does not match schema leaf {:?}",
                    output,
                    declared
                );
            }
            promote_checked(output, target, &format!("{op_id}.response.{status}"))?;
        }
    }
    if !found {
        anyhow::bail!("Enum hint on {op_id}.response.{status} has no matching loaded operation");
    }
    Ok(())
}

fn apply_inline_recovery(
    api_model: &mut ApiModel,
    op_id: &str,
    member: &str,
    target: &str,
) -> Result<(), anyhow::Error> {
    let mut found = false;
    for interface in api_model.interfaces.values_mut() {
        if let Some(operation) = interface.operations.get_mut(op_id) {
            if let Some(crate::auto_model::model::RequestBody::Inline { members, .. }) =
                &mut operation.request_body
            {
                if let Some(field) = members.get_mut(member) {
                    found = true;
                    promote_checked(
                        &mut field.data_type,
                        target,
                        &format!("{op_id}.request.{member}"),
                    )?;
                }
            }
        }
    }
    if !found {
        anyhow::bail!("Enum hint on {op_id}.request.{member} has no matching loaded inline member");
    }
    Ok(())
}

fn promote_checked(
    data_type: &mut DataType,
    target: &str,
    site: &str,
) -> Result<(), anyhow::Error> {
    if already_explicit_enum(data_type) {
        if explicit_enum_name(data_type).as_deref() != Some(target) {
            anyhow::bail!(
                "Conflicting enum hint on {site}: loaded type {:?} vs documented {target}",
                data_type
            );
        }
        return Ok(());
    }
    *data_type = promote_leaf(data_type, target)
        .map_err(|e| anyhow::anyhow!("Incompatible enum hint on {site} targeting {target}: {e}"))?;
    Ok(())
}

fn reject_unknown_map_hint(
    schema_name: &str,
    field_name: &str,
    data_type: &DataType,
) -> Result<(), anyhow::Error> {
    if matches!(strip_wrappers(data_type), DataType::Map(_))
        && !KNOWN_MAP_HINTS
            .iter()
            .any(|(schema, field)| *schema == schema_name && *field == field_name)
    {
        anyhow::bail!(
            "Ambiguous map enum hint on {schema_name}.{field_name}; only the three documented map-value sites are accepted"
        );
    }
    Ok(())
}

fn inline_request_properties<'a>(
    openapi: &'a OpenAPI,
    schema: &'a RefOr<openapi30::Schema>,
) -> Result<Option<&'a IndexMap<String, RefOr<openapi30::Schema>>>, anyhow::Error> {
    match schema {
        RefOr::Val(schema) => Ok(schema.properties.as_ref()),
        RefOr::Ref { .. } => {
            let schemas = get_schemas(openapi)
                .ok_or_else(|| anyhow::anyhow!("OpenAPI schemas missing for inline request"))?;
            let resolved = resolve_schema_ref(schema, schemas, "inline-request")?;
            Ok(resolved.properties.as_ref())
        }
    }
}

fn validate_inline_leaf(
    openapi: &OpenAPI,
    schema: &RefOr<openapi30::Schema>,
    target: &str,
    site: &str,
) -> Result<(), anyhow::Error> {
    let declared = schema_leaf_type(openapi, schema, site)?;
    promote_leaf(&declared, target).map_err(|e| {
        anyhow::anyhow!("Incompatible inline enum hint on {site} targeting {target}: {e}")
    })?;
    Ok(())
}

fn schema_leaf_type(
    openapi: &OpenAPI,
    schema: &RefOr<openapi30::Schema>,
    site: &str,
) -> Result<DataType, anyhow::Error> {
    let schemas = get_schemas(openapi)
        .ok_or_else(|| anyhow::anyhow!("OpenAPI schemas missing while resolving {site}"))?;
    let resolved = resolve_schema_ref(schema, schemas, site)?;
    map_schema_to_datatype(schema, resolved, schemas, site)
}

fn leaf_compatible(loaded: &DataType, declared: &DataType) -> bool {
    strip_wrappers(loaded) == strip_wrappers(declared)
        || explicit_enum_name(loaded) == explicit_enum_name(declared)
}

fn resolve_hint(
    api_model: &ApiModel,
    description: &str,
    site: &str,
) -> Result<Option<String>, anyhow::Error> {
    match parse_enum_hint(description) {
        Ok(None) => Ok(None),
        Ok(Some(target)) => {
            if !api_model.enums.contains_key(&target) {
                return Err(anyhow::anyhow!(
                    "Unresolved enum hint on {site}: '{target}' is not a named string enum"
                ));
            }
            Ok(Some(target))
        }
        Err(e) => Err(anyhow::anyhow!("Invalid enum hint on {site}: {e}")),
    }
}

fn already_explicit_enum(data_type: &DataType) -> bool {
    explicit_enum_name(data_type).is_some()
}

fn explicit_enum_name(data_type: &DataType) -> Option<String> {
    match data_type {
        DataType::Enum(name) => Some(name.clone()),
        DataType::Optional(inner) | DataType::Boxed(inner) => explicit_enum_name(inner),
        DataType::Array(inner) | DataType::Set(inner) | DataType::Map(inner) => {
            explicit_enum_name(inner)
        }
        _ => None,
    }
}

fn recovery_kind(data_type: &DataType) -> String {
    match strip_wrappers(data_type) {
        DataType::Array(_) | DataType::Set(_) => "array".into(),
        DataType::Map(_) => "map".into(),
        _ => "scalar".into(),
    }
}

fn strip_wrappers(data_type: &DataType) -> &DataType {
    match data_type {
        DataType::Optional(inner) | DataType::Boxed(inner) => strip_wrappers(inner),
        other => other,
    }
}

fn promote_leaf(data_type: &DataType, target: &str) -> Result<DataType, String> {
    match data_type {
        DataType::Primitive(PrimitiveType::String) => Ok(DataType::Enum(target.to_string())),
        DataType::Optional(inner) => Ok(DataType::Optional(Box::new(promote_leaf(inner, target)?))),
        DataType::Boxed(inner) => Ok(DataType::Boxed(Box::new(promote_leaf(inner, target)?))),
        DataType::Array(inner) => Ok(DataType::Array(Box::new(promote_leaf(inner, target)?))),
        DataType::Set(inner) => Ok(DataType::Set(Box::new(promote_leaf(inner, target)?))),
        DataType::Map(inner) => Ok(DataType::Map(Box::new(promote_leaf(inner, target)?))),
        DataType::Enum(name) if name == target => Ok(data_type.clone()),
        other => Err(format!("leaf {other:?} is not an unformatted string")),
    }
}

fn operations(item: &openapi30::PathItem) -> Vec<(&'static str, &Option<openapi30::Operation>)> {
    vec![
        ("GET", &item.get),
        ("PUT", &item.put),
        ("POST", &item.post),
        ("DELETE", &item.delete),
        ("OPTIONS", &item.options),
        ("HEAD", &item.head),
        ("PATCH", &item.patch),
        ("TRACE", &item.trace),
    ]
}

fn resolve_parameter<'a>(
    openapi: &'a OpenAPI,
    param: &'a RefOr<openapi30::Parameter>,
) -> Result<&'a openapi30::Parameter, anyhow::Error> {
    match param {
        RefOr::Val(p) => Ok(p),
        RefOr::Ref { reference, .. } => {
            let name = reference
                .strip_prefix("#/components/parameters/")
                .ok_or_else(|| anyhow::anyhow!("Invalid parameter reference '{reference}'"))?;
            let item = openapi
                .components
                .as_ref()
                .and_then(|c| c.parameters.as_ref())
                .and_then(|m| m.get(name))
                .ok_or_else(|| anyhow::anyhow!("Missing parameter reference '{reference}'"))?;
            resolve_parameter(openapi, item)
        }
    }
}

fn resolve_response<'a>(
    openapi: &'a OpenAPI,
    response: &'a RefOr<openapi30::Response>,
) -> Result<&'a openapi30::Response, anyhow::Error> {
    match response {
        RefOr::Val(r) => Ok(r),
        RefOr::Ref { reference, .. } => {
            let name = reference
                .strip_prefix("#/components/responses/")
                .ok_or_else(|| anyhow::anyhow!("Invalid response reference '{reference}'"))?;
            let item = openapi
                .components
                .as_ref()
                .and_then(|c| c.responses.as_ref())
                .and_then(|m| m.get(name))
                .ok_or_else(|| anyhow::anyhow!("Missing response reference '{reference}'"))?;
            resolve_response(openapi, item)
        }
    }
}

fn resolve_request_body<'a>(
    openapi: &'a OpenAPI,
    body: &'a RefOr<openapi30::RequestBody>,
) -> Result<&'a openapi30::RequestBody, anyhow::Error> {
    match body {
        RefOr::Val(b) => Ok(b),
        RefOr::Ref { reference, .. } => {
            let name = reference
                .strip_prefix("#/components/requestBodies/")
                .ok_or_else(|| anyhow::anyhow!("Invalid requestBody reference '{reference}'"))?;
            let item = openapi
                .components
                .as_ref()
                .and_then(|c| c.request_bodies.as_ref())
                .and_then(|m| m.get(name))
                .ok_or_else(|| anyhow::anyhow!("Missing requestBody reference '{reference}'"))?;
            resolve_request_body(openapi, item)
        }
    }
}
