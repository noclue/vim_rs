use anyhow;
use indexmap::IndexMap;
use openapi30::OpenAPI;

use super::super::model::{Interface, Operation};
use super::parameters::load_parameters_from_operation;
use super::request_body::load_request_body_from_operation;
use super::response::load_responses_from_operation;
use super::type_conversion::get_schemas;

/// Loads interfaces from OpenAPI tags
pub fn load_interfaces_from_openapi(value: &OpenAPI) -> IndexMap<String, Interface> {
    let mut interfaces = IndexMap::new();

    // Create interfaces from tags
    if let Some(tags) = &value.tags {
        for tag in tags {
            let interface = Interface {
                name: tag.name.clone(),
                description: tag.description.clone().unwrap_or_default(),
                operations: IndexMap::new(),
            };
            interfaces.insert(tag.name.clone(), interface);
        }
    }

    interfaces
}

/// Loads operations from OpenAPI paths and associates them with interfaces
pub fn load_operations_from_openapi(
    value: &OpenAPI,
    interfaces: &mut IndexMap<String, Interface>,
) -> Vec<anyhow::Error> {
    let mut errors = Vec::new();

    // Process each path and operation
    for (path, path_item) in &value.paths {
        // Process each HTTP method manually since PathItem doesn't have an operations() method
        let operations = [
            ("GET", &path_item.get),
            ("PUT", &path_item.put),
            ("POST", &path_item.post),
            ("DELETE", &path_item.delete),
            ("OPTIONS", &path_item.options),
            ("HEAD", &path_item.head),
            ("PATCH", &path_item.patch),
            ("TRACE", &path_item.trace),
        ];

        for (method, operation_opt) in operations {
            if let Some(operation) = operation_opt {
                // Get the operation ID and tags
                let path_id = path.replace('/', "_").trim_start_matches('_').to_string();
                let default_id = format!("{}_{}", path_id, method);
                let operation_id = if let Some(id) = &operation.operation_id {
                    id.to_string()
                } else {
                    errors.push(anyhow::anyhow!(
                        "Operation at path '{}' with method '{}' has no operationId. Using generated ID: '{}'. Consider adding an operationId for better code generation.",
                        path, method, default_id
                    ));
                    default_id
                };

                let empty_tags = Vec::new();
                let tags = operation.tags.as_ref().unwrap_or(&empty_tags);

                // Log error if operation has more than one tag
                if tags.len() > 1 {
                    errors.push(anyhow::anyhow!(
                        "Operation '{}' has multiple tags: {:?}. This may cause unexpected behavior.",
                        operation_id, tags
                    ));
                }

                // Create the operation
                let path_string = path.clone();
                let method_string = method.to_string();
                let operation_model = Operation {
                    name: operation_id.clone(),
                    method: method_string,
                    path: path_string,
                    parameters: match get_schemas(&value)
                        .map(|schemas| {
                            load_parameters_from_operation(
                                operation, path_item, &value, schemas, path, &method,
                            )
                        })
                        .unwrap_or(Ok(IndexMap::new()))
                    {
                        Ok(params) => params,
                        Err(param_errors) => {
                            errors.extend(param_errors);
                            IndexMap::new()
                        }
                    },
                    request_body: match get_schemas(&value)
                        .map(|schemas| {
                            load_request_body_from_operation(
                                operation, &value, schemas, path, method,
                            )
                        })
                        .unwrap_or(Ok(None))
                    {
                        Ok(body) => body,
                        Err(e) => {
                            errors.push(e);
                            None
                        }
                    },
                    success_response: None,
                    error_schemas: std::collections::HashSet::new(),
                };
                let (success_response, error_schemas) = match get_schemas(&value)
                    .map(|schemas| {
                        load_responses_from_operation(operation, &value, schemas, path, method)
                    })
                    .unwrap_or(Ok((None, std::collections::HashSet::new())))
                {
                    Ok(loaded) => loaded,
                    Err(e) => {
                        errors.push(e);
                        (None, std::collections::HashSet::new())
                    }
                };
                let mut operation_model = operation_model;
                operation_model.success_response = success_response;
                operation_model.error_schemas = error_schemas;

                // Add operation to the appropriate interface(s)
                for tag in tags {
                    if let Some(interface) = interfaces.get_mut(tag) {
                        interface
                            .operations
                            .insert(operation_id.clone(), operation_model.clone());
                    } else {
                        // Create interface for tag if it doesn't exist
                        errors.push(anyhow::anyhow!(
                            "Creating missing interface '{}' for operation '{}'. Interface should be defined in OpenAPI tags.",
                            tag, operation_id
                        ));
                        let mut new_interface = Interface {
                            name: tag.clone(),
                            description: String::new(),
                            operations: IndexMap::new(),
                        };
                        new_interface
                            .operations
                            .insert(operation_id.clone(), operation_model.clone());
                        interfaces.insert(tag.clone(), new_interface);
                    }
                }

                // If no tags, create a default interface
                if tags.is_empty() {
                    let default_interface_name = "Default".to_string();
                    errors.push(anyhow::anyhow!(
                        "Operation '{}' has no tags, using 'Default' interface. Consider adding appropriate tags to the operation.",
                        operation_id
                    ));
                    if let Some(interface) = interfaces.get_mut(&default_interface_name) {
                        interface
                            .operations
                            .insert(operation_id.clone(), operation_model.clone());
                    } else {
                        let mut new_interface = Interface {
                            name: default_interface_name.clone(),
                            description: "Default interface for untagged operations".to_string(),
                            operations: IndexMap::new(),
                        };
                        new_interface
                            .operations
                            .insert(operation_id.clone(), operation_model);
                        interfaces.insert(default_interface_name, new_interface);
                    }
                }
            }
        }
    }

    errors
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auto_model::loader::load_api_model_from_openapi;

    #[test]
    fn test_interface_loading_from_tags() {
        const INTERFACE_LOADING_TEST_JSON: &str = r###"
        {
            "openapi": "3.0.0",
            "info": {
                "title": "Test API for Interface Loading",
                "version": "1.0.0"
            },
            "tags": [
                {
                    "name": "Appliance.Access.Consolecli",
                    "description": "Appliance.Access.Consolecli resource provides operations Get/Set enabled state of CLI."
                },
                {
                    "name": "Appliance.Access.Shell",
                    "description": "Appliance.Access.Shell resource provides operations to enable/disable shell access."
                }
            ],
            "paths": {
                "/appliance/access/consolecli": {
                    "get": {
                        "tags": ["Appliance.Access.Consolecli"],
                        "summary": "Get enabled state of CLI.",
                        "operationId": "Appliance.Access.Consolecli_get",
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "type": "object",
                                            "properties": {
                                                "enabled": {
                                                    "type": "boolean",
                                                    "description": "Whether CLI access is enabled."
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                    "put": {
                        "tags": ["Appliance.Access.Consolecli"],
                        "summary": "Set enabled state of CLI.",
                        "operationId": "Appliance.Access.Consolecli_set",
                        "requestBody": {
                            "description": "CLI access configuration",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "object",
                                        "properties": {
                                            "enabled": {
                                                "type": "boolean",
                                                "description": "Whether CLI access should be enabled."
                                            }
                                        }
                                    }
                                }
                            }
                        },
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "type": "object",
                                            "properties": {
                                                "success": {
                                                    "type": "boolean",
                                                    "description": "Operation success status."
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                "/appliance/access/shell": {
                    "get": {
                        "tags": ["Appliance.Access.Shell"],
                        "summary": "Get enabled state of shell access.",
                        "operationId": "Appliance.Access.Shell_get",
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "type": "object",
                                            "properties": {
                                                "enabled": {
                                                    "type": "boolean",
                                                    "description": "Whether shell access is enabled."
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {}
            }
        }
        "###;

        let openapi_spec: OpenAPI = serde_json::from_str(INTERFACE_LOADING_TEST_JSON)
            .expect("Failed to parse interface loading test OpenAPI JSON");

        let (api_model, errors) = load_api_model_from_openapi(openapi_spec);

        // Should have no errors
        assert!(errors.is_empty(), "Unexpected errors: {:?}", errors);

        // Should have 2 interfaces
        assert_eq!(api_model.interfaces.len(), 2, "Expected 2 interfaces");

        // Check Consolecli interface
        let consolecli_interface = api_model
            .interfaces
            .get("Appliance.Access.Consolecli")
            .expect("Consolecli interface not found");
        assert_eq!(consolecli_interface.name, "Appliance.Access.Consolecli");
        assert_eq!(
            consolecli_interface.description,
            "Appliance.Access.Consolecli resource provides operations Get/Set enabled state of CLI."
        );
        assert_eq!(
            consolecli_interface.operations.len(),
            2,
            "Expected 2 operations for Consolecli"
        );

        // Check Consolecli operations
        let consolecli_get = consolecli_interface
            .operations
            .get("Appliance.Access.Consolecli_get")
            .expect("Consolecli_get operation not found");
        assert_eq!(consolecli_get.name, "Appliance.Access.Consolecli_get");
        assert_eq!(consolecli_get.method, "GET");
        assert_eq!(consolecli_get.path, "/appliance/access/consolecli");

        let consolecli_set = consolecli_interface
            .operations
            .get("Appliance.Access.Consolecli_set")
            .expect("Consolecli_set operation not found");
        assert_eq!(consolecli_set.name, "Appliance.Access.Consolecli_set");
        assert_eq!(consolecli_set.method, "PUT");
        assert_eq!(consolecli_set.path, "/appliance/access/consolecli");

        // Check Shell interface
        let shell_interface = api_model
            .interfaces
            .get("Appliance.Access.Shell")
            .expect("Shell interface not found");
        assert_eq!(shell_interface.name, "Appliance.Access.Shell");
        assert_eq!(
            shell_interface.description,
            "Appliance.Access.Shell resource provides operations to enable/disable shell access."
        );
        assert_eq!(
            shell_interface.operations.len(),
            1,
            "Expected 1 operation for Shell"
        );

        // Check Shell operation
        let shell_get = shell_interface
            .operations
            .get("Appliance.Access.Shell_get")
            .expect("Shell_get operation not found");
        assert_eq!(shell_get.name, "Appliance.Access.Shell_get");
        assert_eq!(shell_get.method, "GET");
        assert_eq!(shell_get.path, "/appliance/access/shell");
    }

    #[test]
    fn test_interface_loading_error_conditions() {
        const INTERFACE_ERROR_TEST_JSON: &str = r###"
        {
            "openapi": "3.0.0",
            "info": {
                "title": "Test API for Interface Loading Error Conditions",
                "version": "1.0.0"
            },
            "tags": [
                {
                    "name": "Appliance.Access.Consolecli",
                    "description": "Appliance.Access.Consolecli resource provides operations Get/Set enabled state of CLI."
                }
            ],
            "paths": {
                "/appliance/access/consolecli": {
                    "get": {
                        "tags": ["Appliance.Access.Consolecli"],
                        "summary": "Get enabled state of CLI.",
                        "operationId": "Appliance.Access.Consolecli_get",
                        "responses": {
                            "200": {
                                "description": "OK"
                            }
                        }
                    },
                    "put": {
                        "tags": ["Appliance.Access.Consolecli", "Appliance.Access.Shell"],
                        "summary": "Set enabled state of CLI with multiple tags.",
                        "operationId": "Appliance.Access.Consolecli_set",
                        "responses": {
                            "200": {
                                "description": "OK"
                            }
                        }
                    },
                    "post": {
                        "tags": ["Appliance.Access.Unknown"],
                        "summary": "Operation with unknown tag.",
                        "operationId": "Appliance.Access.Unknown_operation",
                        "responses": {
                            "200": {
                                "description": "OK"
                            }
                        }
                    },
                    "delete": {
                        "summary": "Operation with no tags.",
                        "operationId": "Appliance.Access.NoTags_operation",
                        "responses": {
                            "200": {
                                "description": "OK"
                            }
                        }
                    },
                    "patch": {
                        "summary": "Operation with no operationId.",
                        "responses": {
                            "200": {
                                "description": "OK"
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {}
            }
        }
        "###;

        let openapi_spec: OpenAPI = serde_json::from_str(INTERFACE_ERROR_TEST_JSON)
            .expect("Failed to parse interface error test OpenAPI JSON");

        let (api_model, errors) = load_api_model_from_openapi(openapi_spec);

        // Should have errors for the problematic cases
        assert!(
            !errors.is_empty(),
            "Expected errors for problematic operations"
        );

        let error_messages: Vec<String> = errors.iter().map(|e| e.to_string()).collect();

        // Check for multiple tags error
        assert!(
            error_messages
                .iter()
                .any(|msg| msg.contains("multiple tags")
                    && msg.contains("Appliance.Access.Consolecli_set")),
            "Should have error for operation with multiple tags"
        );

        // Check for missing interface error
        assert!(
            error_messages
                .iter()
                .any(|msg| msg.contains("Creating missing interface")
                    && msg.contains("Appliance.Access.Unknown")),
            "Should have error for creating missing interface"
        );

        // Check for no tags error
        assert!(
            error_messages
                .iter()
                .any(|msg| msg.contains("no tags")
                    && msg.contains("Appliance.Access.NoTags_operation")),
            "Should have error for operation with no tags"
        );

        // Check for missing operationId error
        assert!(
            error_messages
                .iter()
                .any(|msg| msg.contains("no operationId")
                    && msg.contains("appliance_access_consolecli_PATCH")),
            "Should have error for operation with no operationId"
        );

        // Should have 4 interfaces: Consolecli, Unknown (created), Default (created), and Shell (from multiple tags)
        assert_eq!(api_model.interfaces.len(), 4, "Expected 4 interfaces");

        // Check that operations are still assigned correctly
        let consolecli_interface = api_model
            .interfaces
            .get("Appliance.Access.Consolecli")
            .expect("Consolecli interface not found");
        assert_eq!(
            consolecli_interface.operations.len(),
            2,
            "Expected 2 operations for Consolecli"
        );

        let unknown_interface = api_model
            .interfaces
            .get("Appliance.Access.Unknown")
            .expect("Unknown interface not found");
        assert_eq!(
            unknown_interface.operations.len(),
            1,
            "Expected 1 operation for Unknown"
        );

        let default_interface = api_model
            .interfaces
            .get("Default")
            .expect("Default interface not found");
        assert_eq!(
            default_interface.operations.len(),
            2,
            "Expected 2 operations for Default (no tags + no operationId)"
        );
    }
}
