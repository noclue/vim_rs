use anyhow;
use openapi30::SchemaType;

/// Validates advanced OpenAPI constructs and returns errors for unsupported features
pub fn validate_advanced_constructs(
    schema_key: &str,
    schema: &openapi30::Schema,
) -> Vec<anyhow::Error> {
    let mut errors = Vec::new();

    // Validate oneOf (not supported)
    if schema.one_of.is_some() {
        errors.push(anyhow::anyhow!(
            "Unsupported 'oneOf' construct found in schema '{}'",
            schema_key
        ));
    }

    // Validate anyOf (not supported)
    if schema.any_of.is_some() {
        errors.push(anyhow::anyhow!(
            "Unsupported 'anyOf' construct found in schema '{}'",
            schema_key
        ));
    }

    // Validate discriminator usage
    if let Some(discriminator) = &schema.discriminator {
        // Ensure discriminator is only used with object types
        if !matches!(schema.schema_type, Some(SchemaType::Object)) {
            errors.push(anyhow::anyhow!(
                "Discriminator can only be used with object types, but schema '{}' has type '{:?}'",
                schema_key,
                schema.schema_type
            ));
        }

        // Ensure discriminator property exists in properties
        if let Some(properties) = &schema.properties {
            if !properties.contains_key(&discriminator.property_name) {
                errors.push(anyhow::anyhow!(
                    "Discriminator property '{}' not found in properties of schema '{}'",
                    discriminator.property_name,
                    schema_key
                ));
            }
        }
    }

    // Validate allOf usage
    if let Some(all_of) = &schema.all_of {
        if all_of.is_empty() {
            errors.push(anyhow::anyhow!(
                "allOf must have at least one item in schema '{}'",
                schema_key
            ));
        } else if all_of.len() > 1 {
            errors.push(anyhow::anyhow!(
                "allOf must have exactly one item in schema '{}' (found {} items)",
                schema_key,
                all_of.len()
            ));
        }
    }

    errors
}

#[cfg(test)]
mod tests {
    use super::*;
    use openapi30::{Discriminator, Schema};

    fn create_test_schema() -> Schema {
        Schema {
            schema_type: Some(SchemaType::Object),
            properties: Some(indexmap::IndexMap::new()),
            ..Default::default()
        }
    }

    #[test]
    fn test_validate_oneof_unsupported() {
        let mut schema = create_test_schema();
        schema.one_of = Some(vec![]);

        let errors = validate_advanced_constructs("TestSchema", &schema);
        assert_eq!(errors.len(), 1);
        assert!(
            errors[0]
                .to_string()
                .contains("Unsupported 'oneOf' construct")
        );
    }

    #[test]
    fn test_validate_anyof_unsupported() {
        let mut schema = create_test_schema();
        schema.any_of = Some(vec![]);

        let errors = validate_advanced_constructs("TestSchema", &schema);
        assert_eq!(errors.len(), 1);
        assert!(
            errors[0]
                .to_string()
                .contains("Unsupported 'anyOf' construct")
        );
    }

    #[test]
    fn test_validate_discriminator_with_object_type() {
        let mut schema = create_test_schema();
        // Add the discriminator property to the properties map
        schema.properties.as_mut().unwrap().insert(
            "type".to_string(),
            openapi30::RefOr::Val(Box::new(Schema::default())),
        );
        schema.discriminator = Some(Discriminator {
            property_name: "type".to_string(),
            mapping: None,
        });

        let errors = validate_advanced_constructs("TestSchema", &schema);
        assert_eq!(errors.len(), 0);
    }

    #[test]
    fn test_validate_discriminator_with_non_object_type() {
        let mut schema = Schema {
            schema_type: Some(SchemaType::String),
            ..Default::default()
        };
        schema.discriminator = Some(Discriminator {
            property_name: "type".to_string(),
            mapping: None,
        });

        let errors = validate_advanced_constructs("TestSchema", &schema);
        assert_eq!(errors.len(), 1);
        assert!(
            errors[0]
                .to_string()
                .contains("Discriminator can only be used with object types")
        );
    }

    #[test]
    fn test_validate_discriminator_property_not_found() {
        let mut schema = create_test_schema();
        schema.discriminator = Some(Discriminator {
            property_name: "missing_property".to_string(),
            mapping: None,
        });

        let errors = validate_advanced_constructs("TestSchema", &schema);
        assert_eq!(errors.len(), 1);
        assert!(
            errors[0]
                .to_string()
                .contains("Discriminator property 'missing_property' not found")
        );
    }

    #[test]
    fn test_validate_allof_empty() {
        let mut schema = create_test_schema();
        schema.all_of = Some(vec![]);

        let errors = validate_advanced_constructs("TestSchema", &schema);
        assert_eq!(errors.len(), 1);
        assert!(
            errors[0]
                .to_string()
                .contains("allOf must have at least one item")
        );
    }

    #[test]
    fn test_validate_allof_multiple_items() {
        let mut schema = create_test_schema();
        schema.all_of = Some(vec![
            openapi30::RefOr::Val(Box::new(Schema::default())),
            openapi30::RefOr::Val(Box::new(Schema::default())),
        ]);

        let errors = validate_advanced_constructs("TestSchema", &schema);
        assert_eq!(errors.len(), 1);
        assert!(
            errors[0]
                .to_string()
                .contains("allOf must have exactly one item")
        );
    }

    #[test]
    fn test_validate_allof_single_item() {
        let mut schema = create_test_schema();
        schema.all_of = Some(vec![openapi30::RefOr::Val(Box::new(Schema::default()))]);

        let errors = validate_advanced_constructs("TestSchema", &schema);
        assert_eq!(errors.len(), 0);
    }
}
