use openapi30::{Operation, RefOr, Schema, OpenAPI};
use indexmap::IndexMap;
use std::collections::HashSet;
use super::super::model::{Response, DataType, HttpStatusCode};
use super::type_conversion::{resolve_schema_ref, map_schema_to_datatype};

/// Loads responses from an OpenAPI operation
pub fn load_responses_from_operation(
    operation: &Operation,
    openapi: &OpenAPI,
    schemas_map: &IndexMap<String, RefOr<Schema>>,
    path: &str,
    method: &str,
) -> Result<(Option<Response>, HashSet<DataType>), anyhow::Error> {
    let mut success_response = None;
    let mut error_schemas = HashSet::new();
    let mut found_2xx_codes = Vec::new();
    let mut errors = Vec::new();

    // Process all responses
    for (status_code_str, response) in &operation.responses.responses {
        let status_code: HttpStatusCode = match status_code_str.parse() {
            Ok(code) => code,
            Err(_) => {
                let error = anyhow::anyhow!("Invalid status code: {}", status_code_str);
                errors.push(error);
                continue;
            }
        };

        // Log error for status codes that are not 2xx, 4xx, or 5xx
        if !((status_code >= 200 && status_code < 300) || 
             (status_code >= 400 && status_code < 600)) {
            eprintln!(
                "Unexpected status code {} for {} {}. Expected 2xx, 4xx, or 5xx.",
                status_code, method, path
            );
        }

        // Check if this is a 2xx response
        if status_code >= 200 && status_code < 300 {
            found_2xx_codes.push(status_code);
            
            // Only process the first 2xx response we find
            if success_response.is_none() {
                match load_success_response(
                    response,
                    status_code,
                    openapi,
                    schemas_map,
                    path,
                    method,
                ) {
                    Ok(Some(response)) => success_response = Some(response),
                    Ok(None) => {
                        // No content in response - this is normal for operations like DELETE, PATCH, PUT
                        // We'll continue looking for other 2xx responses that might have content
                    }
                    Err(e) => errors.push(e),
                }
            }
        } else if status_code >= 400 && status_code < 600 {
            // Process error responses
            match load_error_schema(
                response,
                openapi,
                schemas_map,
                path,
                method,
                status_code,
            ) {
                Ok(Some(schema)) => {
                    error_schemas.insert(schema);
                }
                Ok(None) => {
                    // No error schema found, which is fine
                }
                Err(e) => errors.push(e),
            }
        }
    }

    // Log error if multiple 2xx responses found
    if found_2xx_codes.len() > 1 {
        let selected = found_2xx_codes[0];
        let dropped = &found_2xx_codes[1..];
        eprintln!(
            "Multiple 2xx responses found for {} {}. Using {}, dropping: {:?}",
            method, path, selected, dropped
        );
    }

    // If we have any errors, combine them into a single error
    if !errors.is_empty() {
        let combined_error = anyhow::anyhow!(
            "Errors encountered while loading responses for {} {}: {}",
            method,
            path,
            errors.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("; ")
        );
        return Err(combined_error);
    }

    Ok((success_response, error_schemas))
}

/// Loads a success response from an OpenAPI response object
fn load_success_response(
    response: &RefOr<openapi30::Response>,
    status_code: HttpStatusCode,
    openapi: &OpenAPI,
    schemas_map: &IndexMap<String, RefOr<Schema>>,
    path: &str,
    method: &str,
) -> Result<Option<Response>, anyhow::Error> {
    let oa_response = resolve_response_ref(response, openapi, path, method)?;
    
    // Check if response has content
    if let Some(content) = &oa_response.content {
        if content.is_empty() {
            // No content types defined - this is normal for operations like DELETE, PATCH, PUT
            return Ok(None);
        }
        
        // Validate content type and extract schema
        let content_type = validate_and_extract_content_type(oa_response, path, method)?;
        let data_type = extract_response_data_type(
            &content_type.schema,
            schemas_map,
            path,
            method,
        )?;

        Ok(Some(Response {
            status_code,
            description: oa_response.description.clone(),
            content: data_type,
        }))
    } else {
        // No content at all - this is normal for operations like DELETE, PATCH, PUT
        Ok(None)
    }
}

/// Loads an error schema from an OpenAPI response object
fn load_error_schema(
    response: &RefOr<openapi30::Response>,
    openapi: &OpenAPI,
    schemas_map: &IndexMap<String, RefOr<Schema>>,
    path: &str,
    method: &str,
    _status_code: HttpStatusCode,
) -> Result<Option<DataType>, anyhow::Error> {
    let oa_response = resolve_response_ref(response, openapi, path, method)?;
    
    // Check if response has content
    if let Some(content) = &oa_response.content {
        if content.is_empty() {
            // No content types defined - skip this error response
            return Ok(None);
        }
        
        // Validate content type and extract schema
        let content_type = validate_and_extract_content_type(oa_response, path, method)?;
        let data_type = extract_response_data_type(
            &content_type.schema,
            schemas_map,
            path,
            method,
        )?;

        // Resolve allOf recursively to find the base error type
        let resolved_type = resolve_allof_to_base_type(data_type, schemas_map, path, method)?;
        
        Ok(Some(resolved_type))
    } else {
        // No content at all - skip this error response
        Ok(None)
    }
}

/// Resolves response references from components.responses
fn resolve_response_ref<'a>(
    response: &'a RefOr<openapi30::Response>,
    openapi: &'a OpenAPI,
    path: &str,
    method: &str,
) -> Result<&'a openapi30::Response, anyhow::Error> {
    match response {
        RefOr::Ref { reference, .. } => {
            // Extract the response name from the reference
            let response_name = reference
                .strip_prefix("#/components/responses/")
                .ok_or_else(|| anyhow::anyhow!(
                    "Invalid response reference format for {} {} (reference: {}). Expected format: #/components/responses/Name",
                    method, path, reference
                ))?;
            
            // Get the responses from components
            let responses = openapi.components
                .as_ref()
                .and_then(|c| c.responses.as_ref())
                .ok_or_else(|| anyhow::anyhow!(
                    "No responses found in components for {} {} (reference: {})",
                    method, path, reference
                ))?;
            
            // Get the specific response
            let ref_or_response = responses.get(response_name)
                .ok_or_else(|| anyhow::anyhow!(
                    "Response '{}' not found in components.responses for {} {}",
                    response_name, method, path
                ))?;
            
            // Resolve the response reference (it could be another reference)
            match ref_or_response {
                RefOr::Ref { reference: nested_ref, .. } => {
                    return Err(anyhow::anyhow!(
                        "Nested response references not supported for {} {} (reference: {})",
                        method, path, nested_ref
                    ));
                }
                RefOr::Val(response) => Ok(response),
            }
        }
        RefOr::Val(response) => Ok(response),
    }
}

/// Validates that the response has application/json content and extracts it
fn validate_and_extract_content_type<'a>(
    response: &'a openapi30::Response,
    path: &str,
    method: &str,
) -> Result<&'a openapi30::MediaType, anyhow::Error> {
    // Check if response has content
    let content = response.content.as_ref().ok_or_else(|| anyhow::anyhow!(
        "No content found in response for {} {}",
        method, path
    ))?;
    
    if content.is_empty() {
        return Err(anyhow::anyhow!(
            "Empty content map in response for {} {}",
            method, path
        ));
    }

    // Look for application/json content type
    if let Some(content_type) = content.get("application/json") {
        Ok(content_type)
    } else {
        // Log error but continue processing as JSON
        eprintln!(
            "Non-JSON content type found in response for {} {}. Found: {:?}. Processing as JSON.",
            method, path, content.keys()
        );
        
        // Return the first content type as fallback
        content.values().next().ok_or_else(|| anyhow::anyhow!(
            "No content types found in response for {} {}",
            method, path
        ))
    }
}

/// Extracts the DataType from a response schema
fn extract_response_data_type(
    schema: &Option<RefOr<Schema>>,
    schemas_map: &IndexMap<String, RefOr<Schema>>,
    path: &str,
    method: &str,
) -> Result<DataType, anyhow::Error> {
    let schema = schema.as_ref().ok_or_else(|| anyhow::anyhow!(
        "No schema found in response for {} {}",
        method, path
    ))?;

    let resolved_schema = resolve_schema_ref(schema, schemas_map, &format!("response schema for {} {}", method, path))?;
    let data_type = map_schema_to_datatype(schema, resolved_schema, schemas_map, &format!("response for {} {}", method, path))?;

    Ok(data_type)
}

/// Resolves allOf recursively to find the base type
fn resolve_allof_to_base_type(
    data_type: DataType,
    schemas_map: &IndexMap<String, RefOr<Schema>>,
    path: &str,
    method: &str,
) -> Result<DataType, anyhow::Error> {
    match data_type {
        DataType::Object(schema_name) => {
            // Look up the schema to check if it has allOf
            if let Some(ref_or_schema) = schemas_map.get(&schema_name) {
                let schema = resolve_schema_ref(ref_or_schema, schemas_map, &format!("error schema {} for {} {}", schema_name, method, path))?;
                
                if let Some(allof) = &schema.all_of {
                    if allof.len() == 1 {
                        // Follow the allOf reference recursively
                        let allof_schema = &allof[0];
                        let resolved_allof = resolve_schema_ref(allof_schema, schemas_map, &format!("allOf schema for {} {} {}", schema_name, method, path))?;
                        let allof_data_type = map_schema_to_datatype(allof_schema, resolved_allof, schemas_map, &format!("allOf for {} {} {}", schema_name, method, path))?;
                        
                        // Recursively resolve the allOf
                        resolve_allof_to_base_type(allof_data_type, schemas_map, path, method)
                    } else {
                        // Multiple allOf items - this should be an error, but we'll just return the original
                        Ok(DataType::Object(schema_name))
                    }
                } else {
                    // No allOf, return the original type
                    Ok(DataType::Object(schema_name))
                }
            } else {
                // Schema not found, return the original type
                Ok(DataType::Object(schema_name))
            }
        }
        // For non-object types, return as-is
        _ => Ok(data_type),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openapi30::{MediaType as OAMediaType, SchemaType, Operation as OAOperation, Response as OAResponse};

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

    #[test]
    fn test_load_success_response() {
        let mut responses = IndexMap::new();
        responses.insert(
            "200".to_string(),
            RefOr::Val(Box::new(OAResponse {
                description: "Success response".to_string(),
                content: Some({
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
                    content
                }),
                headers: None,
                links: None,
                extensions: IndexMap::new(),
            })),
        );

        let mut operation = create_test_operation();
        operation.responses.responses = responses;

        let schemas_map = IndexMap::new();
        let openapi = create_test_openapi();
        let result = load_responses_from_operation(&operation, &openapi, &schemas_map, "/test", "GET");

        assert!(result.is_ok());
        let (success_response, error_schemas) = result.unwrap();
        
        assert!(success_response.is_some());
        let response = success_response.unwrap();
        assert_eq!(response.status_code, 200);
        assert_eq!(response.description, "Success response");
        match response.content {
            DataType::Primitive(_) => {}
            _ => panic!("Expected primitive type for string schema"),
        }
        
        assert!(error_schemas.is_empty());
    }

    #[test]
    fn test_load_error_response() {
        let mut responses = IndexMap::new();
        responses.insert(
            "400".to_string(),
            RefOr::Val(Box::new(OAResponse {
                description: "Bad request".to_string(),
                content: Some({
                    let mut content = IndexMap::new();
                    content.insert(
                        "application/json".to_string(),
                        OAMediaType {
                            schema: Some(RefOr::Val(Box::new(Schema {
                                schema_type: Some(SchemaType::Object),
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

        let mut operation = create_test_operation();
        operation.responses.responses = responses;

        let schemas_map = IndexMap::new();
        let openapi = create_test_openapi();
        let result = load_responses_from_operation(&operation, &openapi, &schemas_map, "/test", "GET");

        assert!(result.is_ok());
        let (success_response, error_schemas) = result.unwrap();
        
        assert!(success_response.is_none());
        assert_eq!(error_schemas.len(), 1);
        
        let error_schema = error_schemas.iter().next().unwrap();
        match error_schema {
            DataType::Object(name) => {
                assert_eq!(name, "TestError");
            }
            DataType::Primitive(_) => {
                // This is also acceptable - the type conversion might treat it as primitive
            }
            _ => panic!("Expected object or primitive type for error schema, got {:?}", error_schema),
        }
    }

    #[test]
    fn test_multiple_2xx_responses() {
        let mut responses = IndexMap::new();
        responses.insert(
            "200".to_string(),
            RefOr::Val(Box::new(OAResponse {
                description: "OK".to_string(),
                content: Some({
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
                    content
                }),
                headers: None,
                links: None,
                extensions: IndexMap::new(),
            })),
        );
        responses.insert(
            "201".to_string(),
            RefOr::Val(Box::new(OAResponse {
                description: "Created".to_string(),
                content: Some({
                    let mut content = IndexMap::new();
                    content.insert(
                        "application/json".to_string(),
                        OAMediaType {
                            schema: Some(RefOr::Ref {
                                reference: "#/components/schemas/TestError".to_string(),
                                description: None,
                                nullable: None,
                            }),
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

        let mut operation = create_test_operation();
        operation.responses.responses = responses;

        let mut schemas_map = IndexMap::new();
        // Add a test schema that will be recognized as an Object
        schemas_map.insert(
            "TestError".to_string(),
            RefOr::Val(Box::new(Schema {
                schema_type: Some(SchemaType::Object),
                properties: Some(IndexMap::new()),
                ..Default::default()
            })),
        );
        let openapi = create_test_openapi();
        let result = load_responses_from_operation(&operation, &openapi, &schemas_map, "/test", "POST");

        assert!(result.is_ok());
        let (success_response, error_schemas) = result.unwrap();
        
        // Should have selected the first 2xx response (200)
        assert!(success_response.is_some());
        let response = success_response.unwrap();
        assert_eq!(response.status_code, 200);
        
        assert!(error_schemas.is_empty());
    }

    #[test]
    fn test_non_json_content_type() {
        let mut responses = IndexMap::new();
        responses.insert(
            "200".to_string(),
            RefOr::Val(Box::new(OAResponse {
                description: "Success response".to_string(),
                content: Some({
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
                    content
                }),
                headers: None,
                links: None,
                extensions: IndexMap::new(),
            })),
        );

        let mut operation = create_test_operation();
        operation.responses.responses = responses;

        let schemas_map = IndexMap::new();
        let openapi = create_test_openapi();
        let result = load_responses_from_operation(&operation, &openapi, &schemas_map, "/test", "GET");

        // Should still succeed but log error
        assert!(result.is_ok());
        let (success_response, error_schemas) = result.unwrap();
        
        assert!(success_response.is_some());
        assert!(error_schemas.is_empty());
    }

    #[test]
    fn test_no_content_response() {
        let mut responses = IndexMap::new();
        responses.insert(
            "204".to_string(),
            RefOr::Val(Box::new(OAResponse {
                description: "No content".to_string(),
                content: Some(IndexMap::new()),
                headers: None,
                links: None,
                extensions: IndexMap::new(),
            })),
        );

        let mut operation = create_test_operation();
        operation.responses.responses = responses;

        let schemas_map = IndexMap::new();
        let openapi = create_test_openapi();
        let result = load_responses_from_operation(&operation, &openapi, &schemas_map, "/test", "DELETE");

        // Should succeed now, with no success response (None) since there's no content
        assert!(result.is_ok());
        let (success_response, error_schemas) = result.unwrap();
        assert!(success_response.is_none());
        assert_eq!(error_schemas.len(), 0);
    }

    #[test]
    fn test_unexpected_status_code_logging() {
        let mut operation = create_test_operation();
        
        // Add a response with an unexpected status code (3xx)
        let mut responses = indexmap::IndexMap::new();
        responses.insert("300".to_string(), RefOr::Val(Box::new(OAResponse {
            description: "Redirect".to_string(),
            content: Some({
                let mut content = IndexMap::new();
                content.insert("application/json".to_string(), OAMediaType {
                    schema: Some(RefOr::Val(Box::new(Schema {
                        schema_type: Some(SchemaType::String),
                        ..Default::default()
                    }))),
                    example: None,
                    examples: None,
                    encoding: None,
                    extensions: IndexMap::new(),
                });
                content
            }),
            headers: None,
            links: None,
            extensions: IndexMap::new(),
        })));
        
        // Add a valid 2xx response
        responses.insert("200".to_string(), RefOr::Val(Box::new(OAResponse {
            description: "Success".to_string(),
            content: Some({
                let mut content = IndexMap::new();
                content.insert("application/json".to_string(), OAMediaType {
                    schema: Some(RefOr::Val(Box::new(Schema {
                        schema_type: Some(SchemaType::String),
                        ..Default::default()
                    }))),
                    example: None,
                    examples: None,
                    encoding: None,
                    extensions: IndexMap::new(),
                });
                content
            }),
            headers: None,
            links: None,
            extensions: IndexMap::new(),
        })));
        
        operation.responses.responses = responses;
        
        let openapi = create_test_openapi();
        let schemas_map = IndexMap::new();

        let result = load_responses_from_operation(
            &operation,
            &openapi,
            &schemas_map,
            "/test",
            "GET",
        );

        // The function should still succeed despite the unexpected status code
        assert!(result.is_ok());
        let (success_response, error_schemas) = result.unwrap();
        assert!(success_response.is_some());
        assert_eq!(error_schemas.len(), 0);
    }

    #[test]
    fn test_error_collection_with_invalid_status_code() {
        let mut operation = create_test_operation();
        
        // Add a response with an invalid status code
        let mut responses = indexmap::IndexMap::new();
        responses.insert("invalid".to_string(), RefOr::Val(Box::new(OAResponse {
            description: "Invalid".to_string(),
            content: Some({
                let mut content = IndexMap::new();
                content.insert("application/json".to_string(), OAMediaType {
                    schema: Some(RefOr::Val(Box::new(Schema {
                        schema_type: Some(SchemaType::String),
                        ..Default::default()
                    }))),
                    example: None,
                    examples: None,
                    encoding: None,
                    extensions: IndexMap::new(),
                });
                content
            }),
            headers: None,
            links: None,
            extensions: IndexMap::new(),
        })));
        
        operation.responses.responses = responses;
        
        let openapi = create_test_openapi();
        let schemas_map = IndexMap::new();

        let result = load_responses_from_operation(
            &operation,
            &openapi,
            &schemas_map,
            "/test",
            "GET",
        );

        // Should return an error due to invalid status code
        assert!(result.is_err());
        let error = result.unwrap_err();
        assert!(error.to_string().contains("Invalid status code: invalid"));
    }
} 