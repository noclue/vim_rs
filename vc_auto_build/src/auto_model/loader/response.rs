use indexmap::IndexMap;
use openapi30::{OpenAPI, Operation, RefOr, Schema};

use super::super::model::{DataType, ErrorResponse};
use super::nullable::schema_or_target_is_nullable;
use super::type_conversion::{map_schema_to_datatype, resolve_schema_ref};

const KNOWN_ERROR_ROOTS: &[&str] = &[
    "Vapi.Std.Errors.Error",
    "Oauth2.Errors.Error",
    "Appliance.Logging.Liagent.LogCollection.ClientError",
    "Appliance.Logging.Liagent.LogCollection.ServerError",
];

/// Loaded success output and documented errors for one operation.
#[derive(Debug)]
pub struct LoadedResponses {
    pub output: Option<DataType>,
    pub output_description: String,
    pub errors: Vec<ErrorResponse>,
    pub decisions: Vec<String>,
}

pub fn load_responses_from_operation(
    operation: &Operation,
    openapi: &OpenAPI,
    schemas_map: &IndexMap<String, RefOr<Schema>>,
    path: &str,
    method: &str,
    operation_id: &str,
) -> Result<LoadedResponses, anyhow::Error> {
    let mut success = Vec::new();
    let mut errors = Vec::new();

    for (status_code_str, response) in &operation.responses.responses {
        let status_code: u16 = status_code_str.parse().map_err(|_| {
            anyhow::anyhow!(
                "Operation '{operation_id}' has invalid status code '{status_code_str}'"
            )
        })?;
        if (200..300).contains(&status_code) {
            success.push((status_code, response));
        } else if (400..600).contains(&status_code) {
            errors.push(load_error_response(
                response,
                status_code,
                openapi,
                schemas_map,
                operation_id,
            )?);
        } else {
            anyhow::bail!("Operation '{operation_id}' has unexpected status code {status_code}");
        }
    }

    if success.len() != 1 {
        anyhow::bail!(
            "Operation '{operation_id}' must have exactly one 2xx response, found {}",
            success.len()
        );
    }

    errors.sort_by_key(|error| error.status);
    let (status, response) = success[0];
    let (output, output_description, decisions) = load_success_output(
        response,
        status,
        openapi,
        schemas_map,
        path,
        method,
        operation_id,
    )?;

    Ok(LoadedResponses {
        output,
        output_description,
        errors,
        decisions,
    })
}

fn load_success_output(
    response: &RefOr<openapi30::Response>,
    status_code: u16,
    openapi: &OpenAPI,
    schemas_map: &IndexMap<String, RefOr<Schema>>,
    path: &str,
    method: &str,
    operation_id: &str,
) -> Result<(Option<DataType>, String, Vec<String>), anyhow::Error> {
    let oa_response = resolve_response_ref(response, openapi, path, method)?;
    let description = oa_response.description.clone();
    let mut decisions = Vec::new();

    let Some(content) = &oa_response.content else {
        return Ok((None, description, decisions));
    };
    if content.is_empty() {
        return Ok((None, description, decisions));
    }
    if content.len() != 1 {
        anyhow::bail!(
            "Operation '{operation_id}' success response must have exactly one content type, found {:?}",
            content.keys().collect::<Vec<_>>()
        );
    }
    let (content_type, media) = content.iter().next().unwrap();
    if content_type != "application/json" {
        anyhow::bail!(
            "Operation '{operation_id}' success response has unsupported content type '{content_type}'"
        );
    }

    if status_code == 204 {
        decisions.push(format!(
            "Dropped documented 204 body of operation '{operation_id}'"
        ));
        return Ok((None, description, decisions));
    }

    let schema = media.schema.as_ref().ok_or_else(|| {
        anyhow::anyhow!("Operation '{operation_id}' success response has no schema")
    })?;
    let resolved = resolve_schema_ref(
        schema,
        schemas_map,
        &format!("response schema for {method} {path}"),
    )?;
    let mut data_type = map_schema_to_datatype(
        schema,
        resolved,
        schemas_map,
        &format!("response for {method} {path}"),
    )?;
    data_type = crate::auto_model::loader::nullable::wrap_nullable_named_collection_values(
        data_type,
        schemas_map,
    );
    if schema_or_target_is_nullable(schema, resolved, schemas_map) {
        data_type = DataType::Optional(Box::new(data_type));
        data_type = crate::auto_model::loader::nullable::collapse_optional(data_type);
    }
    Ok((Some(data_type), description, decisions))
}

fn load_error_response(
    response: &RefOr<openapi30::Response>,
    status: u16,
    openapi: &OpenAPI,
    schemas_map: &IndexMap<String, RefOr<Schema>>,
    operation_id: &str,
) -> Result<ErrorResponse, anyhow::Error> {
    let oa_response = resolve_response_ref(response, openapi, "", "")?;
    let description = oa_response.description.clone();
    let schema_name = error_schema_name(oa_response, schemas_map, operation_id, status)?;
    let root = error_root(&schema_name, schemas_map)?;
    if !KNOWN_ERROR_ROOTS.contains(&root.as_str()) {
        anyhow::bail!(
            "Operation '{operation_id}' documents error '{schema_name}' whose root '{root}' is not a known family"
        );
    }
    Ok(ErrorResponse {
        status,
        schema: schema_name,
        description,
    })
}

fn error_schema_name(
    response: &openapi30::Response,
    schemas_map: &IndexMap<String, RefOr<Schema>>,
    operation_id: &str,
    status: u16,
) -> Result<String, anyhow::Error> {
    let content = response.content.as_ref().ok_or_else(|| {
        anyhow::anyhow!("Operation '{operation_id}' error {status} has no content")
    })?;
    if content.len() != 1 {
        anyhow::bail!(
            "Operation '{operation_id}' error {status} must have exactly one content type"
        );
    }
    let (content_type, media) = content.iter().next().unwrap();
    if content_type != "application/json" {
        anyhow::bail!(
            "Operation '{operation_id}' error {status} has unsupported content type '{content_type}'"
        );
    }
    let schema = media.schema.as_ref().ok_or_else(|| {
        anyhow::anyhow!("Operation '{operation_id}' error {status} has no schema")
    })?;
    match schema {
        RefOr::Ref { reference, .. } => reference
            .strip_prefix("#/components/schemas/")
            .map(str::to_string)
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "Operation '{operation_id}' error {status} has invalid schema reference '{reference}'"
                )
            }),
        RefOr::Val(_) => {
            let resolved = resolve_schema_ref(schema, schemas_map, "error schema")?;
            if let Some(all_of) = &resolved.all_of {
                if all_of.len() == 1 {
                    if let RefOr::Ref { reference, .. } = &all_of[0] {
                        return reference
                            .strip_prefix("#/components/schemas/")
                            .map(str::to_string)
                            .ok_or_else(|| {
                                anyhow::anyhow!(
                                    "Operation '{operation_id}' error {status} has invalid allOf reference"
                                )
                            });
                    }
                }
            }
            anyhow::bail!(
                "Operation '{operation_id}' error {status} schema is not a named component"
            )
        }
    }
}

fn error_root(
    schema_name: &str,
    schemas_map: &IndexMap<String, RefOr<Schema>>,
) -> Result<String, anyhow::Error> {
    let mut current = schema_name.to_string();
    let mut seen = std::collections::HashSet::new();
    loop {
        if !seen.insert(current.clone()) {
            anyhow::bail!("Cycle in error schema allOf chain at '{current}'");
        }
        let Some(item) = schemas_map.get(&current) else {
            return Ok(current);
        };
        let schema = resolve_schema_ref(item, schemas_map, &current)?;
        if let Some(all_of) = &schema.all_of {
            if all_of.len() == 1 {
                if let RefOr::Ref { reference, .. } = &all_of[0] {
                    if let Some(next) = reference.strip_prefix("#/components/schemas/") {
                        current = next.to_string();
                        continue;
                    }
                }
            }
        }
        return Ok(current);
    }
}

fn resolve_response_ref<'a>(
    response: &'a RefOr<openapi30::Response>,
    openapi: &'a OpenAPI,
    path: &str,
    method: &str,
) -> Result<&'a openapi30::Response, anyhow::Error> {
    match response {
        RefOr::Ref { reference, .. } => {
            let response_name = reference
                .strip_prefix("#/components/responses/")
                .ok_or_else(|| anyhow::anyhow!(
                    "Invalid response reference format for {} {} (reference: {}). Expected format: #/components/responses/Name",
                    method, path, reference
                ))?;
            let responses = openapi
                .components
                .as_ref()
                .and_then(|c| c.responses.as_ref())
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "No responses found in components for {} {} (reference: {})",
                        method,
                        path,
                        reference
                    )
                })?;
            let ref_or_response = responses.get(response_name).ok_or_else(|| {
                anyhow::anyhow!(
                    "Response '{}' not found in components.responses for {} {}",
                    response_name,
                    method,
                    path
                )
            })?;
            match ref_or_response {
                RefOr::Ref {
                    reference: nested_ref,
                    ..
                } => Err(anyhow::anyhow!(
                    "Nested response references not supported for {} {} (reference: {})",
                    method,
                    path,
                    nested_ref
                )),
                RefOr::Val(response) => Ok(response),
            }
        }
        RefOr::Val(response) => Ok(response),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openapi30::{
        MediaType as OAMediaType, Operation as OAOperation, Response as OAResponse, SchemaType,
    };

    fn create_test_operation() -> OAOperation {
        OAOperation {
            tags: None,
            summary: None,
            description: None,
            external_docs: None,
            operation_id: None,
            parameters: None,
            request_body: None,
            responses: openapi30::Responses {
                default_response: None,
                responses: IndexMap::new(),
                extensions: IndexMap::new(),
            },
            callbacks: None,
            deprecated: None,
            security: None,
            servers: None,
            extensions: IndexMap::new(),
        }
    }

    fn create_test_openapi() -> OpenAPI {
        OpenAPI {
            openapi: "3.0.0".to_string(),
            info: openapi30::Info {
                title: "Test API".to_string(),
                version: "1.0.0".to_string(),
                description: None,
                terms_of_service: None,
                contact: None,
                license: None,
                extensions: IndexMap::new(),
            },
            servers: None,
            paths: IndexMap::new(),
            components: None,
            security: None,
            tags: None,
            external_docs: None,
            extensions: IndexMap::new(),
        }
    }

    fn json_response(description: &str, schema: RefOr<Schema>) -> RefOr<OAResponse> {
        RefOr::Val(Box::new(OAResponse {
            description: description.to_string(),
            content: Some({
                let mut content = IndexMap::new();
                content.insert(
                    "application/json".to_string(),
                    OAMediaType {
                        schema: Some(schema),
                        example: None,
                        examples: None,
                        encoding: None,
                        extensions: IndexMap::new(),
                    },
                );
                content
            }),
            headers: None,
            links: None,
            extensions: IndexMap::new(),
        }))
    }

    #[test]
    fn test_load_success_response() {
        let mut operation = create_test_operation();
        operation.responses.responses.insert(
            "200".to_string(),
            json_response(
                "Success response",
                RefOr::Val(Box::new(Schema {
                    schema_type: Some(SchemaType::String),
                    ..Default::default()
                })),
            ),
        );
        let loaded = load_responses_from_operation(
            &operation,
            &create_test_openapi(),
            &IndexMap::new(),
            "/test",
            "GET",
            "Test_get",
        )
        .unwrap();
        assert!(matches!(loaded.output, Some(DataType::Primitive(_))));
        assert_eq!(loaded.output_description, "Success response");
        assert!(loaded.errors.is_empty());
    }

    #[test]
    fn test_multiple_2xx_responses() {
        let mut operation = create_test_operation();
        operation.responses.responses.insert(
            "200".into(),
            json_response(
                "OK",
                RefOr::Val(Box::new(Schema {
                    schema_type: Some(SchemaType::String),
                    ..Default::default()
                })),
            ),
        );
        operation.responses.responses.insert(
            "201".into(),
            json_response(
                "Created",
                RefOr::Val(Box::new(Schema {
                    schema_type: Some(SchemaType::String),
                    ..Default::default()
                })),
            ),
        );
        let error = load_responses_from_operation(
            &operation,
            &create_test_openapi(),
            &IndexMap::new(),
            "/test",
            "POST",
            "Test_create",
        )
        .unwrap_err();
        assert!(error.to_string().contains("exactly one 2xx"));
        assert!(error.to_string().contains("Test_create"));
    }

    #[test]
    fn test_non_json_content_type() {
        let mut operation = create_test_operation();
        operation.responses.responses.insert(
            "200".into(),
            RefOr::Val(Box::new(OAResponse {
                description: "Success response".into(),
                content: Some({
                    let mut content = IndexMap::new();
                    content.insert(
                        "text/plain".into(),
                        OAMediaType {
                            schema: Some(RefOr::Val(Box::new(Schema {
                                schema_type: Some(SchemaType::String),
                                ..Default::default()
                            }))),
                            example: None,
                            examples: None,
                            encoding: None,
                            extensions: IndexMap::new(),
                        },
                    );
                    content
                }),
                headers: None,
                links: None,
                extensions: IndexMap::new(),
            })),
        );
        let error = load_responses_from_operation(
            &operation,
            &create_test_openapi(),
            &IndexMap::new(),
            "/test",
            "GET",
            "Test_get",
        )
        .unwrap_err();
        assert!(error.to_string().contains("unsupported content type"));
    }

    #[test]
    fn test_no_content_response() {
        let mut operation = create_test_operation();
        operation.responses.responses.insert(
            "204".into(),
            RefOr::Val(Box::new(OAResponse {
                description: "No content".into(),
                content: Some(IndexMap::new()),
                headers: None,
                links: None,
                extensions: IndexMap::new(),
            })),
        );
        let loaded = load_responses_from_operation(
            &operation,
            &create_test_openapi(),
            &IndexMap::new(),
            "/test",
            "DELETE",
            "Test_delete",
        )
        .unwrap();
        assert!(loaded.output.is_none());
    }
}
