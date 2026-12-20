use super::super::model::{DataType, RequestBody};
use super::data_structures::fields_from_schema;
use super::type_conversion::{map_schema_to_datatype, resolve_schema_ref};
use indexmap::IndexMap;
use openapi30::{OpenAPI, Operation, RefOr, Schema};

pub fn load_request_body_from_operation(
    operation: &Operation,
    openapi: &OpenAPI,
    schemas_map: &IndexMap<String, RefOr<Schema>>,
    path: &str,
    method: &str,
    operation_id: &str,
) -> Result<Option<RequestBody>, anyhow::Error> {
    let Some(ref_or_body) = &operation.request_body else {
        return Ok(None);
    };

    let oa_body = resolve_request_body(openapi, path, method, ref_or_body)?;
    if oa_body.content.len() != 1 {
        anyhow::bail!(
            "Operation '{operation_id}' request body must have exactly one content type, found {:?}",
            oa_body.content.keys().collect::<Vec<_>>()
        );
    }
    let (media_type_str, media) = oa_body.content.iter().next().unwrap();
    let schema = media.schema.as_ref().ok_or_else(|| {
        anyhow::anyhow!(
            "Operation '{operation_id}' request body has no schema for {media_type_str}"
        )
    })?;

    let required = oa_body.required == Some(true);
    let description = oa_body.description.clone().unwrap_or_default();

    match media_type_str.as_str() {
        "application/x-www-form-urlencoded" => {
            let resolved_schema = resolve_schema_ref(
                schema,
                schemas_map,
                &format!("requestBody schema for {method} {path}"),
            )?;
            let mut data_type = map_schema_to_datatype(
                schema,
                resolved_schema,
                schemas_map,
                &format!("requestBody for {method} {path}"),
            )?;
            if !required {
                data_type = DataType::Optional(Box::new(data_type));
            }
            Ok(Some(RequestBody::Form {
                data_type,
                description,
            }))
        }
        "application/json" => {
            if is_inline_object(schema, schemas_map)? {
                let resolved = resolve_schema_ref(
                    schema,
                    schemas_map,
                    &format!("inline requestBody for {method} {path}"),
                )?;
                let (members, errors) = fields_from_schema(operation_id, resolved, schemas_map);
                if !errors.is_empty() {
                    anyhow::bail!(
                        "Operation '{operation_id}' inline request body: {}",
                        errors
                            .iter()
                            .map(|e| e.to_string())
                            .collect::<Vec<_>>()
                            .join("; ")
                    );
                }
                Ok(Some(RequestBody::Inline { members, required }))
            } else {
                let resolved_schema = resolve_schema_ref(
                    schema,
                    schemas_map,
                    &format!("requestBody schema for {method} {path}"),
                )?;
                let mut data_type = map_schema_to_datatype(
                    schema,
                    resolved_schema,
                    schemas_map,
                    &format!("requestBody for {method} {path}"),
                )?;
                if !required {
                    data_type = DataType::Optional(Box::new(data_type));
                }
                Ok(Some(RequestBody::Json {
                    data_type,
                    description,
                }))
            }
        }
        other => anyhow::bail!(
            "Operation '{operation_id}' request body has unsupported content type '{other}'"
        ),
    }
}

fn is_inline_object(
    schema: &RefOr<Schema>,
    schemas_map: &IndexMap<String, RefOr<Schema>>,
) -> Result<bool, anyhow::Error> {
    if matches!(schema, RefOr::Ref { .. }) {
        return Ok(false);
    }
    let resolved = resolve_schema_ref(schema, schemas_map, "inline request body")?;
    Ok(resolved.properties.is_some()
        && resolved
            .schema_type
            .as_ref()
            .is_none_or(|t| matches!(t, openapi30::SchemaType::Object)))
}

fn resolve_request_body<'a>(
    openapi: &'a OpenAPI,
    path: &str,
    method: &str,
    ref_or_body: &'a RefOr<openapi30::RequestBody>,
) -> Result<&'a openapi30::RequestBody, anyhow::Error> {
    let oa_body = match ref_or_body {
        RefOr::Ref { reference, .. } => resolve_request_body_ref(openapi, path, method, reference)?,
        RefOr::Val(body) => body,
    };
    Ok(oa_body)
}

fn resolve_request_body_ref<'a>(
    openapi: &'a OpenAPI,
    path: &str,
    method: &str,
    reference: &str,
) -> Result<&'a openapi30::RequestBody, anyhow::Error> {
    let request_body_name = reference
        .strip_prefix("#/components/requestBodies/")
        .ok_or_else(|| anyhow::anyhow!(
            "Invalid request body reference format for {} {} (reference: {}). Expected format: #/components/requestBodies/Name",
            method, path, reference
        ))?;
    let request_bodies = openapi
        .components
        .as_ref()
        .and_then(|c| c.request_bodies.as_ref())
        .ok_or_else(|| {
            anyhow::anyhow!(
                "No requestBodies found in components for {} {} (reference: {})",
                method,
                path,
                reference
            )
        })?;
    let ref_or_request_body = request_bodies.get(request_body_name).ok_or_else(|| {
        anyhow::anyhow!(
            "Request body '{}' not found in components.requestBodies for {} {}",
            request_body_name,
            method,
            path
        )
    })?;
    Ok(match ref_or_request_body {
        RefOr::Ref {
            reference: nested_ref,
            ..
        } => {
            return Err(anyhow::anyhow!(
                "Nested request body references not supported for {} {} (reference: {})",
                method,
                path,
                nested_ref
            ));
        }
        RefOr::Val(body) => body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use openapi30::{MediaType as OAMediaType, Operation as OAOperation, SchemaType};

    fn create_test_operation(request_body: Option<RefOr<openapi30::RequestBody>>) -> OAOperation {
        OAOperation {
            tags: None,
            summary: None,
            description: None,
            external_docs: None,
            operation_id: None,
            parameters: None,
            request_body,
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

    fn load(
        operation: &OAOperation,
        openapi: &OpenAPI,
        schemas: &IndexMap<String, RefOr<Schema>>,
    ) -> Result<Option<RequestBody>, anyhow::Error> {
        load_request_body_from_operation(operation, openapi, schemas, "/test", "POST", "Test_op")
    }

    #[test]
    fn test_load_request_body_json() {
        let mut content = IndexMap::new();
        content.insert(
            "application/json".to_string(),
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

        let operation = create_test_operation(Some(RefOr::Val(Box::new(openapi30::RequestBody {
            description: Some("Test request body".to_string()),
            content,
            required: Some(true),
            extensions: IndexMap::new(),
        }))));

        let request_body = load(&operation, &create_test_openapi(), &IndexMap::new())
            .unwrap()
            .unwrap();
        match request_body {
            RequestBody::Json {
                description,
                data_type,
            } => {
                assert_eq!(description, "Test request body");
                assert!(matches!(data_type, DataType::Primitive(_)));
            }
            other => panic!("expected JSON body, got {other:?}"),
        }
    }

    #[test]
    fn test_load_request_body_form_urlencoded() {
        let mut content = IndexMap::new();
        content.insert(
            "application/x-www-form-urlencoded".to_string(),
            OAMediaType {
                schema: Some(RefOr::Val(Box::new(Schema {
                    schema_type: Some(SchemaType::Integer),
                    ..Default::default()
                }))),
                example: None,
                examples: None,
                encoding: None,
                extensions: IndexMap::new(),
            },
        );

        let operation = create_test_operation(Some(RefOr::Val(Box::new(openapi30::RequestBody {
            description: Some("Form data".to_string()),
            content,
            required: Some(false),
            extensions: IndexMap::new(),
        }))));

        let request_body = load(&operation, &create_test_openapi(), &IndexMap::new())
            .unwrap()
            .unwrap();
        match request_body {
            RequestBody::Form { data_type, .. } => match data_type {
                DataType::Optional(inner) => assert!(matches!(*inner, DataType::Primitive(_))),
                other => panic!("expected optional form body, got {other:?}"),
            },
            other => panic!("expected form body, got {other:?}"),
        }
    }

    #[test]
    fn test_load_request_body_no_supported_media_type() {
        let mut content = IndexMap::new();
        content.insert(
            "text/plain".to_string(),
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

        let operation = create_test_operation(Some(RefOr::Val(Box::new(openapi30::RequestBody {
            description: None,
            content,
            required: None,
            extensions: IndexMap::new(),
        }))));

        let error = load(&operation, &create_test_openapi(), &IndexMap::new()).unwrap_err();
        assert!(error.to_string().contains("unsupported content type"));
        assert!(error.to_string().contains("Test_op"));
    }

    #[test]
    fn test_load_request_body_no_schema() {
        let mut content = IndexMap::new();
        content.insert(
            "application/json".to_string(),
            OAMediaType {
                schema: None,
                example: None,
                examples: None,
                encoding: None,
                extensions: IndexMap::new(),
            },
        );

        let operation = create_test_operation(Some(RefOr::Val(Box::new(openapi30::RequestBody {
            description: None,
            content,
            required: None,
            extensions: IndexMap::new(),
        }))));

        let error = load(&operation, &create_test_openapi(), &IndexMap::new()).unwrap_err();
        assert!(error.to_string().contains("no schema"));
    }

    #[test]
    fn test_load_request_body_none() {
        let operation = create_test_operation(None);
        let result = load(&operation, &create_test_openapi(), &IndexMap::new());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_load_inline_request_body() {
        let mut properties = IndexMap::new();
        properties.insert(
            "category_id".to_string(),
            RefOr::Val(Box::new(Schema {
                schema_type: Some(SchemaType::String),
                ..Default::default()
            })),
        );
        let mut content = IndexMap::new();
        content.insert(
            "application/json".to_string(),
            OAMediaType {
                schema: Some(RefOr::Val(Box::new(Schema {
                    schema_type: Some(SchemaType::Object),
                    properties: Some(properties),
                    required: Some(vec!["category_id".into()]),
                    ..Default::default()
                }))),
                example: None,
                examples: None,
                encoding: None,
                extensions: IndexMap::new(),
            },
        );
        let operation = create_test_operation(Some(RefOr::Val(Box::new(openapi30::RequestBody {
            description: None,
            content,
            required: Some(true),
            extensions: IndexMap::new(),
        }))));
        let body = load(&operation, &create_test_openapi(), &IndexMap::new())
            .unwrap()
            .unwrap();
        match body {
            RequestBody::Inline { members, required } => {
                assert!(required);
                assert!(members.contains_key("category_id"));
            }
            other => panic!("expected inline body, got {other:?}"),
        }
    }

    #[test]
    fn test_load_request_body_invalid_reference_format() {
        let operation = create_test_operation(Some(RefOr::Ref {
            reference: "invalid/reference/format".to_string(),
            description: None,
            nullable: None,
        }));

        let schemas_map = IndexMap::new();
        let openapi = create_test_openapi();
        let result = load_request_body_from_operation(
            &operation,
            &openapi,
            &schemas_map,
            "/test",
            "POST",
            "Test_op",
        );

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(error
            .to_string()
            .contains("Invalid request body reference format"));
        assert!(error
            .to_string()
            .contains("Expected format: #/components/requestBodies/Name"));
    }

    #[test]
    fn test_load_request_body_reference_not_found() {
        // Create components with empty requestBodies
        let mut request_bodies = IndexMap::new();
        let mut components = openapi30::Components {
            schemas: None,
            responses: None,
            parameters: None,
            examples: None,
            request_bodies: Some(request_bodies),
            headers: None,
            security_schemes: None,
            links: None,
            callbacks: None,
            extensions: IndexMap::new(),
        };

        let mut openapi = create_test_openapi();
        openapi.components = Some(components);

        let operation = create_test_operation(Some(RefOr::Ref {
            reference: "#/components/requestBodies/NonExistentBody".to_string(),
            description: None,
            nullable: None,
        }));

        let schemas_map = IndexMap::new();
        let result = load_request_body_from_operation(
            &operation,
            &openapi,
            &schemas_map,
            "/test",
            "POST",
            "Test_op",
        );

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(error
            .to_string()
            .contains("Request body 'NonExistentBody' not found in components.requestBodies"));
    }
}
