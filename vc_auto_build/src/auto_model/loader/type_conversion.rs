use anyhow;
use indexmap::IndexMap;
use openapi30::{AdditionalProperties, DataFormat, OpenAPI, RefOr, SchemaType};

use super::super::model::{DataType, PrimitiveType};

/// Resolves a `RefOr<Schema>` to an actual `&Schema`, with circular reference detection.
/// If `ref_or_schema` is a `RefOr::Val`, it returns the inner `&Schema`.
/// If it's a `RefOr::Ref`, it looks up the reference in `all_schemas`.
///
/// To detect circular references, a set of visited schema names is tracked during recursion.
pub fn resolve_schema_ref<'a>(
    ref_or_schema: &'a RefOr<openapi30::Schema>,
    all_schemas: &'a IndexMap<String, RefOr<openapi30::Schema>>,
    original_schema_key_for_error_reporting: &str,
) -> Result<&'a openapi30::Schema, anyhow::Error> {
    use std::collections::HashSet;
    fn inner<'a>(
        ref_or_schema: &'a RefOr<openapi30::Schema>,
        all_schemas: &'a IndexMap<String, RefOr<openapi30::Schema>>,
        original_schema_key_for_error_reporting: &str,
        visited: &mut HashSet<String>,
    ) -> Result<&'a openapi30::Schema, anyhow::Error> {
        match ref_or_schema {
            RefOr::Val(item) => Ok(item),
            RefOr::Ref { reference, .. } => {
                let schema_name_from_ref = reference
                    .strip_prefix("#/components/schemas/")
                    .ok_or_else(|| {
                        anyhow::anyhow!(
                            "Invalid schema reference format: '{}' for schema key '{}'",
                            reference,
                            original_schema_key_for_error_reporting
                        )
                    })?;

                if !visited.insert(schema_name_from_ref.to_string()) {
                    return Err(anyhow::anyhow!(
                        "Circular reference detected for schema '{}'",
                        schema_name_from_ref
                    ));
                }

                let Some(resolved_ref_or_item) = all_schemas.get(schema_name_from_ref) else {
                    return Err(anyhow::anyhow!(
                        "Could not resolve schema reference '{}' (derived from '{}') for schema key '{}'",
                        schema_name_from_ref,
                        reference,
                        original_schema_key_for_error_reporting
                    ));
                };

                let result: Result<&openapi30::Schema, anyhow::Error> = match resolved_ref_or_item {
                    RefOr::Val(item) => Ok(item),
                    RefOr::Ref { .. } => {
                        // Recursively resolve if the looked-up item is also a reference
                        inner(
                            resolved_ref_or_item,
                            all_schemas,
                            schema_name_from_ref,
                            visited,
                        )
                    }
                };

                visited.remove(schema_name_from_ref);
                result
            }
        }
    }

    let mut visited = HashSet::new();
    inner(
        ref_or_schema,
        all_schemas,
        original_schema_key_for_error_reporting,
        &mut visited,
    )
}

/// Maps an OpenAPI schema to our internal DataType representation
pub fn map_schema_to_datatype(
    original_ref_or_schema: &RefOr<openapi30::Schema>,
    resolved_schema: &openapi30::Schema,
    all_schemas: &IndexMap<String, RefOr<openapi30::Schema>>,
    context_path: &str,
) -> Result<DataType, anyhow::Error> {
    // --- 1. Check for $ref or allOf[$ref] to a named Enum or Object ---
    if let RefOr::Ref { reference, .. } = original_ref_or_schema {
        let cleaned_ref_name = reference
            .strip_prefix("#/components/schemas/")
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "Invalid reference format '{}' in {}",
                    reference,
                    context_path
                )
            })?
            .to_string();

        if matches!(resolved_schema.schema_type, Some(SchemaType::String))
            && resolved_schema.enumeration.is_some()
        {
            return Ok(DataType::Enum(cleaned_ref_name));
        } else if matches!(resolved_schema.schema_type, Some(SchemaType::Object)) {
            if resolved_schema.additional_properties.is_some() {
                // This is a map, not a direct object reference for DataType::Object.
            } else {
                if resolved_schema.properties.is_some()
                    || !resolved_schema
                        .properties
                        .as_ref()
                        .map_or(true, |p| p.is_empty())
                    || all_schemas.contains_key(&cleaned_ref_name)
                {
                    return Ok(DataType::Object(cleaned_ref_name));
                }
            }
        }
    }

    if let Some(all_of_items) = &resolved_schema.all_of {
        if all_of_items.is_empty() {
            anyhow::bail!("allOf must have at least one item in {}", context_path);
        }
        if all_of_items.len() > 1 {
            anyhow::bail!(
                "allOf must have exactly one item in {} (found {} items)",
                context_path,
                all_of_items.len()
            );
        }
        if let Some(RefOr::Ref { reference, .. }) = all_of_items.get(0) {
            let cleaned_ref_name = reference
                .strip_prefix("#/components/schemas/")
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "Invalid reference format '{}' in allOf for {}",
                        reference,
                        context_path
                    )
                })?
                .to_string();

            let inner_ref_target_schema_val =
                all_schemas.get(&cleaned_ref_name).ok_or_else(|| {
                    anyhow::anyhow!(
                        "Cannot find schema {} referenced in allOf for {}",
                        cleaned_ref_name,
                        context_path
                    )
                })?;
            let inner_resolved_schema = resolve_schema_ref(
                inner_ref_target_schema_val,
                all_schemas,
                &format!("allOf in {}", context_path),
            )?;

            if matches!(inner_resolved_schema.schema_type, Some(SchemaType::String))
                && inner_resolved_schema.enumeration.is_some()
            {
                return Ok(DataType::Enum(cleaned_ref_name));
            } else if matches!(inner_resolved_schema.schema_type, Some(SchemaType::Object)) {
                if inner_resolved_schema.additional_properties.is_none() {
                    return Ok(DataType::Object(cleaned_ref_name));
                }
            }
        } else {
            anyhow::bail!("allOf item must be a reference in {}", context_path);
        }
    }

    match &resolved_schema.schema_type {
        Some(SchemaType::String) => {
            if resolved_schema.enumeration.is_some() {
                eprintln!(
                    "Warning: Inline enum found for field '{}'. Treating as string. Define as a top-level enum for proper typing.",
                    context_path
                );
            }
            match &resolved_schema.format {
                None => Ok(DataType::Primitive(PrimitiveType::String)),
                Some(DataFormat::Byte) => Ok(DataType::Primitive(PrimitiveType::Binary)),
                Some(DataFormat::Password) => Ok(DataType::Primitive(PrimitiveType::Secret)),
                Some(DataFormat::DateTime) => Ok(DataType::Primitive(PrimitiveType::DateTime)),
                Some(DataFormat::Other(s)) if *s == String::from("uri") => {
                    Ok(DataType::Primitive(PrimitiveType::Uri))
                }
                Some(DataFormat::Other(s)) if *s == String::from("uuid") => {
                    Ok(DataType::Primitive(PrimitiveType::String))
                }
                Some(unsupported_format) => Err(anyhow::anyhow!(
                    "Unsupported string format '{:?}' for schema/field '{}'",
                    unsupported_format,
                    context_path
                )),
            }
        }
        Some(SchemaType::Number) => match &resolved_schema.format {
            None => Ok(DataType::Primitive(PrimitiveType::Double)),
            Some(DataFormat::Int64) => Ok(DataType::Primitive(PrimitiveType::Long)),
            Some(DataFormat::Double) => Ok(DataType::Primitive(PrimitiveType::Double)),
            Some(DataFormat::Float) => Ok(DataType::Primitive(PrimitiveType::Double)),
            Some(unsupported_format) => Err(anyhow::anyhow!(
                "Unsupported number format '{:?}' for schema/field '{}'",
                unsupported_format,
                context_path
            )),
        },
        Some(SchemaType::Integer) => match &resolved_schema.format {
            None => Ok(DataType::Primitive(PrimitiveType::Long)),
            Some(DataFormat::Int32) => Ok(DataType::Primitive(PrimitiveType::Long)),
            Some(DataFormat::Int64) => Ok(DataType::Primitive(PrimitiveType::Long)),
            Some(unsupported_format) => Err(anyhow::anyhow!(
                "Unsupported integer format '{:?}' for schema/field '{}'",
                unsupported_format,
                context_path
            )),
        },
        Some(SchemaType::Boolean) => Ok(DataType::Primitive(PrimitiveType::Boolean)),
        Some(SchemaType::Array) => {
            let items_ref_or_schema = resolved_schema.items.as_ref().ok_or_else(|| {
                anyhow::anyhow!("Array type missing 'items' definition in {}", context_path)
            })?;

            let items_resolved_schema = resolve_schema_ref(
                items_ref_or_schema,
                all_schemas,
                &format!("{}.items", context_path),
            )?;
            let mut item_data_type = map_schema_to_datatype(
                items_ref_or_schema,
                items_resolved_schema,
                all_schemas,
                &format!("{}.items", context_path),
            )?;
            item_data_type = wrap_inline_nullable_item(
                items_ref_or_schema,
                items_resolved_schema,
                item_data_type,
            );

            if resolved_schema.unique_items == Some(true) {
                Ok(DataType::Set(Box::new(item_data_type)))
            } else {
                Ok(DataType::Array(Box::new(item_data_type)))
            }
        }
        Some(SchemaType::Object) => {
            if let Some(additional_props_ref_or_schema) = &resolved_schema.additional_properties {
                match additional_props_ref_or_schema {
                    AdditionalProperties::Schema(value_ref_or_schema) => {
                        let value_resolved_schema = resolve_schema_ref(
                            value_ref_or_schema,
                            all_schemas,
                            &format!("{}.value", context_path),
                        )?;
                        let mut value_data_type = map_schema_to_datatype(
                            value_ref_or_schema,
                            value_resolved_schema,
                            all_schemas,
                            &format!("{}.value", context_path),
                        )?;
                        value_data_type = wrap_inline_nullable_item(
                            value_ref_or_schema,
                            value_resolved_schema,
                            value_data_type,
                        );
                        return Ok(DataType::Map(Box::new(value_data_type)));
                    }
                    AdditionalProperties::Boolean(_) => {
                        anyhow::bail!(
                            "Unsupported boolean additionalProperties type in schema '{}'",
                            context_path
                        );
                    }
                };
            } else {
                Ok(DataType::Primitive(PrimitiveType::Object))
            }
        }
        None => {
            if matches!(original_ref_or_schema, RefOr::Ref { .. }) {
                // This implies a $ref that resolved to a schema with no type.
            }

            if resolved_schema.properties.is_none()
                && resolved_schema.additional_properties.is_none()
                && resolved_schema.all_of.is_none()
                && resolved_schema.one_of.is_none()
                && resolved_schema.any_of.is_none()
                && resolved_schema.items.is_none()
                && resolved_schema.enumeration.is_none()
                && resolved_schema.format.is_none()
            {
                Ok(DataType::Primitive(PrimitiveType::Opaque))
            } else {
                if resolved_schema.properties.is_some() {
                    return Ok(DataType::Primitive(PrimitiveType::Object));
                }
                if resolved_schema.items.is_some() {
                    let items_ref_or_schema = resolved_schema.items.as_ref().unwrap();
                    let items_resolved_schema = resolve_schema_ref(
                        items_ref_or_schema,
                        all_schemas,
                        &format!("{}.items (inferred array)", context_path),
                    )?;
                    let mut item_data_type = map_schema_to_datatype(
                        items_ref_or_schema,
                        items_resolved_schema,
                        all_schemas,
                        &format!("{}.items (inferred array)", context_path),
                    )?;
                    item_data_type = wrap_inline_nullable_item(
                        items_ref_or_schema,
                        items_resolved_schema,
                        item_data_type,
                    );
                    if resolved_schema.unique_items == Some(true) {
                        return Ok(DataType::Set(Box::new(item_data_type)));
                    } else {
                        return Ok(DataType::Array(Box::new(item_data_type)));
                    }
                }
                Err(anyhow::anyhow!(
                    "Schema for '{}' has no explicit 'type' and its type could not be inferred. Schema details: {:?}",
                    context_path,
                    resolved_schema
                ))
            }
        }
        Some(SchemaType::Other(name)) => Err(anyhow::anyhow!(
            "Unsupported schema type '{}' for {}",
            name,
            context_path
        )),
    }
}

fn wrap_inline_nullable_item(
    original: &RefOr<openapi30::Schema>,
    resolved: &openapi30::Schema,
    data_type: DataType,
) -> DataType {
    let nullable = match original {
        RefOr::Ref { nullable, .. } => nullable == &Some(true) || resolved.nullable == Some(true),
        RefOr::Val(schema) => schema.nullable == Some(true),
    };
    if nullable && !matches!(data_type, DataType::Optional(_)) {
        DataType::Optional(Box::new(data_type))
    } else {
        data_type
    }
}

/// Extracts the schemas map from an OpenAPI specification
pub fn get_schemas(value: &OpenAPI) -> Option<&IndexMap<String, RefOr<openapi30::Schema>>> {
    value.components.as_ref()?.schemas.as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;
    use openapi30::{RefOr, Schema};

    #[test]
    fn test_resolve_schema_ref_direct() {
        let schema = Schema::default();
        let ref_or = RefOr::Val(Box::new(schema));
        let schemas = IndexMap::new();

        let result = resolve_schema_ref(&ref_or, &schemas, "test");
        assert!(result.is_ok());
    }

    #[test]
    fn test_resolve_schema_ref_invalid_format() {
        let ref_or = RefOr::Ref {
            reference: "invalid_ref".to_string(),
            description: None,
            nullable: None,
        };
        let schemas = IndexMap::new();

        let result = resolve_schema_ref(&ref_or, &schemas, "test");
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Invalid schema reference format")
        );
    }

    #[test]
    fn test_map_schema_to_datatype_string() {
        let mut schema1 = Schema::default();
        schema1.schema_type = Some(SchemaType::String);
        let ref_or = RefOr::Val(Box::new(schema1));

        let mut schema2 = Schema::default();
        schema2.schema_type = Some(SchemaType::String);
        let schemas = IndexMap::new();

        let result = map_schema_to_datatype(&ref_or, &schema2, &schemas, "test");
        assert!(result.is_ok());
        assert!(matches!(
            result.unwrap(),
            DataType::Primitive(PrimitiveType::String)
        ));
    }

    #[test]
    fn test_map_schema_to_datatype_boolean() {
        let mut schema1 = Schema::default();
        schema1.schema_type = Some(SchemaType::Boolean);
        let ref_or = RefOr::Val(Box::new(schema1));

        let mut schema2 = Schema::default();
        schema2.schema_type = Some(SchemaType::Boolean);
        let schemas = IndexMap::new();

        let result = map_schema_to_datatype(&ref_or, &schema2, &schemas, "test");
        assert!(result.is_ok());
        assert!(matches!(
            result.unwrap(),
            DataType::Primitive(PrimitiveType::Boolean)
        ));
    }

    #[test]
    fn test_map_schema_to_datatype_array() {
        let mut schema1 = Schema::default();
        schema1.schema_type = Some(SchemaType::Array);
        schema1.items = Some(RefOr::Val(Box::new(Schema {
            schema_type: Some(SchemaType::String),
            ..Default::default()
        })));
        let ref_or = RefOr::Val(Box::new(schema1));

        let mut schema2 = Schema::default();
        schema2.schema_type = Some(SchemaType::Array);
        schema2.items = Some(RefOr::Val(Box::new(Schema {
            schema_type: Some(SchemaType::String),
            ..Default::default()
        })));
        let schemas = IndexMap::new();

        let result = map_schema_to_datatype(&ref_or, &schema2, &schemas, "test");
        assert!(result.is_ok());
        assert!(matches!(result.unwrap(), DataType::Array(_)));
    }

    #[test]
    fn test_map_schema_to_datatype_array_missing_items() {
        let mut schema1 = Schema::default();
        schema1.schema_type = Some(SchemaType::Array);
        // Missing items
        let ref_or = RefOr::Val(Box::new(schema1));

        let mut schema2 = Schema::default();
        schema2.schema_type = Some(SchemaType::Array);
        // Missing items
        let schemas = IndexMap::new();

        let result = map_schema_to_datatype(&ref_or, &schema2, &schemas, "test");
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Array type missing 'items' definition")
        );
    }

    #[test]
    fn test_resolve_schema_ref_circular_reference_direct() {
        let mut schemas = IndexMap::new();

        // Create a schema that references itself directly
        let self_ref = RefOr::Ref {
            reference: "#/components/schemas/SelfReferencing".to_string(),
            description: None,
            nullable: None,
        };

        schemas.insert("SelfReferencing".to_string(), self_ref);

        let ref_or = RefOr::Ref {
            reference: "#/components/schemas/SelfReferencing".to_string(),
            description: None,
            nullable: None,
        };

        let result = resolve_schema_ref(&ref_or, &schemas, "SelfReferencing");
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Circular reference detected")
        );
    }

    #[test]
    fn test_resolve_schema_ref_circular_reference_indirect() {
        let mut schemas = IndexMap::new();

        // Create a circular reference: A -> B -> A
        let schema_a = RefOr::Ref {
            reference: "#/components/schemas/SchemaB".to_string(),
            description: None,
            nullable: None,
        };

        let schema_b = RefOr::Ref {
            reference: "#/components/schemas/SchemaA".to_string(),
            description: None,
            nullable: None,
        };

        schemas.insert("SchemaA".to_string(), schema_a);
        schemas.insert("SchemaB".to_string(), schema_b);

        let ref_or = RefOr::Ref {
            reference: "#/components/schemas/SchemaA".to_string(),
            description: None,
            nullable: None,
        };

        let result = resolve_schema_ref(&ref_or, &schemas, "SchemaA");
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Circular reference detected")
        );
    }

    #[test]
    fn test_resolve_schema_ref_circular_reference_three_way() {
        let mut schemas = IndexMap::new();

        // Create a circular reference: A -> B -> C -> A
        let schema_a = RefOr::Ref {
            reference: "#/components/schemas/SchemaB".to_string(),
            description: None,
            nullable: None,
        };

        let schema_b = RefOr::Ref {
            reference: "#/components/schemas/SchemaC".to_string(),
            description: None,
            nullable: None,
        };

        let schema_c = RefOr::Ref {
            reference: "#/components/schemas/SchemaA".to_string(),
            description: None,
            nullable: None,
        };

        schemas.insert("SchemaA".to_string(), schema_a);
        schemas.insert("SchemaB".to_string(), schema_b);
        schemas.insert("SchemaC".to_string(), schema_c);

        let ref_or = RefOr::Ref {
            reference: "#/components/schemas/SchemaA".to_string(),
            description: None,
            nullable: None,
        };

        let result = resolve_schema_ref(&ref_or, &schemas, "SchemaA");
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Circular reference detected")
        );
    }

    #[test]
    fn test_resolve_schema_ref_no_circular_reference() {
        let mut schemas = IndexMap::new();

        // Create a valid chain: A -> B -> C (no circular reference)
        let schema_a = RefOr::Ref {
            reference: "#/components/schemas/SchemaB".to_string(),
            description: None,
            nullable: None,
        };

        let schema_b = RefOr::Ref {
            reference: "#/components/schemas/SchemaC".to_string(),
            description: None,
            nullable: None,
        };

        let schema_c = RefOr::Val(Box::new(Schema::default()));

        schemas.insert("SchemaA".to_string(), schema_a);
        schemas.insert("SchemaB".to_string(), schema_b);
        schemas.insert("SchemaC".to_string(), schema_c);

        let ref_or = RefOr::Ref {
            reference: "#/components/schemas/SchemaA".to_string(),
            description: None,
            nullable: None,
        };

        let result = resolve_schema_ref(&ref_or, &schemas, "SchemaA");
        assert!(result.is_ok());
    }

    #[test]
    fn test_resolve_schema_ref_circular_reference_with_visited_tracking() {
        let mut schemas = IndexMap::new();

        // Create a schema that references itself after a valid reference
        let schema_a = RefOr::Ref {
            reference: "#/components/schemas/SchemaB".to_string(),
            description: None,
            nullable: None,
        };

        let schema_b = RefOr::Ref {
            reference: "#/components/schemas/SchemaA".to_string(), // Circular reference back to A
            description: None,
            nullable: None,
        };

        schemas.insert("SchemaA".to_string(), schema_a);
        schemas.insert("SchemaB".to_string(), schema_b);

        let ref_or = RefOr::Ref {
            reference: "#/components/schemas/SchemaA".to_string(),
            description: None,
            nullable: None,
        };

        let result = resolve_schema_ref(&ref_or, &schemas, "SchemaA");
        assert!(result.is_err());
        let error_msg = result.unwrap_err().to_string();
        assert!(error_msg.contains("Circular reference detected"));
        assert!(error_msg.contains("SchemaA")); // Should detect the circular reference at SchemaA
    }

    #[test]
    fn test_resolve_schema_ref_visited_set_cleanup() {
        let mut schemas = IndexMap::new();

        // Create a valid chain that doesn't form a cycle
        let schema_a = RefOr::Ref {
            reference: "#/components/schemas/SchemaB".to_string(),
            description: None,
            nullable: None,
        };

        let schema_b = RefOr::Val(Box::new(Schema::default()));

        schemas.insert("SchemaA".to_string(), schema_a);
        schemas.insert("SchemaB".to_string(), schema_b);

        let ref_or = RefOr::Ref {
            reference: "#/components/schemas/SchemaA".to_string(),
            description: None,
            nullable: None,
        };

        let result = resolve_schema_ref(&ref_or, &schemas, "SchemaA");
        assert!(result.is_ok());

        // Test that we can resolve the same reference again (visited set should be cleaned up)
        let result2 = resolve_schema_ref(&ref_or, &schemas, "SchemaA");
        assert!(result2.is_ok());
    }
}
