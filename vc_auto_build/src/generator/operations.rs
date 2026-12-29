//! Emit API structs, operation methods and options structs.

use std::collections::BTreeSet;

use crate::auto_model::loader::module_tree::safe_module_name;
use crate::auto_model::model::{
    ApiModel, DataType, Field, Interface, Module, Operation, Parameter, ParameterLocation,
    PrimitiveType, RequestBody,
};
use crate::generator::emit::docs;
use crate::generator::names::{
    is_binary_leaf, operation_arg_name, operation_method_name, options_type_name, rust_decl_type,
    rust_field_name, rust_type_name, strip_one_optional,
};

pub fn emit_api_file(api_model: &ApiModel, module: &Module) -> Result<String, anyhow::Error> {
    let mut out = String::from("// Auto-generated API structs\n\n");
    let mut tags: Vec<_> = module.interfaces.keys().cloned().collect();
    tags.sort();
    for tag in tags {
        let interface = api_model
            .interfaces
            .get(&tag)
            .ok_or_else(|| anyhow::anyhow!("Module interface '{tag}' missing from model"))?;
        out.push_str(&emit_interface(api_model, interface)?);
    }
    Ok(out)
}

pub fn emit_options_file(
    api_model: &ApiModel,
    module: &Module,
    rel_dir: &str,
) -> Result<String, anyhow::Error> {
    let mut out = String::from("// Auto-generated operation options\n\n");
    let mut emitted = BTreeSet::new();
    for interface in api_model.interfaces.values() {
        if options_rel_dir(&interface.name) != rel_dir {
            continue;
        }
        let mut methods: Vec<_> = interface
            .operations
            .values()
            .filter(|op| operation_has_options(op))
            .collect();
        methods.sort_by_key(|op| method_ident(&interface.name, &op.id));
        for operation in methods {
            let method = method_ident(&interface.name, &operation.id);
            let options_name = format!("{}Options", options_type_name(&method));
            if !module.options.values().any(|name| name == &options_name) {
                anyhow::bail!(
                    "Options struct '{options_name}' for '{}' is missing from the module tree",
                    operation.id
                );
            }
            if !emitted.insert(options_name.clone()) {
                anyhow::bail!(
                    "Two methods of '{}' produce options struct '{options_name}'",
                    interface.name
                );
            }
            out.push_str(&emit_options_struct(
                api_model,
                interface,
                operation,
                &options_name,
            )?);
        }
    }
    if emitted.len() != module.options.len() {
        anyhow::bail!(
            "Options module '{rel_dir}' has {} registered structs but emitted {}",
            module.options.len(),
            emitted.len()
        );
    }
    Ok(out)
}

fn emit_interface(api_model: &ApiModel, interface: &Interface) -> Result<String, anyhow::Error> {
    let rust_name = rust_type_name(&interface.name);
    let mut out = String::new();
    let mut tag_docs = interface.description.clone();
    if !tag_docs.is_empty() {
        tag_docs.push_str("\n\n");
    }
    tag_docs.push_str(
        "Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).",
    );
    out.push_str(&docs(&tag_docs, ""));
    out.push_str("#[derive(Clone, Debug)]\n");
    out.push_str(&format!(
        "pub struct {rust_name}<C = crate::core::Client> {{ client: C }}\n\n"
    ));
    out.push_str(&format!(
        "impl<C: crate::core::Execute> {rust_name}<C> {{\n"
    ));
    out.push_str("    pub fn new(client: &C) -> Self { Self { client: client.clone() } }\n");

    let mut methods: Vec<_> = interface.operations.values().collect();
    methods.sort_by_key(|op| method_ident(&interface.name, &op.id));
    let mut seen = BTreeSet::new();
    for operation in methods {
        let method = method_ident(&interface.name, &operation.id);
        if method == "new" {
            anyhow::bail!("Operation '{}' is named 'new'", operation.id);
        }
        if !seen.insert(method.clone()) {
            anyhow::bail!(
                "Two methods of '{}' get the same name '{method}'",
                interface.name
            );
        }
        out.push('\n');
        out.push_str(&emit_method(api_model, interface, operation)?);
    }
    out.push_str("}\n\n");
    Ok(out)
}

fn emit_method(
    api_model: &ApiModel,
    interface: &Interface,
    operation: &Operation,
) -> Result<String, anyhow::Error> {
    let plan = plan_operation(api_model, interface, operation)?;
    let mut out = String::new();
    out.push_str(&docs(&method_docs(operation, &plan), "    "));
    if operation.deprecated {
        out.push_str("    #[deprecated]\n");
    }
    out.push_str(&format!("    pub fn {}(", plan.rust_method));
    let mut args = Vec::new();
    args.push("&self".to_string());
    for arg in &plan.positional {
        args.push(format!("{}: {}", arg.rust_name, arg.ty));
    }
    if let Some(options) = &plan.options_type {
        args.push(format!("options: &{options}"));
    }
    if args.len() <= 2 && plan.positional.iter().all(|a| a.ty.len() < 40) {
        out.push_str(&args.join(", "));
        out.push(')');
    } else {
        out.push('\n');
        for arg in &args {
            out.push_str(&format!("        {arg},\n"));
        }
        out.push_str("    )");
    }
    out.push_str(&format!(" -> C::Output<{}> {{\n", plan.output_ty));
    out.push_str("        self.client.execute(\n");
    out.push_str(&format!(
        "            crate::core::op({}, {:?})",
        http_method(&operation.method)?,
        plan.template
    ));
    for call in &plan.builder_calls {
        out.push('\n');
        out.push_str(&format!("                .{call}"));
    }
    out.push_str(&format!("\n                .{},\n", plan.finish));
    out.push_str("        )\n");
    out.push_str("    }\n");
    Ok(out)
}

fn emit_options_struct(
    api_model: &ApiModel,
    interface: &Interface,
    operation: &Operation,
    options_name: &str,
) -> Result<String, anyhow::Error> {
    let plan = plan_operation(api_model, interface, operation)?;
    let mut out = String::new();
    out.push_str(&docs(
        &format!(
            "Optional inputs of [`{}::{}`].",
            rust_type_name(&interface.name),
            plan.rust_method
        ),
        "",
    ));
    out.push_str("#[derive(Debug, Default)]\n");
    out.push_str(&format!("pub struct {options_name} {{\n"));
    let mut seen = BTreeSet::new();
    for member in &plan.options {
        if member.secret {
            anyhow::bail!(
                "Operation '{}' options member '{}' is a secret",
                operation.id,
                member.wire_name
            );
        }
        if !seen.insert(member.rust_name.clone()) {
            anyhow::bail!(
                "Operation '{}' has two options members named '{}'",
                operation.id,
                member.rust_name
            );
        }
        out.push_str(&docs(&member.description, "    "));
        out.push_str(&format!("    pub {}: {},\n", member.rust_name, member.ty));
    }
    out.push_str("}\n\n");
    Ok(out)
}

struct Plan {
    rust_method: String,
    template: String,
    positional: Vec<Arg>,
    options: Vec<Arg>,
    options_type: Option<String>,
    builder_calls: Vec<String>,
    output_ty: String,
    finish: &'static str,
    param_docs: Vec<(String, String)>,
    body_doc: Option<(String, String)>,
}

struct Arg {
    rust_name: String,
    wire_name: String,
    ty: String,
    description: String,
    secret: bool,
    kind: MemberKind,
}

#[derive(Clone, Copy)]
enum MemberKind {
    Query,
    Header,
    Inline,
}

fn plan_operation(
    api_model: &ApiModel,
    interface: &Interface,
    operation: &Operation,
) -> Result<Plan, anyhow::Error> {
    let rust_method = rust_field_name(&method_ident(&interface.name, &operation.id));
    let template = request_template(operation);
    let mut positional = Vec::new();
    let mut options = Vec::new();
    let mut builder_calls = Vec::new();
    let mut param_docs = Vec::new();
    let mut used_args = BTreeSet::new();
    let mut query_keys = BTreeSet::new();

    for name in path_placeholders(&operation.path) {
        let parameter = operation.parameters.get(&name).ok_or_else(|| {
            anyhow::anyhow!(
                "Operation '{}' is missing path parameter '{name}'",
                operation.id
            )
        })?;
        let arg = positional_parameter(api_model, operation, parameter)?;
        check_arg_name(operation, &arg.rust_name, false, false)?;
        if !used_args.insert(arg.rust_name.clone()) {
            anyhow::bail!(
                "Operation '{}' has two arguments named '{}'",
                operation.id,
                arg.rust_name
            );
        }
        builder_calls.push(format!("path(&{})", arg.rust_name));
        param_docs.push((arg.rust_name.clone(), parameter.description.clone()));
        positional.push(arg);
    }

    for parameter in operation.parameters.values() {
        if parameter.location != ParameterLocation::Query {
            continue;
        }
        collect_query_keys(api_model, operation, parameter, &mut query_keys)?;
        let (_inner, optional) = strip_one_optional(&parameter.data_type);
        if optional {
            options.push(options_parameter(api_model, parameter)?);
        } else {
            let arg = positional_parameter(api_model, operation, parameter)?;
            check_arg_name(operation, &arg.rust_name, false, false)?;
            if !used_args.insert(arg.rust_name.clone()) {
                anyhow::bail!(
                    "Operation '{}' has two arguments named '{}'",
                    operation.id,
                    arg.rust_name
                );
            }
            builder_calls.push(format!("query({:?}, &{})", parameter.name, arg.rust_name));
            param_docs.push((arg.rust_name.clone(), parameter.description.clone()));
            positional.push(arg);
        }
    }

    for parameter in operation.parameters.values() {
        if parameter.location != ParameterLocation::Header {
            continue;
        }
        let (_inner, optional) = strip_one_optional(&parameter.data_type);
        if optional {
            options.push(options_parameter(api_model, parameter)?);
        } else {
            anyhow::bail!(
                "Operation '{}' has required header '{}'",
                operation.id,
                parameter.name
            );
        }
    }

    let mut body_doc = None;
    match &operation.request_body {
        Some(RequestBody::Inline { members, .. }) => {
            for field in members.values() {
                let (_inner, optional) = strip_one_optional(&field.data_type);
                if optional {
                    options.push(options_field(api_model, field)?);
                } else {
                    let arg = positional_field(api_model, field)?;
                    check_arg_name(operation, &arg.rust_name, false, false)?;
                    if !used_args.insert(arg.rust_name.clone()) {
                        anyhow::bail!(
                            "Operation '{}' has two arguments named '{}'",
                            operation.id,
                            arg.rust_name
                        );
                    }
                    builder_calls.push(format!("field({:?}, &{})", field.name, arg.rust_name));
                    param_docs.push((arg.rust_name.clone(), field.description.clone()));
                    positional.push(arg);
                }
            }
        }
        Some(RequestBody::Json {
            data_type,
            description,
        }) => {
            let arg = body_arg(api_model, data_type)?;
            check_arg_name(operation, "body", true, false)?;
            if !used_args.insert("body".into()) {
                anyhow::bail!(
                    "Operation '{}' has two arguments named 'body'",
                    operation.id
                );
            }
            builder_calls.push("body(&body)".into());
            body_doc = Some(("body".into(), description.clone()));
            positional.push(arg);
        }
        Some(RequestBody::Form {
            data_type,
            description,
        }) => {
            let arg = body_arg(api_model, data_type)?;
            if !used_args.insert("body".into()) {
                anyhow::bail!(
                    "Operation '{}' has two arguments named 'body'",
                    operation.id
                );
            }
            builder_calls.push("form(body)".into());
            body_doc = Some(("body".into(), description.clone()));
            positional.push(arg);
        }
        None => {}
    }

    let options_type = if options.is_empty() {
        None
    } else {
        let name = format!(
            "{}Options",
            options_type_name(&method_ident(&interface.name, &operation.id))
        );
        let module = options_rust_path(&interface.name);
        Some(format!("{module}::{name}"))
    };

    if options_type.is_some() {
        check_arg_name(operation, "options", false, true)?;
        if !used_args.insert("options".into()) {
            anyhow::bail!(
                "Operation '{}' has two arguments named 'options'",
                operation.id
            );
        }
        for member in &options {
            match member.kind {
                MemberKind::Query => builder_calls.push(format!(
                    "query({:?}, &options.{})",
                    member.wire_name, member.rust_name
                )),
                MemberKind::Header => builder_calls.push(format!(
                    "header({:?}, &options.{})",
                    member.wire_name, member.rust_name
                )),
                MemberKind::Inline => builder_calls.push(format!(
                    "field({:?}, &options.{})",
                    member.wire_name, member.rust_name
                )),
            }
        }
    }

    let (output_ty, finish) = match &operation.output {
        Some(output) => (operation_decl_type(output, api_model)?, "json()"),
        None => ("()".into(), "empty()"),
    };

    Ok(Plan {
        rust_method,
        template,
        positional,
        options,
        options_type,
        builder_calls,
        output_ty,
        finish,
        param_docs,
        body_doc,
    })
}

fn positional_parameter(
    api_model: &ApiModel,
    operation: &Operation,
    parameter: &Parameter,
) -> Result<Arg, anyhow::Error> {
    let _ = operation;
    Ok(Arg {
        rust_name: operation_arg_name(&parameter.name),
        wire_name: parameter.name.clone(),
        ty: positional_type(&parameter.data_type, api_model)?,
        description: parameter.description.clone(),
        secret: type_is_secret(&parameter.data_type),
        kind: MemberKind::Inline,
    })
}

fn options_parameter(api_model: &ApiModel, parameter: &Parameter) -> Result<Arg, anyhow::Error> {
    Ok(Arg {
        rust_name: operation_arg_name(&parameter.name),
        wire_name: parameter.name.clone(),
        ty: options_type(&parameter.data_type, api_model, false)?,
        description: parameter.description.clone(),
        secret: type_is_secret(&parameter.data_type),
        kind: parameter_kind(parameter)?,
    })
}

fn positional_field(api_model: &ApiModel, field: &Field) -> Result<Arg, anyhow::Error> {
    Ok(Arg {
        rust_name: operation_arg_name(&field.name),
        wire_name: field.name.clone(),
        ty: positional_type(&field.data_type, api_model)?,
        description: field.description.clone(),
        secret: field.secret,
        kind: MemberKind::Inline,
    })
}

fn options_field(api_model: &ApiModel, field: &Field) -> Result<Arg, anyhow::Error> {
    Ok(Arg {
        rust_name: operation_arg_name(&field.name),
        wire_name: field.name.clone(),
        ty: options_type(&field.data_type, api_model, true)?,
        description: field.description.clone(),
        secret: field.secret,
        kind: MemberKind::Inline,
    })
}

fn parameter_kind(parameter: &Parameter) -> Result<MemberKind, anyhow::Error> {
    match parameter.location {
        ParameterLocation::Query => Ok(MemberKind::Query),
        ParameterLocation::Header => Ok(MemberKind::Header),
        ParameterLocation::Path => anyhow::bail!(
            "Path parameter '{}' cannot be an options member",
            parameter.name
        ),
    }
}

fn body_arg(api_model: &ApiModel, data_type: &DataType) -> Result<Arg, anyhow::Error> {
    let (inner, optional) = strip_one_optional(data_type);
    let base = body_ref_type(inner, api_model)?;
    Ok(Arg {
        rust_name: "body".into(),
        wire_name: "body".into(),
        ty: if optional {
            format!("Option<{base}>")
        } else {
            base
        },
        description: String::new(),
        secret: type_is_secret(data_type),
        kind: MemberKind::Inline,
    })
}

fn positional_type(data_type: &DataType, api_model: &ApiModel) -> Result<String, anyhow::Error> {
    let (inner, optional) = strip_one_optional(data_type);
    if optional {
        anyhow::bail!("Positional input has optional type");
    }
    match inner {
        DataType::Primitive(
            PrimitiveType::String
            | PrimitiveType::Secret
            | PrimitiveType::DateTime
            | PrimitiveType::Uri,
        ) => Ok("&str".into()),
        DataType::Primitive(PrimitiveType::Boolean) => Ok("bool".into()),
        DataType::Primitive(PrimitiveType::Long) => Ok("i64".into()),
        DataType::Primitive(PrimitiveType::Double) => Ok("f64".into()),
        DataType::Primitive(PrimitiveType::Binary) => {
            Ok("&crate::api::support_::Base64Bytes".into())
        }
        DataType::Array(item) | DataType::Set(item) => {
            Ok(format!("&[{}]", collection_item_type(item, api_model)?))
        }
        DataType::Map(_) | DataType::Enum(_) | DataType::Object(_) => {
            Ok(format!("&{}", rust_decl_type(inner, api_model)?))
        }
        DataType::Optional(_) | DataType::Boxed(_) => positional_type(inner, api_model),
        other => Ok(format!("&{}", rust_decl_type(other, api_model)?)),
    }
}

fn options_type(
    data_type: &DataType,
    api_model: &ApiModel,
    inline: bool,
) -> Result<String, anyhow::Error> {
    let (inner, _) = strip_one_optional(data_type);
    match inner {
        DataType::Array(item) | DataType::Set(item) if !inline => {
            Ok(format!("Vec<{}>", collection_item_type(item, api_model)?))
        }
        DataType::Primitive(PrimitiveType::Binary) => {
            Ok("Option<crate::api::support_::Base64Bytes>".into())
        }
        _ => Ok(format!(
            "Option<{}>",
            operation_decl_type(inner, api_model)?
        )),
    }
}

fn body_ref_type(data_type: &DataType, api_model: &ApiModel) -> Result<String, anyhow::Error> {
    match data_type {
        DataType::Primitive(
            PrimitiveType::String
            | PrimitiveType::Secret
            | PrimitiveType::DateTime
            | PrimitiveType::Uri,
        ) => Ok("&str".into()),
        DataType::Primitive(PrimitiveType::Binary) => {
            Ok("&crate::api::support_::Base64Bytes".into())
        }
        DataType::Array(item) | DataType::Set(item) => {
            Ok(format!("&[{}]", collection_item_type(item, api_model)?))
        }
        other => Ok(format!("&{}", operation_decl_type(other, api_model)?)),
    }
}

fn operation_decl_type(
    data_type: &DataType,
    api_model: &ApiModel,
) -> Result<String, anyhow::Error> {
    if is_binary_leaf(data_type) {
        return Ok("crate::api::support_::Base64Bytes".into());
    }
    match data_type {
        DataType::Optional(inner) if is_binary_leaf(inner) => {
            Ok("Option<crate::api::support_::Base64Bytes>".into())
        }
        DataType::Array(inner) | DataType::Set(inner) => {
            Ok(format!("Vec<{}>", collection_item_type(inner, api_model)?))
        }
        DataType::Map(inner) => Ok(format!(
            "::std::collections::BTreeMap<String, {}>",
            collection_item_type(inner, api_model)?
        )),
        DataType::Optional(inner) => Ok(format!(
            "Option<{}>",
            operation_decl_type(inner, api_model)?
        )),
        other => rust_decl_type(other, api_model),
    }
}

fn collection_item_type(inner: &DataType, api_model: &ApiModel) -> Result<String, anyhow::Error> {
    if is_binary_leaf(inner) {
        Ok("crate::api::support_::Base64Bytes".into())
    } else if let DataType::Optional(nested) = inner {
        if is_binary_leaf(nested) {
            Ok("Option<crate::api::support_::Base64Bytes>".into())
        } else {
            operation_decl_type(inner, api_model)
        }
    } else {
        operation_decl_type(inner, api_model)
    }
}

fn collect_query_keys(
    api_model: &ApiModel,
    operation: &Operation,
    parameter: &Parameter,
    keys: &mut BTreeSet<String>,
) -> Result<(), anyhow::Error> {
    let (inner, _) = strip_one_optional(&parameter.data_type);
    if let DataType::Object(name) = inner {
        let structure = api_model.structs.get(name).ok_or_else(|| {
            anyhow::anyhow!(
                "Operation '{}' query object '{}' is missing",
                operation.id,
                name
            )
        })?;
        for field in structure.fields.values() {
            if !is_scalar_query_member(&field.data_type) {
                anyhow::bail!(
                    "Operation '{}' query object '{}' member '{}' is not a scalar",
                    operation.id,
                    name,
                    field.name
                );
            }
            if !keys.insert(field.name.clone()) {
                anyhow::bail!(
                    "Operation '{}' has two query inputs that produce key '{}'",
                    operation.id,
                    field.name
                );
            }
        }
        Ok(())
    } else if keys.insert(parameter.name.clone()) {
        Ok(())
    } else {
        anyhow::bail!(
            "Operation '{}' has two query inputs that produce key '{}'",
            operation.id,
            parameter.name
        )
    }
}

fn is_scalar_query_member(data_type: &DataType) -> bool {
    match data_type {
        DataType::Primitive(_) | DataType::Enum(_) => true,
        DataType::Optional(inner) | DataType::Boxed(inner) => is_scalar_query_member(inner),
        _ => false,
    }
}

fn check_arg_name(
    operation: &Operation,
    name: &str,
    is_body: bool,
    is_options: bool,
) -> Result<(), anyhow::Error> {
    let bare = name.trim_start_matches("r#");
    if bare == "self" || bare == "self_" {
        anyhow::bail!("Operation '{}' has an argument named 'self'", operation.id);
    }
    if bare == "body" && !is_body {
        anyhow::bail!(
            "Operation '{}' has an argument named 'body' that is not the body",
            operation.id
        );
    }
    if bare == "options" && !is_options {
        anyhow::bail!(
            "Operation '{}' has an argument named 'options' that is not the options struct",
            operation.id
        );
    }
    Ok(())
}

const API_RELEASE_MARK: &str = "requires additional `api_release` request parameter";

const API_RELEASE_NOTE: &str = "\
Requires a client with an API release: see `Client::with_api_release`.
The operation fails with `INVALID_ARGUMENT` without one.";

fn method_docs(operation: &Operation, plan: &Plan) -> String {
    let mut out = String::new();
    if !operation.description.trim().is_empty() {
        out.push_str(operation.description.trim());
        out.push_str("\n\n");
    }
    out.push_str(&format!(
        "`{} /api{}`\n\nOperation ID: `{}`",
        operation.method, operation.path, operation.id
    ));
    if !plan.param_docs.is_empty() || plan.body_doc.is_some() {
        out.push_str("\n\n## Parameters:\n");
        for (name, description) in &plan.param_docs {
            out.push_str(&format!("\n### {name}\n"));
            if !description.trim().is_empty() {
                out.push_str(description.trim());
                out.push('\n');
            }
        }
        if let Some((name, description)) = &plan.body_doc {
            out.push_str(&format!("\n### {name}\n"));
            if !description.trim().is_empty() {
                out.push_str(description.trim());
                out.push('\n');
            }
        }
    }
    let returns = operation.output_description.trim();
    if !returns.is_empty() && returns != "Success!" {
        out.push_str("\n\n## Returns:\n\n");
        out.push_str(returns);
        out.push('\n');
    }
    if !operation.errors.is_empty() {
        out.push_str("\n\n## Errors:\n");
        for error in &operation.errors {
            out.push_str(&format!(
                "\n***{} {}***: {}\n",
                error.status,
                error.schema,
                error.description.trim()
            ));
        }
    }
    if operation.description.contains(API_RELEASE_MARK) {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        if !out.ends_with("\n\n") {
            out.push('\n');
        }
        out.push_str(API_RELEASE_NOTE);
        out.push('\n');
    }
    out
}

fn request_template(operation: &Operation) -> String {
    let Some((base, query)) = operation.path.split_once('?') else {
        return operation.path.clone();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|part| {
            if part.contains('=') {
                true
            } else {
                !operation.parameters.contains_key(*part)
            }
        })
        .collect();
    if kept.is_empty() {
        base.to_string()
    } else {
        format!("{base}?{}", kept.join("&"))
    }
}

fn path_placeholders(path: &str) -> Vec<String> {
    let path_only = path.split('?').next().unwrap_or(path);
    let mut names = Vec::new();
    let mut rest = path_only;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            break;
        };
        names.push(after[..close].to_string());
        rest = &after[close + 1..];
    }
    names
}

fn http_method(method: &str) -> Result<&'static str, anyhow::Error> {
    Ok(match method {
        "GET" => "crate::core::Method::Get",
        "POST" => "crate::core::Method::Post",
        "PUT" => "crate::core::Method::Put",
        "PATCH" => "crate::core::Method::Patch",
        "DELETE" => "crate::core::Method::Delete",
        other => anyhow::bail!("Unsupported method {other}"),
    })
}

fn method_ident(tag: &str, operation_id: &str) -> String {
    operation_method_name(tag, operation_id)
}

fn options_rel_dir(tag: &str) -> String {
    let mut parts = crate::generator::names::module_path_for(tag);
    let short = tag.split('.').last().unwrap_or(tag);
    parts.push(safe_module_name(short));
    parts.join("/")
}

fn options_rust_path(tag: &str) -> String {
    format!("crate::api::{}", options_rel_dir(tag).replace('/', "::"))
}

fn operation_has_options(operation: &Operation) -> bool {
    let optional_param = operation.parameters.values().any(|parameter| {
        matches!(
            parameter.location,
            ParameterLocation::Query | ParameterLocation::Header
        ) && matches!(parameter.data_type, DataType::Optional(_))
    });
    let optional_inline = match &operation.request_body {
        Some(RequestBody::Inline { members, .. }) => members
            .values()
            .any(|field| matches!(field.data_type, DataType::Optional(_))),
        _ => false,
    };
    optional_param || optional_inline
}

fn type_is_secret(data_type: &DataType) -> bool {
    match data_type {
        DataType::Primitive(PrimitiveType::Secret) => true,
        DataType::Optional(inner)
        | DataType::Boxed(inner)
        | DataType::Array(inner)
        | DataType::Set(inner)
        | DataType::Map(inner) => type_is_secret(inner),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::PathBuf;

    use crate::auto_model::model::ApiModel;

    use super::{API_RELEASE_NOTE, method_docs, plan_operation};

    #[test]
    fn api_release_paragraph_is_only_on_the_two_environment_browser_gets() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/vcenter.json");
        let openapi: openapi30::OpenAPI =
            serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let model = ApiModel::try_from(openapi).unwrap();
        let mut found = BTreeSet::new();
        for interface in model.interfaces.values() {
            for operation in interface.operations.values() {
                let plan = plan_operation(&model, interface, operation).unwrap();
                let docs = method_docs(operation, &plan);
                if docs.contains(API_RELEASE_NOTE) {
                    assert!(
                        docs.ends_with(&format!("\n\n{API_RELEASE_NOTE}\n")),
                        "{} note is not its own trailing paragraph",
                        operation.id
                    );
                    found.insert(operation.id.clone());
                }
            }
        }
        assert_eq!(
            found,
            BTreeSet::from([
                "Vcenter.EnvironmentBrowser.ConfigOptions_get".to_string(),
                "Vcenter.EnvironmentBrowser.ConfigTargets_get".to_string(),
            ])
        );
    }
}
