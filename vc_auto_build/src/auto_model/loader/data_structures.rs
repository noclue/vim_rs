use anyhow;
use indexmap::IndexMap;
use openapi30::{RefOr, SchemaType};
use std::collections::HashSet;

use super::super::model::{DataType, DiscriminatorInfo, Enum, EnumValue, Field, Structure};
use super::enum_docs::parse_enum_descriptions;
use super::type_conversion::{map_schema_to_datatype, resolve_schema_ref};

/// Converts an OpenAPI schema to an Enum if it represents an enumeration
pub fn to_enum(
    schema_key: &str,
    ref_or_schema_item: &RefOr<openapi30::Schema>,
    schemas_map: &IndexMap<String, RefOr<openapi30::Schema>>,
) -> Result<Option<Enum>, anyhow::Error> {
    let schema_resolved = resolve_schema_ref(ref_or_schema_item, schemas_map, schema_key)?;

    if !matches!(&schema_resolved.schema_type, Some(SchemaType::String)) {
        return Ok(None);
    }

    let enum_options = schema_resolved.enumeration.as_ref().ok_or_else(|| {
        anyhow::anyhow!(
            "Schema '{}' has type 'string' but no enumeration values",
            schema_key
        )
    })?;

    let values: Vec<String> = enum_options
        .iter()
        .filter_map(|opt_val| match opt_val {
            serde_json::Value::String(s) => Some(s.clone()),
            _ => None,
        })
        .collect();

    if values.is_empty() {
        return Err(anyhow::anyhow!(
            "Schema '{}' has enumeration but no valid string values",
            schema_key
        ));
    }

    let description = schema_resolved.description.clone().unwrap_or_default();

    // Parse enum value descriptions from the description field
    let value_descriptions = parse_enum_descriptions(&description);

    let enum_values: Vec<EnumValue> = values
        .iter()
        .map(|s| {
            let value_description = value_descriptions
                .get(s.as_str())
                .cloned()
                .unwrap_or_default();
            EnumValue {
                name: s.clone(),
                description: value_description,
            }
        })
        .collect();

    Ok(Some(Enum {
        full_name: schema_key.to_string(),
        description,
        values: enum_values,
    }))
}

/// Converts an OpenAPI schema to a Structure if it represents an object
pub fn to_structure(
    schema_key: &str,
    ref_or_schema_item: &RefOr<openapi30::Schema>,
    schemas_map: &IndexMap<String, RefOr<openapi30::Schema>>,
) -> (Option<Structure>, Vec<anyhow::Error>) {
    let mut errors = Vec::new();

    let schema_resolved = match resolve_schema_ref(ref_or_schema_item, schemas_map, schema_key) {
        Ok(s) => s,
        Err(e) => {
            errors.push(anyhow::anyhow!(
                "Failed to resolve schema '{}': {}",
                schema_key,
                e
            ));
            return (None, errors);
        }
    };

    if !matches!(&schema_resolved.schema_type, Some(SchemaType::Object)) {
        return (None, errors);
    }

    let is_pure_map = schema_resolved.additional_properties.is_some()
        && schema_resolved
            .properties
            .as_ref()
            .map_or(true, |p| p.is_empty())
        && schema_resolved.all_of.is_none();

    if is_pure_map {
        errors.push(anyhow::anyhow!("Schema '{}' appears to be a map type, not a structure to be generated as a top-level struct", schema_key));
        return (None, errors);
    }

    let description = schema_resolved.description.clone().unwrap_or_default();
    let mut struct_model = Structure {
        full_name: schema_key.to_string(),
        description,
        fields: IndexMap::new(),
        base_type: None,
        discriminator: None,
    };

    // Process discriminator if present
    if let Some(discriminator) = &schema_resolved.discriminator {
        let mapping = discriminator
            .mapping
            .as_ref()
            .map(|m| {
                m.iter()
                    .map(|(k, v)| {
                        let type_name = v
                            .strip_prefix("#/components/schemas/")
                            .unwrap_or(v)
                            .to_string();
                        (k.clone(), type_name)
                    })
                    .collect()
            })
            .unwrap_or_default();

        struct_model.discriminator = Some(DiscriminatorInfo {
            property_name: discriminator.property_name.clone(),
            mapping,
        });
    }

    // Process allOf to set base_type if this is a derived type
    if let Some(all_of_items) = &schema_resolved.all_of {
        if all_of_items.len() == 1 {
            if let Some(RefOr::Ref { reference, .. }) = all_of_items.get(0) {
                let base_type_name = reference
                    .strip_prefix("#/components/schemas/")
                    .unwrap_or(reference)
                    .to_string();
                struct_model.base_type = Some(base_type_name);
            }
        } else {
            errors.push(anyhow::anyhow!(
                "Schema '{}' has multiple allOf items, not supported",
                schema_key
            ));
        }
    }

    add_fields(
        schema_key,
        schema_resolved,
        &mut struct_model,
        &mut errors,
        schemas_map,
    );

    (Some(struct_model), errors)
}

fn add_fields(
    schema_key: &str,
    schema_resolved: &openapi30::Schema,
    struct_model: &mut Structure,
    errors: &mut Vec<anyhow::Error>,
    schemas_map: &IndexMap<String, RefOr<openapi30::Schema>>,
) {
    let (fields, field_errors) = fields_from_schema(schema_key, schema_resolved, schemas_map);
    errors.extend(field_errors);
    struct_model.fields.extend(fields);
}

/// Build fields from an object schema. Used for named structs and inline request bodies.
pub fn fields_from_schema(
    schema_key: &str,
    schema_resolved: &openapi30::Schema,
    schemas_map: &IndexMap<String, RefOr<openapi30::Schema>>,
) -> (IndexMap<String, Field>, Vec<anyhow::Error>) {
    let mut fields = IndexMap::new();
    let mut errors = Vec::new();
    let Some(properties_map) = &schema_resolved.properties else {
        return (fields, errors);
    };
    let required_fields: HashSet<String> =
        schema_resolved.required.iter().flatten().cloned().collect();
    for (prop_name, original_prop_ref_or_schema) in properties_map {
        let field_context_path = format!("{}.{}", schema_key, prop_name);

        let prop_schema_resolved = match resolve_schema_ref(
            original_prop_ref_or_schema,
            schemas_map,
            &field_context_path,
        ) {
            Ok(s) => s,
            Err(e) => {
                errors.push(anyhow::anyhow!(
                    "Failed to resolve schema for property '{}': {}",
                    field_context_path,
                    e
                ));
                continue;
            }
        };

        let mut data_type = match map_schema_to_datatype(
            original_prop_ref_or_schema,
            prop_schema_resolved,
            schemas_map,
            &field_context_path,
        ) {
            Ok(dt) => dt,
            Err(e) => {
                errors.push(anyhow::anyhow!(
                    "Failed to map data type for property '{}': {}",
                    field_context_path,
                    e
                ));
                continue;
            }
        };

        data_type = crate::auto_model::loader::nullable::wrap_nullable_named_collection_values(
            data_type,
            schemas_map,
        );
        let nullable = crate::auto_model::loader::nullable::schema_or_target_is_nullable(
            original_prop_ref_or_schema,
            prop_schema_resolved,
            schemas_map,
        );
        let required = required_fields.contains(prop_name);
        if nullable
            && required
            && !matches!(
                data_type,
                DataType::Array(_) | DataType::Set(_) | DataType::Map(_)
            )
        {
            errors.push(anyhow::anyhow!(
                "Unsupported required-nullable member '{}'; absence cannot be treated as null",
                field_context_path
            ));
            continue;
        }

        if !required {
            data_type = DataType::Optional(Box::new(data_type));
        }
        data_type = crate::auto_model::loader::nullable::collapse_optional(data_type);

        let field_description = match original_prop_ref_or_schema {
            RefOr::Val(s) => s.description.clone().unwrap_or_default(),
            RefOr::Ref { .. } => prop_schema_resolved.description.clone().unwrap_or_default(),
        };

        let secret = crate::auto_model::loader::nullable::data_type_contains_secret(&data_type)
            || matches!(
                prop_schema_resolved.format,
                Some(openapi30::DataFormat::Password)
            );

        fields.insert(
            prop_name.clone(),
            Field {
                name: prop_name.clone(),
                description: field_description,
                data_type,
                origin_schema: schema_key.to_string(),
                origin_field: prop_name.clone(),
                secret,
            },
        );
    }
    (fields, errors)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openapi30::{RefOr, Schema};

    #[test]
    fn test_to_enum_string_type() {
        let mut schema = Schema::default();
        schema.schema_type = Some(SchemaType::String);
        schema.enumeration = Some(vec![
            serde_json::Value::String("VALUE1".to_string()),
            serde_json::Value::String("VALUE2".to_string()),
        ]);
        let ref_or = RefOr::Val(Box::new(schema));
        let schemas = IndexMap::new();

        let result = to_enum("TestEnum", &ref_or, &schemas);
        assert!(result.is_ok());
        let enum_result = result.unwrap().unwrap();
        assert_eq!(enum_result.full_name, "TestEnum");
        assert_eq!(enum_result.values.len(), 2);
    }

    #[test]
    fn test_to_enum_non_string_type() {
        let mut schema = Schema::default();
        schema.schema_type = Some(SchemaType::Integer);
        let ref_or = RefOr::Val(Box::new(schema));
        let schemas = IndexMap::new();

        let result = to_enum("TestEnum", &ref_or, &schemas);
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_to_structure_object_type() {
        let mut schema = Schema::default();
        schema.schema_type = Some(SchemaType::Object);
        schema.properties = Some(IndexMap::new());
        let ref_or = RefOr::Val(Box::new(schema));
        let schemas = IndexMap::new();

        let (result, errors) = to_structure("TestStruct", &ref_or, &schemas);
        assert!(errors.is_empty());
        assert!(result.is_some());
        let struct_result = result.unwrap();
        assert_eq!(struct_result.full_name, "TestStruct");
    }

    #[test]
    fn test_to_structure_non_object_type() {
        let mut schema = Schema::default();
        schema.schema_type = Some(SchemaType::String);
        let ref_or = RefOr::Val(Box::new(schema));
        let schemas = IndexMap::new();

        let (result, errors) = to_structure("TestStruct", &ref_or, &schemas);
        assert!(errors.is_empty());
        assert!(result.is_none());
    }

    #[test]
    fn test_to_structure_pure_map() {
        let mut schema = Schema::default();
        schema.schema_type = Some(SchemaType::Object);
        schema.additional_properties = Some(openapi30::AdditionalProperties::Boolean(true));
        let ref_or = RefOr::Val(Box::new(schema));
        let schemas = IndexMap::new();

        let (result, errors) = to_structure("TestMap", &ref_or, &schemas);
        assert!(!errors.is_empty());
        assert!(result.is_none());
        assert!(errors[0].to_string().contains("map type"));
    }
}
