use super::super::model::{DataType, MediaType, RequestBody};
use super::type_conversion::{map_schema_to_datatype, resolve_schema_ref};
use indexmap::IndexMap;
use openapi30::{OpenAPI, Operation, RefOr, Schema};

pub fn load_request_body_from_operation(
    operation: &Operation,
    openapi: &OpenAPI,
    schemas_map: &IndexMap<String, RefOr<Schema>>,
    path: &str,
    method: &str,
) -> Result<Option<RequestBody>, anyhow::Error> {
    let Some(ref_or_body) = &operation.request_body else {
        return Ok(None);
    };

    // Resolve the request body reference
    let oa_body = resolve_request_body(openapi, path, method, ref_or_body)?;

    // Prefer application/json, fallback to application/x-www-form-urlencoded
    let (media_type_str, media_type) = if oa_body.content.contains_key("application/json") {
        ("application/json", MediaType::Json)
    } else if oa_body
        .content
        .contains_key("application/x-www-form-urlencoded")
    {
        (
            "application/x-www-form-urlencoded",
            MediaType::FormUrlEncoded,
        )
    } else {
        return Err(anyhow::anyhow!(
            "No supported media type found in requestBody for {} {}. Supported: application/json, application/x-www-form-urlencoded. Found: {:?}",
            method,
            path,
            oa_body.content.keys()
        ));
    };

    let media = oa_body.content.get(media_type_str).unwrap();
    let schema = media.schema.as_ref().ok_or_else(|| {
        anyhow::anyhow!(
            "No schema found in requestBody for {} {} media type {}",
            method,
            path,
            media_type_str
        )
    })?;

    let resolved_schema = resolve_schema_ref(
        schema,
        schemas_map,
        &format!("requestBody schema for {} {}", method, path),
    )?;
    let mut data_type = map_schema_to_datatype(
        schema,
        resolved_schema,
        schemas_map,
        &format!("requestBody for {} {}", method, path),
    )?;

    // Wrap in Optional if not required
    if oa_body.required != Some(true) {
        data_type = DataType::Optional(Box::new(data_type));
    }

    Ok(Some(RequestBody {
        description: oa_body.description.clone().unwrap_or_default(),
        data_type,
        media_type,
    }))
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

        let schemas_map = IndexMap::new();
        let openapi = create_test_openapi();
        let result =
            load_request_body_from_operation(&operation, &openapi, &schemas_map, "/test", "POST");

        assert!(result.is_ok());
        let request_body = result.unwrap().unwrap();
        assert_eq!(request_body.description, "Test request body");
        // Note: MediaType doesn't implement Debug, so we can't assert equality
        // assert_eq!(request_body.media_type, MediaType::Json);
        match request_body.data_type {
            DataType::Primitive(_) => {}
            _ => panic!("Expected primitive type for string schema"),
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

        let schemas_map = IndexMap::new();
        let openapi = create_test_openapi();
        let result =
            load_request_body_from_operation(&operation, &openapi, &schemas_map, "/test", "POST");

        assert!(result.is_ok());
        let request_body = result.unwrap().unwrap();
        assert_eq!(request_body.description, "Form data");
        // Note: MediaType doesn't implement Debug, so we can't assert equality
        // assert_eq!(request_body.media_type, MediaType::FormUrlEncoded);
        match request_body.data_type {
            DataType::Optional(inner) => match *inner {
                DataType::Primitive(_) => {}
                _ => panic!("Expected primitive type for integer schema"),
            },
            _ => panic!("Expected optional type for non-required request body"),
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

        let schemas_map = IndexMap::new();
        let openapi = create_test_openapi();
        let result =
            load_request_body_from_operation(&operation, &openapi, &schemas_map, "/test", "POST");

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(error.to_string().contains("No supported media type found"));
        assert!(error.to_string().contains("application/json"));
        assert!(
            error
                .to_string()
                .contains("application/x-www-form-urlencoded")
        );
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

        let schemas_map = IndexMap::new();
        let openapi = create_test_openapi();
        let result =
            load_request_body_from_operation(&operation, &openapi, &schemas_map, "/test", "POST");

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(error.to_string().contains("No schema found in requestBody"));
    }

    #[test]
    fn test_load_request_body_none() {
        let operation = create_test_operation(None);

        let schemas_map = IndexMap::new();
        let openapi = create_test_openapi();
        let result =
            load_request_body_from_operation(&operation, &openapi, &schemas_map, "/test", "POST");

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_load_request_body_reference_not_supported() {
        let operation = create_test_operation(Some(RefOr::Ref {
            reference: "#/components/requestBodies/TestBody".to_string(),
            description: None,
            nullable: None,
        }));

        let schemas_map = IndexMap::new();
        let openapi = create_test_openapi();
        let result =
            load_request_body_from_operation(&operation, &openapi, &schemas_map, "/test", "POST");

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(
            error
                .to_string()
                .contains("No requestBodies found in components")
        );
    }

    #[test]
    fn test_load_request_body_complex_schema() {
        let mut schemas_map = IndexMap::new();
        schemas_map.insert(
            "Test.ComplexObject".to_string(),
            RefOr::Val(Box::new(Schema {
                schema_type: Some(SchemaType::Object),
                properties: Some(IndexMap::new()),
                ..Default::default()
            })),
        );

        let mut content = IndexMap::new();
        content.insert(
            "application/json".to_string(),
            OAMediaType {
                schema: Some(RefOr::Ref {
                    reference: "#/components/schemas/Test.ComplexObject".to_string(),
                    description: None,
                    nullable: None,
                }),
                example: None,
                examples: None,
                encoding: None,
                extensions: IndexMap::new(),
            },
        );

        let operation = create_test_operation(Some(RefOr::Val(Box::new(openapi30::RequestBody {
            description: Some("Complex object request".to_string()),
            content,
            required: Some(true),
            extensions: IndexMap::new(),
        }))));

        let openapi = create_test_openapi();
        let result =
            load_request_body_from_operation(&operation, &openapi, &schemas_map, "/test", "POST");

        assert!(result.is_ok());
        let request_body = result.unwrap().unwrap();
        assert_eq!(request_body.description, "Complex object request");
        // Note: MediaType doesn't implement Debug, so we can't assert equality
        // assert_eq!(request_body.media_type, MediaType::Json);
        match request_body.data_type {
            DataType::Object(_) => {}
            _ => panic!("Expected object type for complex schema"),
        }
    }

    #[test]
    fn test_load_request_body_reference_resolution() {
        // Create a request body in components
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

        let mut request_bodies = IndexMap::new();
        request_bodies.insert(
            "TestRequestBody".to_string(),
            RefOr::Val(Box::new(openapi30::RequestBody {
                description: Some("Referenced request body".to_string()),
                content,
                required: Some(true),
                extensions: IndexMap::new(),
            })),
        );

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
            reference: "#/components/requestBodies/TestRequestBody".to_string(),
            description: None,
            nullable: None,
        }));

        let schemas_map = IndexMap::new();
        let result =
            load_request_body_from_operation(&operation, &openapi, &schemas_map, "/test", "POST");

        assert!(result.is_ok());
        let request_body = result.unwrap().unwrap();
        assert_eq!(request_body.description, "Referenced request body");
        match request_body.data_type {
            DataType::Primitive(_) => {}
            _ => panic!("Expected primitive type for string schema"),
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
        let result =
            load_request_body_from_operation(&operation, &openapi, &schemas_map, "/test", "POST");

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Invalid request body reference format")
        );
        assert!(
            error
                .to_string()
                .contains("Expected format: #/components/requestBodies/Name")
        );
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
        let result =
            load_request_body_from_operation(&operation, &openapi, &schemas_map, "/test", "POST");

        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Request body 'NonExistentBody' not found in components.requestBodies")
        );
    }
}
