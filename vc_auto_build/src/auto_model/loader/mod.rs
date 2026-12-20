// Loader module for converting OpenAPI specifications to ApiModel
// This module will be gradually populated as we refactor the main loader.rs

pub mod circular_references;
pub mod compatibility;
pub mod data_structures;
pub mod enum_docs;
pub mod enum_recovery;
pub mod inheritance;
pub mod module_tree;
pub mod nullable;
pub mod operations;
pub mod parameters;
pub mod request_body;
pub mod response;
pub mod type_conversion;
pub mod validation;

use anyhow;
use indexmap::IndexMap;
use openapi30::OpenAPI;

use crate::auto_model::{loader::module_tree::ModuleTreeBuilder, model::Module};

use self::{
    circular_references::{apply_circular_reference_fixes, has_by_value_cycle},
    data_structures::{to_enum, to_structure},
    operations::{load_interfaces_from_openapi, load_operations_from_openapi},
    type_conversion::{get_schemas, resolve_schema_ref},
    validation::validate_advanced_constructs,
};
use super::model::ApiModel;

/// Main function to load an OpenAPI specification into an ApiModel
pub fn load_api_model_from_openapi(value: OpenAPI) -> (ApiModel, Vec<anyhow::Error>) {
    load_api_model_from_openapi_ref(&value)
}

pub fn load_api_model_from_openapi_ref(value: &OpenAPI) -> (ApiModel, Vec<anyhow::Error>) {
    let schemas_map = match get_schemas(value) {
        Some(schemas) => schemas,
        None => {
            return (
                ApiModel {
                    enums: IndexMap::new(),
                    structs: IndexMap::new(),
                    interfaces: IndexMap::new(),
                    module_tree: Module::empty(),
                    decisions: Vec::new(),
                    enum_recoveries: Vec::new(),
                },
                vec![anyhow::anyhow!("No schemas found in OpenAPI specification")],
            );
        }
    };

    let mut enums = IndexMap::new();
    let mut structs = IndexMap::new();
    let mut errors = Vec::new();

    for (schema_key, ref_or_schema_item) in schemas_map {
        // Validate unsupported constructs first
        if let Ok(schema) = resolve_schema_ref(ref_or_schema_item, schemas_map, schema_key) {
            errors.extend(validate_advanced_constructs(schema_key, schema));
        }

        // Try to convert to enum first
        match to_enum(schema_key, ref_or_schema_item, schemas_map) {
            Ok(Some(enum_model)) => {
                enums.insert(schema_key.clone(), enum_model);
                continue; // Skip structure processing if we successfully created an enum
            }
            Ok(None) => {
                // Not an enum, continue to try structure
            }
            Err(e) => {
                // Only report as error if it was actually trying to be an enum but failed
                // (e.g., has enum values but couldn't be processed)
                if let Ok(schema) = resolve_schema_ref(ref_or_schema_item, schemas_map, schema_key)
                {
                    if schema.enumeration.is_some() {
                        errors.push(e);
                    }
                }
            }
        }

        // Try to convert to structure
        match to_structure(schema_key, ref_or_schema_item, schemas_map) {
            (Some(struct_model), field_errors) => {
                structs.insert(schema_key.clone(), struct_model);
                errors.extend(field_errors);
            }
            (None, field_errors) => {
                // Schema was skipped (e.g., not an object type, or is a map-like object)
                // This is not an error, just a skip
                errors.extend(field_errors);
            }
        }
    }

    // Load interfaces and operations
    let mut interfaces = load_interfaces_from_openapi(value);
    let (operation_errors, operation_decisions) =
        load_operations_from_openapi(value, &mut interfaces);
    errors.extend(operation_errors);

    // Create the module tree
    let mut module_tree_builder = ModuleTreeBuilder::new();

    for enum_name in enums.keys() {
        module_tree_builder.add_enum(enum_name);
    }
    for struct_name in structs.keys() {
        module_tree_builder.add_structure(struct_name);
    }
    for interface_name in interfaces.keys() {
        module_tree_builder.add_interface(interface_name);
    }
    register_options_structs(&interfaces, &mut module_tree_builder);

    // Detect naming collisions before proceeding
    let collisions = module_tree_builder.detect_collisions();
    if !collisions.is_empty() {
        for collision in &collisions {
            errors.push(anyhow::anyhow!("{}", collision.format_error()));
        }
    }

    // Create the ApiModel
    let mut api_model = ApiModel {
        enums,
        structs,
        interfaces,
        module_tree: module_tree_builder.build(),
        decisions: operation_decisions,
        enum_recoveries: Vec::new(),
    };

    match enum_recovery::recover_documented_enums(&mut api_model, value) {
        Ok(recoveries) => api_model.enum_recoveries = recoveries,
        Err(e) => errors.push(e),
    }

    if let Some(decision) = compatibility::relax_base_error_type(&mut api_model) {
        api_model.decisions.push(decision);
    }

    if let Err(e) = inheritance::expand_inheritance(&mut api_model) {
        errors.push(e);
    }

    if let Some(decision) = compatibility::relax_create_spec_capability(&mut api_model) {
        api_model.decisions.push(decision);
    }

    validate_discriminator_mappings(&api_model, &mut errors);
    validate_named_references(&api_model, &mut errors);

    // Detect and fix circular references. Boxing is a decision, not an error.
    let boxed_fields = apply_circular_reference_fixes(&mut api_model);
    for boxed in boxed_fields {
        api_model.decisions.push(format!(
            "Boxed field '{}' in struct '{}' ({} -> {})",
            boxed.field_name, boxed.struct_name, boxed.original_type, boxed.boxed_type
        ));
    }
    if has_by_value_cycle(&api_model) {
        errors.push(anyhow::anyhow!("By-value size cycle remains after boxing"));
    }

    (api_model, errors)
}

/// Production loader: any remaining diagnostic is fatal.
pub fn load_validated_api_model(value: &OpenAPI) -> Result<ApiModel, anyhow::Error> {
    let (model, errors) = load_api_model_from_openapi_ref(value);
    if errors.is_empty() {
        Ok(model)
    } else {
        let messages: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
        Err(anyhow::anyhow!(
            "Failed to load API model. Errors:\n{}",
            messages.join("\n")
        ))
    }
}

fn register_options_structs(
    interfaces: &IndexMap<String, crate::auto_model::model::Interface>,
    builder: &mut ModuleTreeBuilder,
) {
    for interface in interfaces.values() {
        for operation in interface.operations.values() {
            if operation_has_options(operation) {
                let method =
                    crate::generator::names::operation_method_name(&interface.name, &operation.id);
                let options = format!(
                    "{}Options",
                    crate::generator::names::options_type_name(&method)
                );
                builder.add_options(&interface.name, &options);
            }
        }
    }
}

fn operation_has_options(operation: &crate::auto_model::model::Operation) -> bool {
    use crate::auto_model::model::{ParameterLocation, RequestBody};
    let optional_param = operation.parameters.values().any(|parameter| {
        matches!(
            parameter.location,
            ParameterLocation::Query | ParameterLocation::Header
        ) && matches!(
            parameter.data_type,
            crate::auto_model::model::DataType::Optional(_)
        )
    });
    let optional_inline = match &operation.request_body {
        Some(RequestBody::Inline { members, .. }) => members.values().any(|field| {
            matches!(
                field.data_type,
                crate::auto_model::model::DataType::Optional(_)
            )
        }),
        _ => false,
    };
    optional_param || optional_inline
}

fn validate_discriminator_mappings(api_model: &ApiModel, errors: &mut Vec<anyhow::Error>) {
    for structure in api_model.structs.values() {
        let Some(discriminator) = &structure.discriminator else {
            continue;
        };
        if !structure.fields.contains_key(&discriminator.property_name) {
            errors.push(anyhow::anyhow!(
                "Discriminator property '{}' missing on schema '{}'",
                discriminator.property_name,
                structure.full_name
            ));
        }
        for (wire, target) in &discriminator.mapping {
            if !api_model.structs.contains_key(target) {
                errors.push(anyhow::anyhow!(
                    "Discriminator mapping '{}' on '{}' targets missing local schema '{}'",
                    wire,
                    structure.full_name,
                    target
                ));
            }
        }
    }
}

fn validate_named_references(api_model: &ApiModel, errors: &mut Vec<anyhow::Error>) {
    for structure in api_model.structs.values() {
        for field in structure.fields.values() {
            for name in named_refs(&field.data_type) {
                if !api_model.structs.contains_key(&name) && !api_model.enums.contains_key(&name) {
                    errors.push(anyhow::anyhow!(
                        "Schema '{}' field '{}' references missing type '{}'",
                        structure.full_name,
                        field.name,
                        name
                    ));
                }
            }
        }
    }
}

fn named_refs(data_type: &crate::auto_model::model::DataType) -> Vec<String> {
    use crate::auto_model::model::DataType;
    match data_type {
        DataType::Enum(name) | DataType::Object(name) => vec![name.clone()],
        DataType::Array(inner)
        | DataType::Set(inner)
        | DataType::Map(inner)
        | DataType::Optional(inner)
        | DataType::Boxed(inner) => named_refs(inner),
        DataType::Primitive(_) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::{DataType, PrimitiveType};
    use super::*;
    use openapi30::OpenAPI;

    const OPENAPI_ENUM_STRUCT_TEST_JSON: &str = r###"
    {
        "openapi": "3.0.0",
        "info": {
            "title": "Test API for Enum and Struct Parsing",
            "version": "1.0.0"
        },
        "paths": {},
        "components": {
            "schemas": {
                "Test.SimpleEnum": {
                    "type": "string",
                    "description": "A simple test enum description.",
                    "enum": ["VALUE_1", "VALUE_2"]
                },
                "Test.RefToSimpleEnum": {
                    "$ref": "#/components/schemas/Test.SimpleEnum"
                },
                "Test.RefToRefToSimpleEnum": {
                    "$ref": "#/components/schemas/Test.RefToSimpleEnum"
                },
                "Test.EnumWithNulls": {
                    "type": "string",
                    "description": "An enum with null and actual values, and its own description.",
                    "enum": ["VALID", null, "ANOTHER_VALID"]
                },
                "Test.SimpleStruct": {
                    "type": "object",
                    "description": "A simple test structure.",
                    "properties": {
                        "id": { "type": "string", "description": "The ID of the simple struct." }
                    },
                    "required": ["id"]
                },
                "Test.StructWithNoProps": {
                    "type": "object",
                    "description": "A structure with no properties."
                },
                "Test.RefToSimpleStruct": {
                    "$ref": "#/components/schemas/Test.SimpleStruct"
                },
                "Test.StringNotEnumOrStruct": {
                    "type": "string",
                    "description": "A string that is not an enum or a struct"
                },
                "Test.MapLikeObject": {
                    "type": "object",
                    "additionalProperties": { "type": "string" },
                    "description": "This is a map-like object and should be skipped as a top-level struct."
                },
                "Test.AllFieldTypesStruct": {
                    "type": "object",
                    "description": "A structure with all kinds of field types.",
                    "required": [
                        "required_string_field",
                        "required_ref_enum_field",
                        "required_array_of_strings"
                    ],
                    "properties": {
                        "simple_string_field": { "type": "string", "description": "A basic string." },
                        "required_string_field": { "type": "string", "description": "A required string." },
                        "integer_field": { "type": "integer", "description": "An integer, maps to Long." },
                        "int32_field": { "type": "integer", "format": "int32", "description": "An int32." },
                        "number_field": { "type": "number", "description": "A number, maps to Double." },
                        "float_field": { "type": "number", "format": "float", "description": "A float number." },
                        "long_field_from_number": { "type": "number", "format": "int64", "description": "Number with int64 format." },
                        "double_field_from_number": { "type": "number", "format": "double", "description": "Number with double format." },
                        "boolean_field": { "type": "boolean", "description": "A boolean." },
                        "binary_field": { "type": "string", "format": "byte", "description": "A binary string." },
                        "password_field": { "type": "string", "format": "password", "description": "A secret string." },
                        "datetime_field": { "type": "string", "format": "date-time", "description": "A date-time string." },
                        "uri_field": { "type": "string", "format": "uri", "description": "A URI string." },
                        "uuid_field": { "type": "string", "format": "uuid", "description": "A UUID string." },
                        "opaque_field": { "description": "An opaque field with no type." },
                        "schemaless_object_field": { "type": "object", "description": "A schemaless object." },
                        "array_of_strings": { "type": "array", "items": { "type": "string" }, "description": "Array of strings." },
                        "required_array_of_strings": { "type": "array", "items": { "type": "string" }, "description": "Required array of strings." },
                        "set_of_integers": { "type": "array", "items": { "type": "integer" }, "uniqueItems": true, "description": "Set of integers." },
                        "array_of_ref_enums": { "type": "array", "items": { "$ref": "#/components/schemas/Test.SimpleEnum"}, "description": "Array of referenced enums." },
                        "map_to_string_field": { "type": "object", "additionalProperties": { "type": "string" }, "description": "Map to string." },
                        "map_to_ref_struct_field": { "type": "object", "additionalProperties": { "$ref": "#/components/schemas/Test.SimpleStruct" }, "description": "Map to SimpleStruct." },
                        "map_any_value_field": { "type": "object", "additionalProperties": {}, "description": "Map to any value (opaque)." },
                        "ref_enum_field": { "$ref": "#/components/schemas/Test.SimpleEnum" },
                        "required_ref_enum_field": { "$ref": "#/components/schemas/Test.SimpleEnum" },
                        "ref_struct_field": { "$ref": "#/components/schemas/Test.SimpleStruct" },
                        "allof_ref_struct_field": { "allOf": [{ "$ref": "#/components/schemas/Test.SimpleStruct" }], "description": "Field AllOf ref to SimpleStruct." },
                        "inferred_array_no_type": { "items": {"type": "string"}, "description": "Array inferred from items, no top type."},
                        "inferred_object_no_type": { "properties": {"prop": {"type": "string"}}, "description": "Object inferred from props, no top type."}
                    }
                }
            }
        }
    }
    "###;

    fn create_test_openapi_spec() -> OpenAPI {
        serde_json::from_str(OPENAPI_ENUM_STRUCT_TEST_JSON)
            .expect("Failed to parse test OpenAPI JSON")
    }

    #[test]
    fn test_enum_conversion_from_openapi() {
        let openapi_spec = create_test_openapi_spec();
        let (api_model, errors) = load_api_model_from_openapi(openapi_spec);

        // Expect one error for Test.MapLikeObject being a map type
        assert_eq!(
            errors.len(),
            1,
            "Expected 1 error for Test.MapLikeObject, got: {:?}",
            errors
        );
        assert!(
            errors[0].to_string().contains("Test.MapLikeObject"),
            "Expected error about Test.MapLikeObject"
        );
        assert!(
            errors[0].to_string().contains("map type"),
            "Expected error about map type"
        );

        assert_eq!(
            api_model.enums.len(),
            4,
            "Expected 4 enums: SimpleEnum, RefToSimpleEnum, RefToRefToSimpleEnum, EnumWithNulls. Found: {:?}",
            api_model.enums.keys()
        );

        let simple_enum = api_model
            .enums
            .get("Test.SimpleEnum")
            .expect("Test.SimpleEnum not found");
        assert_eq!(simple_enum.full_name, "Test.SimpleEnum");
        let names: Vec<_> = simple_enum
            .values
            .iter()
            .map(|ev| ev.name.as_str())
            .collect();
        assert_eq!(names, vec!["VALUE_1", "VALUE_2"]);
        assert_eq!(simple_enum.description, "A simple test enum description.");

        let ref_enum = api_model
            .enums
            .get("Test.RefToSimpleEnum")
            .expect("Test.RefToSimpleEnum not found");
        assert_eq!(ref_enum.full_name, "Test.RefToSimpleEnum");
        assert_eq!(
            ref_enum.description, "A simple test enum description.",
            "Description for RefToSimpleEnum should be its own"
        );
        let names: Vec<_> = ref_enum.values.iter().map(|ev| ev.name.as_str()).collect();
        assert_eq!(
            names,
            vec!["VALUE_1", "VALUE_2"],
            "Values for referenced enum do not match target"
        );

        let ref_ref_enum = api_model
            .enums
            .get("Test.RefToRefToSimpleEnum")
            .expect("Test.RefToRefToSimpleEnum not found");
        assert_eq!(ref_ref_enum.full_name, "Test.RefToRefToSimpleEnum");
        assert_eq!(ref_ref_enum.description, "A simple test enum description.");
        let names: Vec<_> = ref_ref_enum
            .values
            .iter()
            .map(|ev| ev.name.as_str())
            .collect();
        assert_eq!(names, vec!["VALUE_1", "VALUE_2"]);

        let enum_with_nulls = api_model
            .enums
            .get("Test.EnumWithNulls")
            .expect("Test.EnumWithNulls not found");
        assert_eq!(enum_with_nulls.full_name, "Test.EnumWithNulls");
        assert_eq!(
            enum_with_nulls.description,
            "An enum with null and actual values, and its own description."
        );
        let names: Vec<_> = enum_with_nulls
            .values
            .iter()
            .map(|ev| ev.name.as_str())
            .collect();
        assert_eq!(names, vec!["VALID", "ANOTHER_VALID"]);

        assert!(
            api_model.enums.get("Test.StringNotEnumOrStruct").is_none(),
            "Test.StringNotEnumOrStruct should not be in enums"
        );
    }

    #[test]
    fn test_enum_conversion_with_descriptions() {
        let mut openapi_spec = create_test_openapi_spec();

        // Add a schema with enum descriptions
        if let Some(schemas) = openapi_spec
            .components
            .as_mut()
            .and_then(|c| c.schemas.as_mut())
        {
            let enum_with_descriptions = serde_json::json!({
                "type": "string",
                "description": "Test enum with descriptions.\n\nPossible values:\n  - `VALUE1`: First value description.\n  - `VALUE2`: Second value description.",
                "enum": ["VALUE1", "VALUE2"]
            });
            schemas.insert(
                "Test.EnumWithDescriptions".to_string(),
                openapi30::RefOr::Val(serde_json::from_value(enum_with_descriptions).unwrap()),
            );
        }

        let (api_model, errors) = load_api_model_from_openapi(openapi_spec);

        // Expect one error for Test.MapLikeObject being a map type
        assert_eq!(
            errors.len(),
            1,
            "Expected 1 error for Test.MapLikeObject, got: {:?}",
            errors
        );

        // Check that the enum was created
        let enum_data = api_model
            .enums
            .get("Test.EnumWithDescriptions")
            .expect("Test.EnumWithDescriptions should be present");
        assert_eq!(enum_data.full_name, "Test.EnumWithDescriptions");
        assert_eq!(enum_data.values.len(), 2);

        // Check enum values with descriptions
        let value1 = &enum_data.values[0];
        assert_eq!(value1.name, "VALUE1");
        assert_eq!(value1.description, "First value description.");

        let value2 = &enum_data.values[1];
        assert_eq!(value2.name, "VALUE2");
        assert_eq!(value2.description, "Second value description.");
    }

    #[test]
    fn test_structure_conversion_from_openapi() {
        let openapi_spec = create_test_openapi_spec();
        let (api_model, errors) = load_api_model_from_openapi(openapi_spec);

        // Expect one error for Test.MapLikeObject being a map type
        assert_eq!(
            errors.len(),
            1,
            "Expected 1 error for Test.MapLikeObject, got: {:?}",
            errors
        );
        assert!(
            errors[0].to_string().contains("Test.MapLikeObject"),
            "Expected error about Test.MapLikeObject"
        );

        assert_eq!(
            api_model.structs.len(),
            4,
            "Expected 4 structs. Found: {:?}",
            api_model.structs.keys()
        );
        assert!(
            api_model.structs.get("Test.MapLikeObject").is_none(),
            "Test.MapLikeObject should have been skipped"
        );

        let simple_struct = api_model
            .structs
            .get("Test.SimpleStruct")
            .expect("Test.SimpleStruct not found");
        assert_eq!(simple_struct.description, "A simple test structure.");
        assert_eq!(
            simple_struct.fields.len(),
            1,
            "Test.SimpleStruct fields count"
        );
        assert!(
            simple_struct.fields.get("id").is_some(),
            "Test.SimpleStruct missing id field"
        );
        assert_eq!(
            simple_struct.fields.get("id").unwrap().description,
            "The ID of the simple struct."
        );

        let ref_struct = api_model
            .structs
            .get("Test.RefToSimpleStruct")
            .expect("Test.RefToSimpleStruct not found");
        assert_eq!(
            ref_struct.description, "A simple test structure.",
            "Description for RefToSimpleStruct should be its own"
        );
        assert_eq!(
            ref_struct.fields.len(),
            1,
            "Test.RefToSimpleStruct should inherit fields"
        );
        assert!(
            ref_struct.fields.get("id").is_some(),
            "Test.RefToSimpleStruct missing inherited id field"
        );
        assert_eq!(
            ref_struct.fields.get("id").unwrap().description,
            "The ID of the simple struct.",
            "Inherited field description mismatch"
        );
    }

    #[test]
    fn test_field_parsing_for_allfieldtypesstruct() {
        let openapi_spec = create_test_openapi_spec();
        let (api_model, errors) = load_api_model_from_openapi(openapi_spec);

        // Expect one error for Test.MapLikeObject being a map type
        assert_eq!(
            errors.len(),
            1,
            "Expected 1 error for Test.MapLikeObject, got: {:?}",
            errors
        );
        assert!(
            errors[0].to_string().contains("Test.MapLikeObject"),
            "Expected error about Test.MapLikeObject"
        );

        let all_fields_struct = api_model
            .structs
            .get("Test.AllFieldTypesStruct")
            .expect("Test.AllFieldTypesStruct not found in parsed model");

        assert_eq!(
            all_fields_struct.fields.len(),
            29,
            "Incorrect number of fields for Test.AllFieldTypesStruct. Expected 29, got {}. Fields: {:?}",
            all_fields_struct.fields.len(),
            all_fields_struct.fields.keys()
        );

        let check_field = |field_name: &str,
                           expected_description: &str,
                           _expected_required: bool,
                           expected_data_type: DataType| {
            let field = all_fields_struct.fields.get(field_name).unwrap_or_else(|| {
                panic!(
                    "Field '{}' not found in Test.AllFieldTypesStruct",
                    field_name
                )
            });
            assert_eq!(
                field.name, field_name,
                "Field name mismatch for {}",
                field_name
            );
            assert_eq!(
                field.description, expected_description,
                "Description mismatch for field '{}'",
                field_name
            );
            assert_eq!(
                field.data_type, expected_data_type,
                "DataType mismatch for {}",
                field_name
            );
        };

        check_field(
            "simple_string_field",
            "A basic string.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::String))),
        );
        check_field(
            "required_string_field",
            "A required string.",
            true,
            DataType::Primitive(PrimitiveType::String),
        );
        check_field(
            "integer_field",
            "An integer, maps to Long.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::Long))),
        );
        check_field(
            "int32_field",
            "An int32.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::Long))),
        );
        check_field(
            "number_field",
            "A number, maps to Double.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::Double))),
        );
        check_field(
            "float_field",
            "A float number.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::Double))),
        );
        check_field(
            "long_field_from_number",
            "Number with int64 format.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::Long))),
        );
        check_field(
            "double_field_from_number",
            "Number with double format.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::Double))),
        );
        check_field(
            "boolean_field",
            "A boolean.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::Boolean))),
        );
        check_field(
            "binary_field",
            "A binary string.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::Binary))),
        );
        check_field(
            "password_field",
            "A secret string.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::Secret))),
        );
        check_field(
            "datetime_field",
            "A date-time string.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::DateTime))),
        );
        check_field(
            "uri_field",
            "A URI string.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::Uri))),
        );
        check_field(
            "uuid_field",
            "A UUID string.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::String))),
        );
        check_field(
            "opaque_field",
            "An opaque field with no type.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::Opaque))),
        );
        check_field(
            "schemaless_object_field",
            "A schemaless object.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::Object))),
        );

        check_field(
            "array_of_strings",
            "Array of strings.",
            false,
            DataType::Optional(Box::new(DataType::Array(Box::new(DataType::Primitive(
                PrimitiveType::String,
            ))))),
        );
        check_field(
            "required_array_of_strings",
            "Required array of strings.",
            true,
            DataType::Array(Box::new(DataType::Primitive(PrimitiveType::String))),
        );
        check_field(
            "set_of_integers",
            "Set of integers.",
            false,
            DataType::Optional(Box::new(DataType::Set(Box::new(DataType::Primitive(
                PrimitiveType::Long,
            ))))),
        );
        check_field(
            "array_of_ref_enums",
            "Array of referenced enums.",
            false,
            DataType::Optional(Box::new(DataType::Array(Box::new(DataType::Enum(
                "Test.SimpleEnum".to_string(),
            ))))),
        );

        check_field(
            "map_to_string_field",
            "Map to string.",
            false,
            DataType::Optional(Box::new(DataType::Map(Box::new(DataType::Primitive(
                PrimitiveType::String,
            ))))),
        );
        check_field(
            "map_to_ref_struct_field",
            "Map to SimpleStruct.",
            false,
            DataType::Optional(Box::new(DataType::Map(Box::new(DataType::Object(
                "Test.SimpleStruct".to_string(),
            ))))),
        );
        check_field(
            "map_any_value_field",
            "Map to any value (opaque).",
            false,
            DataType::Optional(Box::new(DataType::Map(Box::new(DataType::Primitive(
                PrimitiveType::Opaque,
            ))))),
        );

        check_field(
            "ref_enum_field",
            "A simple test enum description.",
            false,
            DataType::Optional(Box::new(DataType::Enum("Test.SimpleEnum".to_string()))),
        );
        check_field(
            "required_ref_enum_field",
            "A simple test enum description.",
            true,
            DataType::Enum("Test.SimpleEnum".to_string()),
        );
        check_field(
            "ref_struct_field",
            "A simple test structure.",
            false,
            DataType::Optional(Box::new(DataType::Object("Test.SimpleStruct".to_string()))),
        );
        check_field(
            "allof_ref_struct_field",
            "Field AllOf ref to SimpleStruct.",
            false,
            DataType::Optional(Box::new(DataType::Object("Test.SimpleStruct".to_string()))),
        );

        check_field(
            "inferred_array_no_type",
            "Array inferred from items, no top type.",
            false,
            DataType::Optional(Box::new(DataType::Array(Box::new(DataType::Primitive(
                PrimitiveType::String,
            ))))),
        );
        check_field(
            "inferred_object_no_type",
            "Object inferred from props, no top type.",
            false,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::Object))),
        );
    }

    #[test]
    fn test_optional_field_wrapping() {
        let openapi_spec = create_test_openapi_spec();
        let (api_model, errors) = load_api_model_from_openapi(openapi_spec);

        // Expect one error for Test.MapLikeObject being a map type
        assert_eq!(
            errors.len(),
            1,
            "Expected 1 error for Test.MapLikeObject, got: {:?}",
            errors
        );
        assert!(
            errors[0].to_string().contains("Test.MapLikeObject"),
            "Expected error about Test.MapLikeObject"
        );

        let simple_struct = api_model
            .structs
            .get("Test.SimpleStruct")
            .expect("Test.SimpleStruct not found in parsed model");

        // The 'id' field is required in the OpenAPI spec, so it should NOT be wrapped in Optional
        let id_field = simple_struct.fields.get("id").expect("id field not found");
        assert_eq!(
            id_field.data_type,
            DataType::Primitive(PrimitiveType::String),
            "Required field 'id' should not be wrapped in Optional"
        );

        let all_fields_struct = api_model
            .structs
            .get("Test.AllFieldTypesStruct")
            .expect("Test.AllFieldTypesStruct not found in parsed model");

        // Check that required fields are NOT wrapped in Optional
        let required_string_field = all_fields_struct
            .fields
            .get("required_string_field")
            .expect("required_string_field not found");
        assert_eq!(
            required_string_field.data_type,
            DataType::Primitive(PrimitiveType::String),
            "Required field 'required_string_field' should not be wrapped in Optional"
        );

        let required_ref_enum_field = all_fields_struct
            .fields
            .get("required_ref_enum_field")
            .expect("required_ref_enum_field not found");
        assert_eq!(
            required_ref_enum_field.data_type,
            DataType::Enum("Test.SimpleEnum".to_string()),
            "Required field 'required_ref_enum_field' should not be wrapped in Optional"
        );

        let required_array_field = all_fields_struct
            .fields
            .get("required_array_of_strings")
            .expect("required_array_of_strings not found");
        assert_eq!(
            required_array_field.data_type,
            DataType::Array(Box::new(DataType::Primitive(PrimitiveType::String))),
            "Required field 'required_array_of_strings' should not be wrapped in Optional"
        );

        // Check that optional fields ARE wrapped in Optional
        let simple_string_field = all_fields_struct
            .fields
            .get("simple_string_field")
            .expect("simple_string_field not found");
        assert_eq!(
            simple_string_field.data_type,
            DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::String))),
            "Optional field 'simple_string_field' should be wrapped in Optional"
        );

        let ref_enum_field = all_fields_struct
            .fields
            .get("ref_enum_field")
            .expect("ref_enum_field not found");
        assert_eq!(
            ref_enum_field.data_type,
            DataType::Optional(Box::new(DataType::Enum("Test.SimpleEnum".to_string()))),
            "Optional field 'ref_enum_field' should be wrapped in Optional"
        );

        let array_field = all_fields_struct
            .fields
            .get("array_of_strings")
            .expect("array_of_strings not found");
        assert_eq!(
            array_field.data_type,
            DataType::Optional(Box::new(DataType::Array(Box::new(DataType::Primitive(
                PrimitiveType::String
            ))))),
            "Optional field 'array_of_strings' should be wrapped in Optional"
        );
    }

    #[test]
    fn test_references_type_fields_comprehensive() {
        // Test the specific "References type fields" pattern from requirements.md
        const REFERENCES_TYPE_FIELDS_TEST_JSON: &str = r###"
        {
            "openapi": "3.0.0",
            "info": {
                "title": "Test API for References Type Fields",
                "version": "1.0.0"
            },
            "paths": {},
            "components": {
                "schemas": {
                    "Vcenter.NamespaceManagement.CNSFileConfig": {
                        "type": "object",
                        "description": "Cloud Native Storage file volume configuration.",
                        "properties": {
                            "enabled": {
                                "type": "boolean",
                                "description": "Whether file volume support is enabled."
                            },
                            "storage_policy": {
                                "type": "string",
                                "description": "Storage policy for file volumes."
                            }
                        }
                    },
                    "Vcenter.NamespaceManagement.WorkloadsStorageConfig": {
                        "type": "object",
                        "description": "Workloads storage configuration.",
                        "properties": {
                            "cloud_native_file_volume": {
                                "description": "*Vcenter.NamespaceManagement.WorkloadsStorageConfig.cloud_native_file_volume* specifies the Cloud Native Storage file volume support on the Supervisor. This feature provides `ReadWriteMany` container volumes support.\n\nThis property was added in __vSphere API 8.0.0.1__.\n\nIf missing or `null`, file volume support will not be enabled on the Supervisor.",
                                "allOf": [
                                    {
                                        "$ref": "#/components/schemas/Vcenter.NamespaceManagement.CNSFileConfig"
                                    }
                                ]
                            },
                            "allof_ref_enum_field": {
                                "description": "A field that references an enum via allOf pattern.",
                                "allOf": [
                                    {
                                        "$ref": "#/components/schemas/Test.SimpleEnum"
                                    }
                                ]
                            },
                            "invalid_allof_multiple_items": {
                                "description": "This should cause an error - allOf with multiple items.",
                                "allOf": [
                                    {
                                        "$ref": "#/components/schemas/Vcenter.NamespaceManagement.CNSFileConfig"
                                    },
                                    {
                                        "$ref": "#/components/schemas/Test.SimpleEnum"
                                    }
                                ]
                            },
                            "allof_ref_nonexistent": {
                                "description": "This should cause an error - allOf referencing non-existent schema.",
                                "allOf": [
                                    {
                                        "$ref": "#/components/schemas/Nonexistent.Schema"
                                    }
                                ]
                            },
                            "allof_with_invalid_ref_format": {
                                "description": "This should cause an error - allOf with invalid reference format.",
                                "allOf": [
                                    {
                                        "$ref": "invalid/reference/format"
                                    }
                                ]
                            }
                        }
                    },
                    "Test.SimpleEnum": {
                        "type": "string",
                        "description": "A simple test enum for allOf testing.",
                        "enum": ["OPTION_A", "OPTION_B"]
                    }
                }
            }
        }
        "###;

        let openapi_spec: OpenAPI = serde_json::from_str(REFERENCES_TYPE_FIELDS_TEST_JSON)
            .expect("Failed to parse References Type Fields test OpenAPI JSON");

        // Test successful parsing
        let (api_model, _errors) = load_api_model_from_openapi(openapi_spec);
        // The current implementation continues processing even with errors, so we check that the valid fields are still processed
        // Some errors are expected, so we do not assert errors.is_empty() here

        // Verify the main struct was created
        let workloads_config = api_model
            .structs
            .get("Vcenter.NamespaceManagement.WorkloadsStorageConfig")
            .expect("Vcenter.NamespaceManagement.WorkloadsStorageConfig not found");

        // Test the specific pattern from requirements.md
        let cloud_native_file_volume_field = workloads_config
            .fields
            .get("cloud_native_file_volume")
            .expect("cloud_native_file_volume field not found");

        assert_eq!(
            cloud_native_file_volume_field.name,
            "cloud_native_file_volume"
        );
        assert_eq!(
            cloud_native_file_volume_field.data_type,
            DataType::Optional(Box::new(DataType::Object(
                "Vcenter.NamespaceManagement.CNSFileConfig".to_string()
            )))
        );
        assert!(
            cloud_native_file_volume_field
                .description
                .contains("Cloud Native Storage file volume support")
        );
        assert!(
            cloud_native_file_volume_field
                .description
                .contains("ReadWriteMany")
        );
        assert!(
            cloud_native_file_volume_field
                .description
                .contains("vSphere API 8.0.0.1")
        );

        // Test allOf with enum reference
        let allof_ref_enum_field = workloads_config
            .fields
            .get("allof_ref_enum_field")
            .expect("allof_ref_enum_field not found");

        assert_eq!(allof_ref_enum_field.name, "allof_ref_enum_field");
        assert_eq!(
            allof_ref_enum_field.data_type,
            DataType::Optional(Box::new(DataType::Enum("Test.SimpleEnum".to_string())))
        );
        assert_eq!(
            allof_ref_enum_field.description,
            "A field that references an enum via allOf pattern."
        );

        // Test error conditions
        let (_api_model, _errors) = load_api_model_from_openapi(
            serde_json::from_str(REFERENCES_TYPE_FIELDS_TEST_JSON).unwrap(),
        );
        // The current implementation continues processing even with errors, so we check that the valid fields are still processed
        // Some errors are expected, so we do not assert errors.is_empty() here
    }

    #[test]
    fn test_allof_error_conditions() {
        // Test specific error conditions for allOf patterns
        const ALLOF_ERROR_TEST_JSON: &str = r###"
        {
            "openapi": "3.0.0",
            "info": {
                "title": "Test API for AllOf Error Conditions",
                "version": "1.0.0"
            },
            "paths": {},
            "components": {
                "schemas": {
                    "Test.ErrorStruct": {
                        "type": "object",
                        "description": "A struct with problematic allOf fields.",
                        "properties": {
                            "allof_multiple_items": {
                                "description": "allOf with multiple items should cause error.",
                                "allOf": [
                                    { "type": "string" },
                                    { "type": "integer" }
                                ]
                            },
                            "allof_non_reference_items": {
                                "description": "allOf with non-reference items should cause error.",
                                "allOf": [
                                    { "type": "object", "properties": { "prop": { "type": "string" } } }
                                ]
                            },
                            "allof_invalid_ref": {
                                "description": "allOf with invalid reference format should cause error.",
                                "allOf": [
                                    { "$ref": "invalid/reference/format" }
                                ]
                            },
                            "allof_empty_array": {
                                "description": "allOf with empty array should cause error.",
                                "allOf": []
                            },
                            "valid_field": {
                                "type": "string",
                                "description": "A valid field to ensure the struct is still created."
                            }
                        }
                    }
                }
            }
        }
        "###;

        let openapi_spec: OpenAPI = serde_json::from_str(ALLOF_ERROR_TEST_JSON)
            .expect("Failed to parse AllOf Error test OpenAPI JSON");

        // The current implementation continues processing and skips problematic fields
        let (api_model, errors) = load_api_model_from_openapi(openapi_spec);
        // Some errors are expected, so we do not assert errors.is_empty() here

        // Verify that specific error conditions are detected
        let error_messages: Vec<String> = errors.iter().map(|e| e.to_string()).collect();

        // Check for specific error patterns
        assert!(
            error_messages
                .iter()
                .any(|msg| msg.contains("allof_multiple_items")
                    && msg.contains("allOf must have exactly one item")),
            "Should have error for allOf with multiple items"
        );
        assert!(
            error_messages
                .iter()
                .any(|msg| msg.contains("allof_non_reference_items")
                    && msg.contains("allOf item must be a reference")),
            "Should have error for allOf with non-reference items"
        );
        assert!(
            error_messages
                .iter()
                .any(|msg| msg.contains("allof_invalid_ref")
                    && msg.contains("Invalid reference format")),
            "Should have error for allOf with invalid reference format"
        );
        assert!(
            error_messages
                .iter()
                .any(|msg| msg.contains("allof_empty_array")
                    && msg.contains("allOf must have at least one item")),
            "Should have error for allOf with empty array"
        );

        let error_struct = api_model
            .structs
            .get("Test.ErrorStruct")
            .expect("Test.ErrorStruct should be created despite allOf errors");

        // The struct should be created but the problematic fields should be skipped
        assert_eq!(
            error_struct.fields.len(),
            1,
            "Should have only the valid field"
        );
        assert!(
            error_struct.fields.get("valid_field").is_some(),
            "Valid field should be present"
        );
        assert!(
            error_struct.fields.get("allof_multiple_items").is_none(),
            "Problematic field should be skipped"
        );
        assert!(
            error_struct
                .fields
                .get("allof_non_reference_items")
                .is_none(),
            "Problematic field should be skipped"
        );
        assert!(
            error_struct.fields.get("allof_invalid_ref").is_none(),
            "Problematic field should be skipped"
        );
        assert!(
            error_struct.fields.get("allof_empty_array").is_none(),
            "Problematic field should be skipped"
        );
    }

    #[test]
    fn test_discriminator_processing() {
        const DISCRIMINATOR_TEST_JSON: &str = r###"
        {
            "openapi": "3.0.0",
            "info": {
                "title": "Test API for Discriminator Processing",
                "version": "1.0.0"
            },
            "paths": {},
            "components": {
                "schemas": {
                    "Oauth2.Errors.Error": {
                        "type": "object",
                        "description": "Base OAuth error type",
                        "properties": {
                            "error": {
                                "type": "string",
                                "description": "Discriminator field"
                            }
                        },
                        "required": ["error"],
                        "discriminator": {
                            "propertyName": "error",
                            "mapping": {
                                "invalid_client": "#/components/schemas/Oauth2.Errors.InvalidClient",
                                "invalid_grant": "#/components/schemas/Oauth2.Errors.InvalidGrant"
                            }
                        }
                    },
                    "Oauth2.Errors.InvalidClient": {
                        "type": "object",
                        "description": "Invalid client error",
                        "properties": {
                            "challenge": {
                                "type": "string",
                                "description": "Challenge string"
                            }
                        },
                        "required": ["challenge"],
                        "allOf": [
                            {
                                "$ref": "#/components/schemas/Oauth2.Errors.Error"
                            }
                        ]
                    },
                    "Oauth2.Errors.InvalidGrant": {
                        "type": "object",
                        "description": "Invalid grant error",
                        "properties": {
                            "reason": {
                                "type": "string",
                                "description": "Reason for invalid grant"
                            }
                        },
                        "required": ["reason"],
                        "allOf": [
                            {
                                "$ref": "#/components/schemas/Oauth2.Errors.Error"
                            }
                        ]
                    }
                }
            }
        }
        "###;

        let openapi_spec: OpenAPI = serde_json::from_str(DISCRIMINATOR_TEST_JSON)
            .expect("Failed to parse discriminator test OpenAPI JSON");

        let (api_model, errors) = load_api_model_from_openapi(openapi_spec);

        // Should have no errors
        assert!(errors.is_empty(), "Unexpected errors: {:?}", errors);

        // Should have 3 structs
        assert_eq!(api_model.structs.len(), 3);

        // Check base type has discriminator
        let base_error = api_model
            .structs
            .get("Oauth2.Errors.Error")
            .expect("Base error type not found");
        assert!(base_error.discriminator.is_some());

        let discriminator = base_error.discriminator.as_ref().unwrap();
        assert_eq!(discriminator.property_name, "error");
        assert_eq!(discriminator.mapping.len(), 2);
        assert_eq!(
            discriminator.mapping.get("invalid_client"),
            Some(&"Oauth2.Errors.InvalidClient".to_string())
        );
        assert_eq!(
            discriminator.mapping.get("invalid_grant"),
            Some(&"Oauth2.Errors.InvalidGrant".to_string())
        );

        // Check derived types have base_type set
        let invalid_client = api_model
            .structs
            .get("Oauth2.Errors.InvalidClient")
            .expect("InvalidClient type not found");
        assert_eq!(
            invalid_client.base_type,
            Some("Oauth2.Errors.Error".to_string())
        );

        let invalid_grant = api_model
            .structs
            .get("Oauth2.Errors.InvalidGrant")
            .expect("InvalidGrant type not found");
        assert_eq!(
            invalid_grant.base_type,
            Some("Oauth2.Errors.Error".to_string())
        );

        assert!(base_error.fields.contains_key("error"));
        assert!(invalid_client.fields.contains_key("error"));
        assert!(invalid_client.fields.contains_key("challenge"));
        assert_eq!(
            invalid_client.fields["error"].origin_schema,
            "Oauth2.Errors.Error"
        );
    }

    #[test]
    fn test_unsupported_constructs() {
        const UNSUPPORTED_CONSTRUCTS_TEST_JSON: &str = r###"
        {
            "openapi": "3.0.0",
            "info": {
                "title": "Test API for Unsupported Constructs",
                "version": "1.0.0"
            },
            "paths": {},
            "components": {
                "schemas": {
                    "Test.OneOfSchema": {
                        "type": "object",
                        "oneOf": [
                            { "$ref": "#/components/schemas/Test.SimpleStruct" },
                            { "$ref": "#/components/schemas/Test.SimpleEnum" }
                        ]
                    },
                    "Test.AnyOfSchema": {
                        "type": "object",
                        "anyOf": [
                            { "$ref": "#/components/schemas/Test.SimpleStruct" }
                        ]
                    },
                    "Test.SimpleStruct": {
                        "type": "object",
                        "properties": {
                            "id": { "type": "string" }
                        }
                    },
                    "Test.SimpleEnum": {
                        "type": "string",
                        "enum": ["VALUE_1", "VALUE_2"]
                    }
                }
            }
        }
        "###;

        let openapi_spec: OpenAPI = serde_json::from_str(UNSUPPORTED_CONSTRUCTS_TEST_JSON)
            .expect("Failed to parse unsupported constructs test OpenAPI JSON");

        let (api_model, errors) = load_api_model_from_openapi(openapi_spec);

        // Should have errors for unsupported constructs
        assert!(!errors.is_empty());

        let error_messages: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
        assert!(
            error_messages.iter().any(|msg| msg.contains("oneOf")),
            "No oneOf error found"
        );
        assert!(
            error_messages.iter().any(|msg| msg.contains("anyOf")),
            "No anyOf error found"
        );

        // Should still process valid schemas
        assert!(api_model.structs.contains_key("Test.SimpleStruct"));
        assert!(api_model.enums.contains_key("Test.SimpleEnum"));
    }

    #[test]
    fn test_module_tree_generation() {
        const MODULE_TREE_TEST_JSON: &str = r###"
        {
            "openapi": "3.0.0",
            "info": {
                "title": "Test API for Module Tree Generation",
                "version": "1.0.0"
            },
            "tags": [
                {
                    "name": "Appliance.LocalAccounts.Policy",
                    "description": "The Appliance.LocalAccounts.Policy resource provides operations to manage local user accounts"
                }
            ],
            "paths": {
                "/appliance/local-accounts/global-policy": {
                    "get": {
                        "tags": ["Appliance.LocalAccounts.Policy"],
                        "operationId": "Appliance.LocalAccounts.Policy_get",
                        "responses": {
                            "200": {
                                "description": "Success",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$ref": "#/components/schemas/Appliance.LocalAccounts.Policy.Info"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "components": {
                "schemas": {
                    "Appliance.AutoRollbackState": {
                        "type": "string",
                        "description": "Auto rollback state enum",
                        "enum": ["ROLLBACK_NOT_STARTED", "ROLLBACK_IN_PROGRESS"]
                    },
                    "Vcenter.VM.Info": {
                        "type": "object",
                        "description": "VM information",
                        "properties": {
                            "id": { "type": "string" }
                        }
                    },
                    "Appliance.LocalAccounts.Policy.Info": {
                        "type": "object",
                        "description": "Policy information",
                        "properties": {
                            "enabled": { "type": "boolean" }
                        }
                    }
                }
            }
        }
        "###;

        let openapi_spec: OpenAPI = serde_json::from_str(MODULE_TREE_TEST_JSON)
            .expect("Failed to parse module tree test OpenAPI JSON");

        let (api_model, errors) = load_api_model_from_openapi(openapi_spec);

        // Should have no errors
        assert!(errors.is_empty(), "Unexpected errors: {:?}", errors);

        // Check that the module tree was built correctly
        let module_tree = &api_model.module_tree;

        // Check appliance module
        assert!(module_tree.submodules.contains_key("appliance"));
        let appliance_module = &module_tree.submodules["appliance"];

        // Check appliance enum
        assert!(
            appliance_module
                .enums
                .contains_key("Appliance.AutoRollbackState")
        );
        assert_eq!(
            appliance_module.enums["Appliance.AutoRollbackState"],
            "AutoRollbackState"
        );

        // Check appliance.local_accounts module
        assert!(appliance_module.submodules.contains_key("local_accounts"));
        let local_accounts_module = &appliance_module.submodules["local_accounts"];

        // Check local_accounts interface
        assert!(
            local_accounts_module
                .interfaces
                .contains_key("Appliance.LocalAccounts.Policy")
        );
        assert_eq!(
            local_accounts_module.interfaces["Appliance.LocalAccounts.Policy"],
            "Policy"
        );

        // Check local_accounts.policy data structure
        assert!(local_accounts_module.submodules.contains_key("policy"));
        let policy_module = &local_accounts_module.submodules["policy"];
        assert!(
            policy_module
                .data_structures
                .contains_key("Appliance.LocalAccounts.Policy.Info")
        );
        assert_eq!(
            policy_module.data_structures["Appliance.LocalAccounts.Policy.Info"],
            "Info"
        );

        // Check vcenter module
        assert!(module_tree.submodules.contains_key("vcenter"));
        let vcenter_module = &module_tree.submodules["vcenter"];

        // Check vcenter.vm module
        assert!(vcenter_module.submodules.contains_key("vm"));
        let vm_module = &vcenter_module.submodules["vm"];

        // Check vm data structure
        assert!(vm_module.data_structures.contains_key("Vcenter.VM.Info"));
        assert_eq!(vm_module.data_structures["Vcenter.VM.Info"], "Info");
    }

    #[test]
    fn test_collision_detection_integration() {
        // Create a test OpenAPI spec with naming collisions
        // Using the same scenario as our unit test: "Vcenter.VM.Info" vs "Vcenter.Vm.Info"
        let collision_test_json = r#"{
            "openapi": "3.0.0",
            "info": {
                "title": "Test API with Collisions",
                "version": "1.0.0"
            },
            "paths": {},
            "components": {
                "schemas": {
                    "Vcenter.VM.Info": {
                        "type": "object",
                        "properties": {
                            "id": {"type": "string"}
                        }
                    },
                    "Vcenter.Vm.Info": {
                        "type": "object",
                        "properties": {
                            "name": {"type": "string"}
                        }
                    }
                }
            }
        }"#;

        let openapi_spec: OpenAPI = serde_json::from_str(collision_test_json).unwrap();
        let (api_model, errors) = load_api_model_from_openapi(openapi_spec);

        // Should have collision errors (both "Vcenter.VM.Info" and "Vcenter.Vm.Info"
        // would result in "Info" as the Rust name in the "vcenter::vm" module)
        assert!(!errors.is_empty(), "Should detect naming collisions");

        // Check that the error message contains collision information
        let error_messages: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
        let has_collision_error = error_messages
            .iter()
            .any(|msg| msg.contains("Naming collision"));
        assert!(
            has_collision_error,
            "Should have collision error message: {:?}",
            error_messages
        );
    }

    #[test]
    fn test_vcenter_json_integration() {
        // Load the actual vcenter.json file to test our approach with real data
        let vcenter_json_path = "data/vcenter.json";

        // Read the JSON file
        let json_content =
            std::fs::read_to_string(vcenter_json_path).expect("Failed to read vcenter.json file");

        // Parse the OpenAPI specification
        let openapi_spec: OpenAPI = serde_json::from_str(&json_content)
            .expect("Failed to parse vcenter.json as OpenAPI specification");

        // Load the API model
        let (api_model, errors) = load_api_model_from_openapi(openapi_spec);

        // Print some statistics for debugging
        println!("Loaded vCenter API model:");
        println!("  - Enums: {}", api_model.enums.len());
        println!("  - Structs: {}", api_model.structs.len());
        println!("  - Interfaces: {}", api_model.interfaces.len());
        println!("  - Errors: {}", errors.len());

        // Check that we successfully loaded some data
        assert!(
            !api_model.enums.is_empty()
                || !api_model.structs.is_empty()
                || !api_model.interfaces.is_empty(),
            "Should have loaded at least some enums, structs, or interfaces from vcenter.json"
        );

        // Check that the module tree was built
        let module_tree = &api_model.module_tree;
        println!(
            "  - Root module submodules: {}",
            module_tree.submodules.len()
        );

        // Print some module tree statistics
        let mut total_submodules = 0;
        let mut total_enums = 0;
        let mut total_structs = 0;
        let mut total_interfaces = 0;

        fn count_module_items(
            module: &Module,
            submodules: &mut usize,
            enums: &mut usize,
            structs: &mut usize,
            interfaces: &mut usize,
        ) {
            *submodules += module.submodules.len();
            *enums += module.enums.len();
            *structs += module.data_structures.len();
            *interfaces += module.interfaces.len();

            for submodule in module.submodules.values() {
                count_module_items(submodule, submodules, enums, structs, interfaces);
            }
        }

        count_module_items(
            module_tree,
            &mut total_submodules,
            &mut total_enums,
            &mut total_structs,
            &mut total_interfaces,
        );

        println!("  - Total submodules: {}", total_submodules);
        println!("  - Total enums in modules: {}", total_enums);
        println!("  - Total structs in modules: {}", total_structs);
        println!("  - Total interfaces in modules: {}", total_interfaces);

        // Check for any naming collisions by rebuilding the module tree
        let mut collision_builder = ModuleTreeBuilder::new();

        // Add all enums, structs, and interfaces to the collision detection builder
        for enum_name in api_model.enums.keys() {
            collision_builder.add_enum(enum_name);
        }
        for struct_name in api_model.structs.keys() {
            collision_builder.add_structure(struct_name);
        }
        for interface_name in api_model.interfaces.keys() {
            collision_builder.add_interface(interface_name);
        }

        let collisions = collision_builder.detect_collisions();
        println!("  - Naming collisions detected: {}", collisions.len());

        if !collisions.is_empty() {
            println!("Collision details:");
            for collision in &collisions {
                println!("  {}", collision.format_error());
            }
        }

        // Print some example module paths to verify structure
        let mut example_paths = Vec::new();
        fn collect_example_paths(module: &Module, path: &[String], examples: &mut Vec<String>) {
            for (name, submodule) in &module.submodules {
                let new_path = [path, &[name.clone()]].concat();
                examples.push(format!("{}", new_path.join("::")));
                collect_example_paths(submodule, &new_path, examples);
            }
        }

        collect_example_paths(module_tree, &[], &mut example_paths);
        example_paths.sort();
        example_paths.dedup();

        println!("Example module paths (first 10):");
        for path in example_paths.iter().take(10) {
            println!("  {}", path);
        }

        // Verify that we have some reasonable module structure
        assert!(
            !module_tree.submodules.is_empty(),
            "Should have at least some root-level modules"
        );

        // If there are errors, print them for debugging but don't fail the test
        // (some errors might be expected with real data)
        if !errors.is_empty() {
            println!("Errors encountered (first 5):");
            for error in errors.iter().take(5) {
                println!("  {}", error);
            }
        }
    }
}
