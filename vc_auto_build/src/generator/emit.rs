use std::collections::{BTreeMap, BTreeSet};

use midiserde::codegen::{Field as MidiField, Object, StringEnum, Unknown, UnknownFields};

use crate::auto_model::model::{ApiModel, DataType, Enum, Field, Module, PrimitiveType, Structure};
use crate::generator::names::{
    EXTRAS_FIELD, OTHER_VARIANT, field_is_required, rust_decl_type, rust_field_name, rust_path_for,
    rust_variant_name, strip_one_optional,
};

pub struct EmittedTree {
    pub files: BTreeMap<String, String>,
    pub symbols: BTreeMap<String, SymbolRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolRecord {
    pub kind: String,
    pub rust_path: String,
}

struct ResolvedField {
    rust_name: String,
    wire_name: String,
    decl_type: String,
    optional: bool,
    codec_type: String,
    direct_binary: bool,
}

pub fn emit_bindings(api_model: &ApiModel) -> Result<EmittedTree, anyhow::Error> {
    let mut files = BTreeMap::new();
    let mut symbols = BTreeMap::new();
    emit_module(
        api_model,
        &api_model.module_tree,
        "",
        true,
        &mut files,
        &mut symbols,
    )?;
    files.insert("support_.rs".into(), support_source());
    symbols.insert(
        "support.Base64Bytes".into(),
        SymbolRecord {
            kind: "support".into(),
            rust_path: "crate::bindings::support_::Base64Bytes".into(),
        },
    );
    Ok(EmittedTree { files, symbols })
}

fn emit_module(
    api_model: &ApiModel,
    module: &Module,
    rel_dir: &str,
    is_root: bool,
    files: &mut BTreeMap<String, String>,
    symbols: &mut BTreeMap<String, SymbolRecord>,
) -> Result<(), anyhow::Error> {
    let mut mod_rs = String::new();
    if is_root {
        mod_rs.push_str("// Generated vCenter Automation bindings\n\n");
        mod_rs.push_str("#![allow(deprecated)]\n");
        mod_rs.push_str("#![allow(clippy::too_many_arguments)]\n\n");
        mod_rs.push_str("pub mod support_;\n");
    } else {
        mod_rs.push_str(&format!("// {} module\n", module.name));
        mod_rs.push_str("// Auto-generated from the vCenter OpenAPI specification\n\n");
    }

    let mut submodules: Vec<_> = module.submodules.keys().cloned().collect();
    submodules.sort();
    for name in &submodules {
        mod_rs.push_str(&format!("pub mod {name};\n"));
    }
    if !module.enums.is_empty() {
        mod_rs.push_str("\npub mod enums_;\npub use enums_::*;\n");
    }
    if !module.data_structures.is_empty() {
        mod_rs.push_str("\npub mod data_;\npub use data_::*;\n");
    }
    if !module.interfaces.is_empty() {
        mod_rs.push_str("\npub mod api_;\npub use api_::*;\n");
    }
    if !module.options.is_empty() {
        mod_rs.push_str("\npub mod options_;\npub use options_::*;\n");
    }
    files.insert(join_rel(rel_dir, "mod.rs"), mod_rs);

    if !module.enums.is_empty() {
        let mut body = String::from("// Auto-generated enums\n\n");
        let mut enum_names: Vec<_> = module.enums.keys().cloned().collect();
        enum_names.sort();
        for full_name in enum_names {
            let enum_data = api_model
                .enums
                .get(&full_name)
                .ok_or_else(|| anyhow::anyhow!("Module enum '{full_name}' missing from model"))?;
            body.push_str(&emit_enum(enum_data)?);
            symbols.insert(
                full_name.clone(),
                SymbolRecord {
                    kind: "enum".into(),
                    rust_path: rust_path_for(&full_name),
                },
            );
        }
        files.insert(join_rel(rel_dir, "enums_.rs"), body);
    }

    if !module.data_structures.is_empty() {
        let mut body = String::from("// Auto-generated data structures\n\n");
        let mut struct_names: Vec<_> = module.data_structures.keys().cloned().collect();
        struct_names.sort();
        for full_name in struct_names {
            let struct_data = api_model
                .structs
                .get(&full_name)
                .ok_or_else(|| anyhow::anyhow!("Module struct '{full_name}' missing from model"))?;
            body.push_str(&emit_struct(struct_data, api_model)?);
            symbols.insert(
                full_name.clone(),
                SymbolRecord {
                    kind: "struct".into(),
                    rust_path: rust_path_for(&full_name),
                },
            );
        }
        files.insert(join_rel(rel_dir, "data_.rs"), body);
    }

    if !module.interfaces.is_empty() {
        let body = crate::generator::operations::emit_api_file(api_model, module)?;
        files.insert(join_rel(rel_dir, "api_.rs"), body);
        for full_name in module.interfaces.keys() {
            symbols.insert(
                full_name.clone(),
                SymbolRecord {
                    kind: "api".into(),
                    rust_path: rust_path_for(full_name),
                },
            );
        }
    }

    if !module.options.is_empty() {
        let body = crate::generator::operations::emit_options_file(api_model, module, rel_dir)?;
        files.insert(join_rel(rel_dir, "options_.rs"), body);
    }

    for name in submodules {
        let child = &module.submodules[&name];
        emit_module(
            api_model,
            child,
            &join_rel(rel_dir, &name),
            false,
            files,
            symbols,
        )?;
    }
    Ok(())
}

fn emit_enum(enum_data: &Enum) -> Result<String, anyhow::Error> {
    let rust_name = crate::generator::names::rust_type_name(&enum_data.full_name);
    let mut out = String::new();
    out.push_str(&docs(&enum_data.description, ""));
    out.push_str("#[derive(Clone, Debug, PartialEq, Eq, Hash)]\n");
    out.push_str(&format!("pub enum {rust_name} {{\n"));
    let mut seen_variants = BTreeSet::new();
    let mut midi = StringEnum::new(&rust_name);
    for value in &enum_data.values {
        let variant = rust_variant_name(&value.name);
        if !seen_variants.insert(variant.clone()) {
            anyhow::bail!(
                "Normalized enum variant collision on {} for wire '{}'",
                enum_data.full_name,
                value.name
            );
        }
        if variant == OTHER_VARIANT {
            anyhow::bail!(
                "Enum '{}' variant collides with reserved Other_",
                enum_data.full_name
            );
        }
        out.push_str(&docs(&value.description, "    "));
        out.push_str(&format!("    {variant},\n"));
        midi.variant(&variant, &value.name);
    }
    out.push_str("    /// Enumeration value not known at compile time.\n");
    out.push_str(&format!("    {OTHER_VARIANT}(String),\n"));
    out.push_str("}\n\n");
    midi.unknown(Unknown::StringVariant(OTHER_VARIANT.into()));
    let generated = midi
        .build()
        .map_err(|d| anyhow::anyhow!("Codec diagnostic for enum {}: {d:?}", enum_data.full_name))?;
    out.push_str(generated.as_str());
    out.push('\n');
    Ok(out)
}

fn emit_struct(structure: &Structure, api_model: &ApiModel) -> Result<String, anyhow::Error> {
    let rust_name = crate::generator::names::rust_type_name(&structure.full_name);
    let mut out = String::new();
    out.push_str(&docs(&structure.description, ""));
    if let Some(discriminator) = &structure.discriminator {
        out.push_str("///\n");
        out.push_str(&format!(
            "/// Discriminator field `{}` identifies the concrete type. Decode this base first, then convert after checking the tag.\n",
            discriminator.property_name
        ));
    }

    let secret = structure.fields.values().any(|f| f.secret);
    let required = structure
        .fields
        .values()
        .any(|f| field_is_required(&f.data_type));
    if secret {
        if !required {
            out.push_str("#[derive(Default)]\n");
        }
    } else if required {
        out.push_str("#[derive(Debug)]\n");
    } else {
        out.push_str("#[derive(Debug, Default)]\n");
    }
    out.push_str(&format!("pub struct {rust_name} {{\n"));

    let mut midi = Object::new(&rust_name);
    let mut seen_rust = BTreeSet::new();
    let mut seen_wire = BTreeSet::new();
    for field in structure.fields.values() {
        let resolved = resolve_field(field, api_model, &mut seen_rust, &mut seen_wire)?;
        emit_field_decl(&mut out, field, &resolved);
        midi.field(midi_field(&resolved));
    }
    if !seen_rust.insert(EXTRAS_FIELD.to_string()) || !seen_wire.insert(EXTRAS_FIELD.to_string()) {
        anyhow::bail!(
            "Struct '{}' field collides with reserved extras name",
            structure.full_name
        );
    }
    out.push_str("    /// Additional properties not defined in the schema.\n");
    out.push_str(
        "    pub additional_properties_: ::std::collections::BTreeMap<String, midiserde::json::Value>,\n",
    );
    out.push_str("}\n\n");

    if secret {
        out.push_str(&emit_secret_debug(structure, &rust_name));
    }

    midi.unknown_fields(UnknownFields::Capture(EXTRAS_FIELD.into()));
    let generated = midi.build().map_err(|d| {
        anyhow::anyhow!("Codec diagnostic for struct {}: {d:?}", structure.full_name)
    })?;
    out.push_str(generated.as_str());
    out.push('\n');
    out.push_str(&emit_constructor(structure, api_model)?);
    Ok(out)
}

fn emit_constructor(structure: &Structure, api_model: &ApiModel) -> Result<String, anyhow::Error> {
    let required: Vec<&Field> = structure
        .fields
        .values()
        .filter(|field| field_is_required(&field.data_type))
        .collect();
    if required.is_empty() {
        return Ok(String::new());
    }

    let rust_name = crate::generator::names::rust_type_name(&structure.full_name);
    let mut out = String::new();
    out.push_str(&format!("impl {rust_name} {{\n"));
    out.push_str("    /// Sets the required fields. Optional fields are unset.\n");
    for (property, value) in discriminator_values(structure, api_model) {
        out.push_str(&format!("    ///\n    /// `{property}` is `{value}`.\n"));
    }
    out.push_str("    pub fn new(");
    let mut args = Vec::new();
    for field in &required {
        let rust_field = rust_field_name(&field.name);
        let arg_ty = constructor_arg_type(field, api_model)?;
        args.push(format!("{rust_field}: {arg_ty}"));
    }
    if args.len() <= 2 {
        out.push_str(&args.join(", "));
        out.push_str(") -> Self {\n");
    } else {
        out.push('\n');
        for arg in &args {
            out.push_str(&format!("        {arg},\n"));
        }
        out.push_str("    ) -> Self {\n");
    }
    out.push_str("        Self {\n");
    for field in structure.fields.values() {
        let rust_field = rust_field_name(&field.name);
        if field_is_required(&field.data_type) {
            if constructor_takes_into_string(&field.data_type) {
                out.push_str(&format!("            {rust_field}: {rust_field}.into(),\n"));
            } else {
                out.push_str(&format!("            {rust_field},\n"));
            }
        } else {
            out.push_str(&format!("            {rust_field}: None,\n"));
        }
    }
    out.push_str("            additional_properties_: ::std::collections::BTreeMap::new(),\n");
    out.push_str("        }\n    }\n}\n\n");
    Ok(out)
}

fn constructor_arg_type(field: &Field, api_model: &ApiModel) -> Result<String, anyhow::Error> {
    if constructor_takes_into_string(&field.data_type) {
        Ok("impl Into<String>".into())
    } else {
        rust_decl_type(&field.data_type, api_model)
    }
}

fn constructor_takes_into_string(data_type: &DataType) -> bool {
    match data_type {
        DataType::Primitive(
            PrimitiveType::String
            | PrimitiveType::Secret
            | PrimitiveType::DateTime
            | PrimitiveType::Uri,
        ) => true,
        DataType::Boxed(inner) => constructor_takes_into_string(inner),
        _ => false,
    }
}

fn discriminator_values(structure: &Structure, api_model: &ApiModel) -> Vec<(String, String)> {
    let mut values = Vec::new();
    for parent in api_model.structs.values() {
        let Some(discriminator) = &parent.discriminator else {
            continue;
        };
        for (wire, target) in &discriminator.mapping {
            if target == &structure.full_name {
                values.push((discriminator.property_name.clone(), wire.clone()));
            }
        }
    }
    values
}

fn resolve_field(
    field: &Field,
    api_model: &ApiModel,
    seen_rust: &mut BTreeSet<String>,
    seen_wire: &mut BTreeSet<String>,
) -> Result<ResolvedField, anyhow::Error> {
    let rust_name = rust_field_name(&field.name);
    if !seen_rust.insert(rust_name.clone()) {
        anyhow::bail!("Normalized field collision '{}'", field.name);
    }
    if !seen_wire.insert(field.name.clone()) {
        anyhow::bail!("Wire field collision '{}'", field.name);
    }
    let decl_type = rust_decl_type(&field.data_type, api_model)?;
    let (inner, optional) = strip_one_optional(&field.data_type);
    let codec_type = if optional {
        rust_decl_type(inner, api_model)?
    } else {
        decl_type.clone()
    };
    Ok(ResolvedField {
        rust_name,
        wire_name: field.name.clone(),
        decl_type,
        optional,
        codec_type,
        direct_binary: is_direct_binary(inner),
    })
}

fn emit_field_decl(out: &mut String, field: &Field, resolved: &ResolvedField) {
    out.push_str(&docs(&field.description, "    "));
    out.push_str(&format!(
        "    pub {}: {},\n",
        resolved.rust_name, resolved.decl_type
    ));
}

fn midi_field(resolved: &ResolvedField) -> MidiField {
    let mut midi = if resolved.optional {
        MidiField::optional(&resolved.rust_name, &resolved.codec_type)
            .null_as_none()
            .omit_none()
    } else {
        MidiField::required(&resolved.rust_name, &resolved.codec_type)
    };
    if resolved.rust_name != resolved.wire_name {
        midi = midi.rename(&resolved.wire_name);
    }
    if resolved.direct_binary {
        midi = midi.with("::midiserde::with::base64");
    }
    midi
}

fn is_direct_binary(data_type: &DataType) -> bool {
    match data_type {
        DataType::Primitive(PrimitiveType::Binary) => true,
        DataType::Optional(inner) | DataType::Boxed(inner) => is_direct_binary(inner),
        _ => false,
    }
}

fn emit_secret_debug(structure: &Structure, rust_name: &str) -> String {
    let mut out = format!("impl std::fmt::Debug for {rust_name} {{\n");
    out.push_str("    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n");
    out.push_str(&format!("        f.debug_struct(\"{rust_name}\")\n"));
    for field in structure.fields.values() {
        let rust_name = rust_field_name(&field.name);
        if field.secret {
            out.push_str(&format!(
                "            .field(\"{rust_name}\", &\"<redacted>\")\n"
            ));
        } else {
            out.push_str(&format!(
                "            .field(\"{rust_name}\", &self.{rust_name})\n"
            ));
        }
    }
    out.push_str("            .finish_non_exhaustive()\n");
    out.push_str("    }\n}\n\n");
    out
}

/// Render vendor documentation as rustdoc comments that rustdoc will not compile.
pub fn docs(description: &str, indent: &str) -> String {
    if description.trim().is_empty() {
        return String::new();
    }
    let mut out = String::new();
    let mut in_fence = false;
    let mut text_block: Vec<String> = Vec::new();
    let mut list_indents: Vec<usize> = Vec::new();

    for line in description.lines() {
        if fence_info(line).is_some() {
            flush_text_block(&mut out, indent, &mut text_block);
            if in_fence {
                in_fence = false;
                push_doc_line(&mut out, indent, "```");
            } else {
                in_fence = true;
                push_doc_line(&mut out, indent, "```text");
            }
            continue;
        }
        if in_fence {
            push_doc_line(&mut out, indent, line);
            continue;
        }
        if let Some((width, marker, rest)) = list_item(line) {
            flush_text_block(&mut out, indent, &mut text_block);
            if width >= 4 || line.starts_with('\t') {
                let depth = list_depth(&mut list_indents, width);
                let rendered = format!("{}{marker}{rest}", "  ".repeat(depth));
                push_doc_line(&mut out, indent, &rendered);
            } else {
                list_indents.clear();
                if width > 0 {
                    list_indents.push(width);
                }
                push_doc_line(&mut out, indent, line);
            }
            continue;
        }
        if is_indented_code(line) {
            text_block.push(line.to_string());
            continue;
        }
        flush_text_block(&mut out, indent, &mut text_block);
        if !line.trim().is_empty() {
            list_indents.clear();
        }
        if line.trim().is_empty() {
            push_doc_line(&mut out, indent, "");
        } else {
            push_doc_line(&mut out, indent, line);
        }
    }
    flush_text_block(&mut out, indent, &mut text_block);
    if in_fence {
        push_doc_line(&mut out, indent, "```");
    }
    out
}

fn flush_text_block(out: &mut String, indent: &str, block: &mut Vec<String>) {
    if block.is_empty() {
        return;
    }
    push_doc_line(out, indent, "```text");
    for line in block.drain(..) {
        push_doc_line(out, indent, &line);
    }
    push_doc_line(out, indent, "```");
}

fn push_doc_line(out: &mut String, indent: &str, line: &str) {
    if line.is_empty() {
        out.push_str(indent);
        out.push_str("///\n");
    } else {
        out.push_str(indent);
        out.push_str("/// ");
        out.push_str(line);
        out.push('\n');
    }
}

fn fence_info(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let rest = trimmed
        .strip_prefix("```")
        .or_else(|| trimmed.strip_prefix("~~~"))?;
    Some(rest.trim())
}

fn is_indented_code(line: &str) -> bool {
    line.starts_with('\t') || line.starts_with("    ")
}

fn list_item(line: &str) -> Option<(usize, &str, &str)> {
    let (bytes, width) = leading_indent(line);
    let rest = &line[bytes..];
    if let Some(after) = rest.strip_prefix("- ") {
        return Some((width, "- ", after));
    }
    if let Some(after) = rest.strip_prefix("* ") {
        return Some((width, "* ", after));
    }
    if let Some(after) = rest.strip_prefix("+ ") {
        return Some((width, "+ ", after));
    }
    let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 {
        let after_digits = &rest[digits..];
        if let Some(after) = after_digits.strip_prefix(". ") {
            return Some((width, &rest[..digits + 2], after));
        }
    }
    None
}

fn leading_indent(line: &str) -> (usize, usize) {
    let mut bytes = 0;
    let mut width = 0;
    for c in line.chars() {
        match c {
            ' ' => {
                bytes += 1;
                width += 1;
            }
            '\t' => {
                bytes += 1;
                width += 4;
            }
            _ => break,
        }
    }
    (bytes, width)
}

fn list_depth(stack: &mut Vec<usize>, width: usize) -> usize {
    while stack.last().is_some_and(|top| width < *top) {
        stack.pop();
    }
    if stack.last().is_some_and(|top| width > *top) || stack.is_empty() {
        stack.push(width);
    }
    stack.len().saturating_sub(1)
}

pub(crate) fn join_rel(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_string()
    } else {
        format!("{dir}/{name}")
    }
}

fn support_source() -> String {
    r#"//! Shared generated support for binding models.

/// Transparent base64 leaf for map values whose schema is `format: byte`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Base64Bytes(pub Vec<u8>);

impl midiserde::Serialize for Base64Bytes {
    fn begin(&self) -> midiserde::protocol::ser::Fragment<'_> {
        midiserde::with::base64::serialize(&self.0)
    }
}

midiserde::protocol::make_place!(Place);

impl midiserde::protocol::de::Visitor for Place<Base64Bytes> {
    fn string(&mut self, s: &str) -> midiserde::protocol::Result<()> {
        let mut decoded = None;
        {
            let visitor = midiserde::with::base64::begin(&mut decoded);
            visitor.string(s)?;
        }
        self.out = Some(Base64Bytes(
            decoded.ok_or(midiserde::protocol::Error)?,
        ));
        Ok(())
    }
}

impl midiserde::Deserialize for Base64Bytes {
    fn begin(out: &mut Option<Self>) -> &mut dyn midiserde::protocol::de::Visitor {
        Place::new(out)
    }
}
"#
    .into()
}

#[cfg(test)]
mod tests {
    use super::docs;

    #[test]
    fn docs_keep_urls_and_avoid_compilable_blocks() {
        let rendered = docs(
            "See file:///path\n\n    - nested item\n\n```\nlet x = 1;\n```\n\n  ``` #!/bin/sh\necho hi\n  ```\n\n```rust\nfn compiled() {}\n```\n\n~~~\nlet y = 2;\n~~~\n",
            "    ",
        );
        assert!(rendered.contains("file:///path"), "{rendered}");
        assert!(!rendered.contains("file:// /path"), "{rendered}");
        assert!(rendered.contains("```text"), "{rendered}");
        assert!(!rendered.contains("#!/bin/sh"), "{rendered}");
        assert!(!rendered.contains("```rust"), "{rendered}");
        assert!(!rendered.contains("~~~"), "{rendered}");
        assert!(!rendered.contains("///     - nested"), "{rendered}");
        for line in rendered.lines() {
            let content = line.trim_start().strip_prefix("///").unwrap_or(line);
            let content = content.strip_prefix(' ').unwrap_or(content);
            assert!(
                !content.starts_with("    ") && !content.starts_with('\t'),
                "indented doctest line: {line}"
            );
        }
    }

    #[test]
    fn docs_tab_indented_list_with_non_ascii_does_not_panic() {
        let rendered = docs("\t- café\n", "    ");
        assert!(rendered.contains("- café"), "{rendered}");
    }
}
