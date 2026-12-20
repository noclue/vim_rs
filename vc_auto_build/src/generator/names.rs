use check_keyword::CheckKeyword;
use convert_case::{Boundary, Case, Casing};

use crate::auto_model::loader::module_tree::safe_module_name;
use crate::auto_model::model::{ApiModel, DataType, PrimitiveType};

pub const EXTRAS_FIELD: &str = "additional_properties_";
pub const OTHER_VARIANT: &str = "Other_";

pub fn rust_type_name(full_name: &str) -> String {
    full_name
        .split('.')
        .last()
        .unwrap_or(full_name)
        .to_case(Case::Pascal)
        .into_safe()
}

pub fn module_path_for(full_name: &str) -> Vec<String> {
    let parts: Vec<&str> = full_name.split('.').collect();
    if parts.len() <= 1 {
        return Vec::new();
    }
    parts[..parts.len() - 1]
        .iter()
        .map(|part| safe_module_name(part))
        .collect()
}

pub fn rust_path_for(full_name: &str) -> String {
    let mut parts = module_path_for(full_name);
    parts.push(rust_type_name(full_name));
    if parts.is_empty() {
        format!("crate::bindings::{}", rust_type_name(full_name))
    } else {
        format!("crate::bindings::{}", parts.join("::"))
    }
}

/// Operation ID without the `<tag>_` prefix, `$` to `_`, snake case.
/// Digits stay attached: `listV2` becomes `list_v2`.
pub fn operation_method_name(tag: &str, operation_id: &str) -> String {
    let prefix = format!("{tag}_");
    let rest = operation_id.strip_prefix(&prefix).unwrap_or(operation_id);
    let rest = rest.replace('$', "_");
    rest.without_boundaries(&[Boundary::LOWER_DIGIT, Boundary::UPPER_DIGIT])
        .to_case(Case::Snake)
}

pub fn options_type_name(method: &str) -> String {
    method.to_case(Case::Pascal)
}

/// Wire name in snake case, then made safe as a field name.
pub fn operation_arg_name(wire: &str) -> String {
    rust_field_name(
        &wire
            .without_boundaries(&[Boundary::LOWER_DIGIT, Boundary::UPPER_DIGIT])
            .to_case(Case::Snake),
    )
}

/// Wire names keep the capitals of acronyms: `size_MiB` becomes `size_mib`.
pub fn rust_field_name(wire: &str) -> String {
    let mut name = wire.to_lowercase();
    if name.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        name = format!("_{name}");
    }
    name.into_safe()
}

pub fn rust_variant_name(wire: &str) -> String {
    let mut name = wire.to_case(Case::Pascal);
    if name.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        name = format!("_{name}");
    }
    let safe = name.into_safe();
    if safe == OTHER_VARIANT {
        format!("{safe}_")
    } else {
        safe
    }
}

pub fn rust_decl_type(data_type: &DataType, api_model: &ApiModel) -> Result<String, anyhow::Error> {
    Ok(match data_type {
        DataType::Primitive(p) => primitive_type(p),
        DataType::Array(inner) | DataType::Set(inner) => {
            format!("Vec<{}>", rust_collection_item_type(inner, api_model)?)
        }
        DataType::Map(inner) => format!(
            "::std::collections::BTreeMap<String, {}>",
            rust_collection_item_type(inner, api_model)?
        ),
        DataType::Enum(name) | DataType::Object(name) => {
            if !api_model.enums.contains_key(name) && !api_model.structs.contains_key(name) {
                anyhow::bail!("Missing named type '{name}'");
            }
            rust_path_for(name)
        }
        DataType::Optional(inner) => format!("Option<{}>", rust_decl_type(inner, api_model)?),
        DataType::Boxed(inner) => format!("Box<{}>", rust_decl_type(inner, api_model)?),
    })
}

pub fn rust_collection_item_type(
    inner: &DataType,
    api_model: &ApiModel,
) -> Result<String, anyhow::Error> {
    if is_binary_leaf(inner) {
        Ok("crate::bindings::support_::Base64Bytes".into())
    } else if let DataType::Optional(nested) = inner {
        if is_binary_leaf(nested) {
            Ok("Option<crate::bindings::support_::Base64Bytes>".into())
        } else {
            rust_decl_type(inner, api_model)
        }
    } else {
        rust_decl_type(inner, api_model)
    }
}

pub fn is_binary_leaf(data_type: &DataType) -> bool {
    match data_type {
        DataType::Primitive(PrimitiveType::Binary) => true,
        DataType::Optional(inner) | DataType::Boxed(inner) => is_binary_leaf(inner),
        _ => false,
    }
}

pub fn primitive_type(primitive: &PrimitiveType) -> String {
    match primitive {
        PrimitiveType::Boolean => "bool".into(),
        PrimitiveType::Long => "i64".into(),
        PrimitiveType::Double => "f64".into(),
        PrimitiveType::String
        | PrimitiveType::Secret
        | PrimitiveType::DateTime
        | PrimitiveType::Uri => "String".into(),
        PrimitiveType::Binary => "Vec<u8>".into(),
        PrimitiveType::Opaque => "midiserde::json::Value".into(),
        PrimitiveType::Object => {
            "::std::collections::BTreeMap<String, midiserde::json::Value>".into()
        }
    }
}

pub fn strip_one_optional(data_type: &DataType) -> (&DataType, bool) {
    match data_type {
        DataType::Optional(inner) => (inner, true),
        other => (other, false),
    }
}

pub fn field_is_required(data_type: &DataType) -> bool {
    !matches!(data_type, DataType::Optional(_))
}
