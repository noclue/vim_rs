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
) -> (Vec<anyhow::Error>, Vec<String>) {
    let mut errors = Vec::new();
    let mut decisions = Vec::new();

    for (path, path_item) in &value.paths {
        let operations = [
            ("GET", &path_item.get),
            ("PUT", &path_item.put),
            ("POST", &path_item.post),
            ("DELETE", &path_item.delete),
            ("PATCH", &path_item.patch),
            ("OPTIONS", &path_item.options),
            ("HEAD", &path_item.head),
            ("TRACE", &path_item.trace),
        ];

        for (method, operation_opt) in operations {
            let Some(operation) = operation_opt else {
                continue;
            };
            if !matches!(method, "GET" | "POST" | "PUT" | "PATCH" | "DELETE") {
                let id = operation
                    .operation_id
                    .clone()
                    .unwrap_or_else(|| format!("{method} {path}"));
                errors.push(anyhow::anyhow!(
                    "Operation '{id}' uses unsupported method {method}"
                ));
                continue;
            }

            let Some(operation_id) = operation.operation_id.clone() else {
                errors.push(anyhow::anyhow!(
                    "Operation at path '{path}' with method '{method}' has no operationId"
                ));
                continue;
            };

            let empty_tags = Vec::new();
            let tags = operation.tags.as_ref().unwrap_or(&empty_tags);
            if tags.len() != 1 {
                errors.push(anyhow::anyhow!(
                    "Operation '{operation_id}' must have exactly one tag, found {}",
                    tags.len()
                ));
                continue;
            }
            let tag = &tags[0];
            if !operation_id.starts_with(&format!("{tag}_")) {
                errors.push(anyhow::anyhow!(
                    "Operation '{operation_id}' ID does not start with '{tag}_'"
                ));
                continue;
            }

            let schemas = match get_schemas(value) {
                Some(schemas) => schemas,
                None => {
                    errors.push(anyhow::anyhow!(
                        "Operation '{operation_id}' cannot be loaded: no schemas"
                    ));
                    continue;
                }
            };

            let parameters = match load_parameters_from_operation(
                operation, path_item, value, schemas, path, method,
            ) {
                Ok(params) => params,
                Err(param_errors) => {
                    errors.extend(param_errors);
                    continue;
                }
            };

            if let Err(e) = check_path_parameters(&operation_id, path, &parameters) {
                errors.push(e);
                continue;
            }

            let request_body = match load_request_body_from_operation(
                operation,
                value,
                schemas,
                path,
                method,
                &operation_id,
            ) {
                Ok(body) => body,
                Err(e) => {
                    errors.push(e);
                    continue;
                }
            };

            let loaded = match load_responses_from_operation(
                operation,
                value,
                schemas,
                path,
                method,
                &operation_id,
            ) {
                Ok(loaded) => loaded,
                Err(e) => {
                    errors.push(e);
                    continue;
                }
            };
            decisions.extend(loaded.decisions);

            let operation_model = Operation {
                id: operation_id.clone(),
                method: method.to_string(),
                path: path.clone(),
                description: operation.description.clone().unwrap_or_default(),
                deprecated: operation.deprecated == Some(true),
                parameters,
                request_body,
                output: loaded.output,
                output_description: loaded.output_description,
                errors: loaded.errors,
            };

            if let Some(interface) = interfaces.get_mut(tag) {
                interface.operations.insert(operation_id, operation_model);
            } else {
                errors.push(anyhow::anyhow!(
                    "Operation '{operation_id}' uses tag '{tag}' that is not declared"
                ));
            }
        }
    }

    (errors, decisions)
}

fn check_path_parameters(
    operation_id: &str,
    path: &str,
    parameters: &IndexMap<String, crate::auto_model::model::Parameter>,
) -> Result<(), anyhow::Error> {
    let path_only = path.split('?').next().unwrap_or(path);
    let mut placeholders = Vec::new();
    let mut rest = path_only;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            anyhow::bail!("Operation '{operation_id}' has an unclosed path placeholder");
        };
        placeholders.push(after[..close].to_string());
        rest = &after[close + 1..];
    }
    let declared: Vec<String> = parameters
        .values()
        .filter(|p| p.location == crate::auto_model::model::ParameterLocation::Path)
        .map(|p| p.name.clone())
        .collect();
    if placeholders != declared {
        anyhow::bail!(
            "Operation '{operation_id}' path placeholders {placeholders:?} differ from path parameters {declared:?}"
        );
    }
    Ok(())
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
                        "operationId": "Appliance.Access.Consolecli_get",
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": { "type": "boolean" }
                                    }
                                }
                            }
                        }
                    },
                    "put": {
                        "tags": ["Appliance.Access.Consolecli"],
                        "operationId": "Appliance.Access.Consolecli_set",
                        "requestBody": {
                            "description": "CLI access configuration",
                            "required": true,
                            "content": {
                                "application/json": {
                                    "schema": { "type": "boolean" }
                                }
                            }
                        },
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": { "type": "boolean" }
                                    }
                                }
                            }
                        }
                    }
                },
                "/appliance/access/shell": {
                    "get": {
                        "tags": ["Appliance.Access.Shell"],
                        "operationId": "Appliance.Access.Shell_get",
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": { "type": "boolean" }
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
        assert!(errors.is_empty(), "Unexpected errors: {:?}", errors);
        assert_eq!(api_model.interfaces.len(), 2);

        let consolecli_get = api_model.interfaces["Appliance.Access.Consolecli"]
            .operations
            .get("Appliance.Access.Consolecli_get")
            .expect("Consolecli_get operation not found");
        assert_eq!(consolecli_get.id, "Appliance.Access.Consolecli_get");
        assert_eq!(consolecli_get.method, "GET");
        assert_eq!(consolecli_get.path, "/appliance/access/consolecli");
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
                        "operationId": "Appliance.Access.Consolecli_get",
                        "responses": {
                            "200": { "description": "OK" }
                        }
                    },
                    "put": {
                        "tags": ["Appliance.Access.Consolecli", "Appliance.Access.Shell"],
                        "operationId": "Appliance.Access.Consolecli_set",
                        "responses": {
                            "200": { "description": "OK" }
                        }
                    },
                    "post": {
                        "tags": ["Appliance.Access.Unknown"],
                        "operationId": "Appliance.Access.Unknown_operation",
                        "responses": {
                            "200": { "description": "OK" }
                        }
                    },
                    "delete": {
                        "operationId": "Appliance.Access.NoTags_operation",
                        "responses": {
                            "200": { "description": "OK" }
                        }
                    },
                    "patch": {
                        "responses": {
                            "200": { "description": "OK" }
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

        let (_api_model, errors) = load_api_model_from_openapi(openapi_spec);
        let error_messages: Vec<String> = errors.iter().map(|e| e.to_string()).collect();

        assert!(
            error_messages
                .iter()
                .any(|msg| msg.contains("exactly one tag")
                    && msg.contains("Appliance.Access.Consolecli_set")),
            "{error_messages:?}"
        );
        assert!(
            error_messages
                .iter()
                .any(|msg| msg.contains("Unknown")
                    && msg.contains("Appliance.Access.Unknown_operation")),
            "{error_messages:?}"
        );
        assert!(
            error_messages
                .iter()
                .any(|msg| msg.contains("exactly one tag")
                    && msg.contains("Appliance.Access.NoTags_operation")),
            "{error_messages:?}"
        );
        assert!(
            error_messages
                .iter()
                .any(|msg| msg.contains("no operationId")),
            "{error_messages:?}"
        );
    }
}
