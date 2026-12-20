use indexmap::IndexMap;
use openapi30::RefOr;

use super::super::model::{DataType, PrimitiveType};
use super::type_conversion::resolve_schema_ref;

/// True when this schema node, a `$ref`, or a single-reference `allOf` names a nullable target.
pub fn schema_or_target_is_nullable(
    original: &RefOr<openapi30::Schema>,
    resolved: &openapi30::Schema,
    schemas: &IndexMap<String, RefOr<openapi30::Schema>>,
) -> bool {
    if original_nullable(original) || resolved.nullable == Some(true) {
        return true;
    }
    if let Some(target) = named_ref_target(original, resolved) {
        return named_schema_is_nullable(&target, schemas);
    }
    false
}

pub fn named_schema_is_nullable(
    name: &str,
    schemas: &IndexMap<String, RefOr<openapi30::Schema>>,
) -> bool {
    let Some(item) = schemas.get(name) else {
        return false;
    };
    if original_nullable(item) {
        return true;
    }
    resolve_schema_ref(item, schemas, name)
        .map(|schema| schema.nullable == Some(true))
        .unwrap_or(false)
}

fn original_nullable(item: &RefOr<openapi30::Schema>) -> bool {
    match item {
        RefOr::Ref { nullable, .. } => nullable == &Some(true),
        RefOr::Val(schema) => schema.nullable == Some(true),
    }
}

fn named_ref_target(
    original: &RefOr<openapi30::Schema>,
    resolved: &openapi30::Schema,
) -> Option<String> {
    if let RefOr::Ref { reference, .. } = original {
        return reference
            .strip_prefix("#/components/schemas/")
            .map(str::to_string);
    }
    if let Some(all_of) = &resolved.all_of {
        if all_of.len() == 1 {
            if let RefOr::Ref { reference, .. } = &all_of[0] {
                return reference
                    .strip_prefix("#/components/schemas/")
                    .map(str::to_string);
            }
        }
    }
    None
}

/// After mapping, wrap collection values whose named target schema is nullable.
pub fn wrap_nullable_named_collection_values(
    data_type: DataType,
    schemas: &IndexMap<String, RefOr<openapi30::Schema>>,
) -> DataType {
    match data_type {
        DataType::Array(inner) => DataType::Array(Box::new(wrap_named_item(*inner, schemas))),
        DataType::Set(inner) => DataType::Set(Box::new(wrap_named_item(*inner, schemas))),
        DataType::Map(inner) => DataType::Map(Box::new(wrap_named_item(*inner, schemas))),
        DataType::Optional(inner) => DataType::Optional(Box::new(
            wrap_nullable_named_collection_values(*inner, schemas),
        )),
        DataType::Boxed(inner) => DataType::Boxed(Box::new(wrap_nullable_named_collection_values(
            *inner, schemas,
        ))),
        other => other,
    }
}

fn wrap_named_item(
    item: DataType,
    schemas: &IndexMap<String, RefOr<openapi30::Schema>>,
) -> DataType {
    match &item {
        DataType::Optional(_) => item,
        DataType::Object(name) | DataType::Enum(name)
            if named_schema_is_nullable(name, schemas) =>
        {
            DataType::Optional(Box::new(item))
        }
        DataType::Array(_) | DataType::Set(_) | DataType::Map(_) => {
            wrap_nullable_named_collection_values(item, schemas)
        }
        _ => item,
    }
}

pub fn data_type_contains_secret(data_type: &DataType) -> bool {
    match data_type {
        DataType::Primitive(PrimitiveType::Secret) => true,
        DataType::Array(inner)
        | DataType::Set(inner)
        | DataType::Map(inner)
        | DataType::Optional(inner)
        | DataType::Boxed(inner) => data_type_contains_secret(inner),
        _ => false,
    }
}

/// Collapse Optional(Optional(T)) produced by nullable optional members.
pub fn collapse_optional(data_type: DataType) -> DataType {
    match data_type {
        DataType::Optional(inner) => match *inner {
            DataType::Optional(nested) => DataType::Optional(nested),
            other => DataType::Optional(Box::new(collapse_optional(other))),
        },
        DataType::Array(inner) => DataType::Array(Box::new(collapse_optional(*inner))),
        DataType::Set(inner) => DataType::Set(Box::new(collapse_optional(*inner))),
        DataType::Map(inner) => DataType::Map(Box::new(collapse_optional(*inner))),
        DataType::Boxed(inner) => DataType::Boxed(Box::new(collapse_optional(*inner))),
        other => other,
    }
}
