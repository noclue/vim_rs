//! Emit the read-only sweep driver for `vc_sweep`.

use std::collections::{BTreeMap, BTreeSet};

use crate::auto_model::model::{
    ApiModel, DataType, Interface, Operation, ParameterLocation, PrimitiveType, RequestBody,
    Structure,
};
use crate::generator::emit::EmittedTree;
use crate::generator::names::{
    module_path_for, operation_method_name, rust_field_name, rust_type_name,
};

pub const SWEEP_EXCLUDED: &[(&str, &str)] = &[(
    "Vcenter.Identity.Broker.Tenants.OperatorClient_get",
    "returns a live operator token",
)];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdKind {
    VecString,
    NamedField,
    IdField,
    MapKeys,
    Items,
}

#[derive(Debug, Clone, Default)]
pub struct SweepStats {
    pub gets: usize,
    pub level1_paired: usize,
    pub level2_paired: usize,
    pub vec_string: usize,
    pub named_field: usize,
    pub id_field: usize,
    pub map_keys: usize,
    pub items: usize,
    pub unusable: usize,
    pub level1_called: usize,
    pub level2_called: usize,
    pub named_field_called: usize,
    pub calls: usize,
    pub lists: usize,
    pub not_covered: BTreeMap<String, usize>,
}

#[derive(Clone)]
struct GetOp<'a> {
    interface: &'a Interface,
    operation: &'a Operation,
}

#[derive(Debug, Clone)]
enum Decision {
    CallLevel1 {
        has_options: bool,
    },
    CallLevel2 {
        list_id: String,
        extract: String,
        has_options: bool,
        id_kind: IdKind,
    },
    NotCovered {
        reason: String,
    },
}

#[derive(Debug, Clone)]
struct PlannedGet {
    id: String,
    stub: String,
    method: String,
    decision: Decision,
}

pub fn emit_sweep(api_model: &ApiModel) -> Result<EmittedTree, anyhow::Error> {
    let planned = plan_gets(api_model)?;
    let source = emit_run(&planned)?;
    let mut files = BTreeMap::new();
    files.insert("mod.rs".into(), source);
    Ok(EmittedTree {
        files,
        symbols: BTreeMap::new(),
    })
}

pub fn sweep_stats(api_model: &ApiModel) -> Result<SweepStats, anyhow::Error> {
    let planned = plan_gets(api_model)?;
    Ok(stats_from_plan(api_model, &planned))
}

pub fn planned_source(api_model: &ApiModel) -> Result<String, anyhow::Error> {
    let planned = plan_gets(api_model)?;
    emit_run(&planned)
}

fn plan_gets(api_model: &ApiModel) -> Result<Vec<PlannedGet>, anyhow::Error> {
    let gets = collect_gets(api_model);
    let mut level1_by_path: BTreeMap<String, &GetOp> = BTreeMap::new();
    for get in &gets {
        if required_inputs(get.operation).is_empty() {
            let path = path_only(&get.operation.path);
            if level1_by_path.insert(path.to_string(), get).is_some() {
                anyhow::bail!("Two input-free GETs share path '{path}'");
            }
        }
    }

    let mut planned = Vec::new();
    for get in &gets {
        planned.push(plan_one(api_model, get, &level1_by_path)?);
    }
    planned.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(planned)
}

fn collect_gets(api_model: &ApiModel) -> Vec<GetOp<'_>> {
    let mut gets = Vec::new();
    for interface in api_model.interfaces.values() {
        for operation in interface.operations.values() {
            if operation.method == "GET" {
                gets.push(GetOp {
                    interface,
                    operation,
                });
            }
        }
    }
    gets.sort_by(|a, b| a.operation.id.cmp(&b.operation.id));
    gets
}

fn plan_one(
    api_model: &ApiModel,
    get: &GetOp,
    level1_by_path: &BTreeMap<String, &GetOp>,
) -> Result<PlannedGet, anyhow::Error> {
    let operation = get.operation;
    let stub = stub_path(&get.interface.name);
    let method = rust_field_name(&operation_method_name(&get.interface.name, &operation.id));
    let has_options = operation_has_options(operation);
    let decision = classify(api_model, get, level1_by_path, has_options)?;
    Ok(PlannedGet {
        id: operation.id.clone(),
        stub,
        method,
        decision,
    })
}

fn classify(
    api_model: &ApiModel,
    get: &GetOp,
    level1_by_path: &BTreeMap<String, &GetOp>,
    has_options: bool,
) -> Result<Decision, anyhow::Error> {
    let operation = get.operation;
    if is_task(operation) {
        return Ok(Decision::NotCovered {
            reason: "starts a task".into(),
        });
    }
    if let Some((_, reason)) = SWEEP_EXCLUDED.iter().find(|(id, _)| *id == operation.id) {
        return Ok(Decision::NotCovered {
            reason: format!("excluded: {reason}"),
        });
    }
    if operation.request_body.is_some() {
        return Ok(Decision::NotCovered {
            reason: "needs a request body".into(),
        });
    }
    if has_required_query(operation) {
        return Ok(Decision::NotCovered {
            reason: "needs a required query parameter".into(),
        });
    }
    let placeholders = path_placeholders(&operation.path);
    if placeholders.len() >= 2 {
        return Ok(Decision::NotCovered {
            reason: "needs 2 or more path parameters".into(),
        });
    }
    if placeholders.is_empty() {
        if has_options && !options_have_default() {
            return Ok(Decision::NotCovered {
                reason: "options type has no Default".into(),
            });
        }
        return Ok(Decision::CallLevel1 { has_options });
    }

    let param = &placeholders[0];
    let prefix = prefix_before_param(&operation.path, param);
    let Some(list) = level1_by_path.get(&prefix) else {
        return Ok(Decision::NotCovered {
            reason: format!("no input-free list at {prefix}"),
        });
    };
    if is_task(list.operation)
        || SWEEP_EXCLUDED
            .iter()
            .any(|(id, _)| *id == list.operation.id)
    {
        return Ok(Decision::NotCovered {
            reason: format!("no input-free list at {prefix}"),
        });
    }

    match id_source(api_model, list.operation.output.as_ref(), param)? {
        IdMatch::Unusable => Ok(Decision::NotCovered {
            reason: "list result has no usable ID".into(),
        }),
        IdMatch::NotString => Ok(Decision::NotCovered {
            reason: "ID is not a string".into(),
        }),
        IdMatch::Usable { extract, kind } => {
            if has_options && !options_have_default() {
                return Ok(Decision::NotCovered {
                    reason: "options type has no Default".into(),
                });
            }
            Ok(Decision::CallLevel2 {
                list_id: list.operation.id.clone(),
                extract,
                has_options,
                id_kind: kind,
            })
        }
    }
}

fn options_have_default() -> bool {
    // Generated options structs derive Default.
    true
}

enum IdMatch {
    Usable { extract: String, kind: IdKind },
    Unusable,
    NotString,
}

fn id_source(
    api_model: &ApiModel,
    output: Option<&DataType>,
    param: &str,
) -> Result<IdMatch, anyhow::Error> {
    let Some(output) = output else {
        return Ok(IdMatch::Unusable);
    };
    classify_list_type(api_model, output, param, "list")
}

fn classify_list_type(
    api_model: &ApiModel,
    data_type: &DataType,
    param: &str,
    expr: &str,
) -> Result<IdMatch, anyhow::Error> {
    let data_type = unwrap_type(data_type);
    match data_type {
        DataType::Array(inner) | DataType::Set(inner) => {
            classify_vec(api_model, inner, param, expr)
        }
        DataType::Map(_) => Ok(IdMatch::Usable {
            extract: format!("{expr}.keys().map(|k| k.as_str()).collect()"),
            kind: IdKind::MapKeys,
        }),
        DataType::Object(name) => {
            let structure = api_model
                .structs
                .get(name)
                .ok_or_else(|| anyhow::anyhow!("Missing struct '{name}'"))?;
            if let Some(items) = items_field(structure) {
                let items_ty = unwrap_type(&items.data_type);
                if matches!(items_ty, DataType::Array(_) | DataType::Set(_)) {
                    let field = rust_field_name(&items.name);
                    let nested = format!("{expr}.{field}");
                    match classify_list_type(api_model, items_ty, param, &nested)? {
                        IdMatch::Usable { extract, .. } => Ok(IdMatch::Usable {
                            extract,
                            kind: IdKind::Items,
                        }),
                        other => Ok(other),
                    }
                } else {
                    Ok(IdMatch::Unusable)
                }
            } else {
                Ok(IdMatch::Unusable)
            }
        }
        _ => Ok(IdMatch::Unusable),
    }
}

fn classify_vec(
    api_model: &ApiModel,
    inner: &DataType,
    param: &str,
    expr: &str,
) -> Result<IdMatch, anyhow::Error> {
    let inner = unwrap_type(inner);
    if is_string_type(inner) {
        return Ok(IdMatch::Usable {
            extract: format!("{expr}.iter().map(|s| s.as_str()).collect()"),
            kind: IdKind::VecString,
        });
    }
    let DataType::Object(name) = inner else {
        return Ok(IdMatch::Unusable);
    };
    let structure = api_model
        .structs
        .get(name)
        .ok_or_else(|| anyhow::anyhow!("Missing struct '{name}'"))?;
    if let Some(field) = matching_field(structure, param) {
        return field_ids(field, expr, IdKind::NamedField);
    }
    if let Some(field) = structure.fields.values().find(|f| f.name == "id") {
        return field_ids(field, expr, IdKind::IdField);
    }
    Ok(IdMatch::Unusable)
}

fn field_ids(
    field: &crate::auto_model::model::Field,
    expr: &str,
    kind: IdKind,
) -> Result<IdMatch, anyhow::Error> {
    let rust = rust_field_name(&field.name);
    match string_field_kind(&field.data_type) {
        StringField::Required => Ok(IdMatch::Usable {
            extract: format!("{expr}.iter().map(|s| s.{rust}.as_str()).collect()"),
            kind,
        }),
        StringField::Optional => Ok(IdMatch::Usable {
            extract: format!("{expr}.iter().filter_map(|s| s.{rust}.as_deref()).collect()"),
            kind,
        }),
        StringField::NotString => Ok(IdMatch::NotString),
    }
}

enum StringField {
    Required,
    Optional,
    NotString,
}

fn string_field_kind(data_type: &DataType) -> StringField {
    match data_type {
        DataType::Optional(inner) | DataType::Boxed(inner) => match string_field_kind(inner) {
            StringField::Required => StringField::Optional,
            other => other,
        },
        other if is_string_type(other) => StringField::Required,
        _ => StringField::NotString,
    }
}

fn matching_field<'a>(
    structure: &'a Structure,
    param: &str,
) -> Option<&'a crate::auto_model::model::Field> {
    let want = normalize_name(param);
    structure
        .fields
        .values()
        .find(|field| normalize_name(&field.name) == want)
}

fn items_field(structure: &Structure) -> Option<&crate::auto_model::model::Field> {
    structure
        .fields
        .values()
        .find(|field| field.name == "items")
}

fn is_string_type(data_type: &DataType) -> bool {
    matches!(
        unwrap_type(data_type),
        DataType::Primitive(
            PrimitiveType::String
                | PrimitiveType::Secret
                | PrimitiveType::DateTime
                | PrimitiveType::Uri
        )
    )
}

fn unwrap_type(data_type: &DataType) -> &DataType {
    match data_type {
        DataType::Optional(inner) | DataType::Boxed(inner) => unwrap_type(inner),
        other => other,
    }
}

fn normalize_name(name: &str) -> String {
    name.chars()
        .filter(|c| *c != '_' && *c != '-')
        .flat_map(|c| c.to_lowercase())
        .collect()
}

fn required_inputs(operation: &Operation) -> Vec<String> {
    let mut inputs = path_placeholders(&operation.path);
    if has_required_query(operation) {
        inputs.push("query".into());
    }
    if operation.request_body.is_some() {
        inputs.push("body".into());
    }
    inputs
}

fn has_required_query(operation: &Operation) -> bool {
    operation.parameters.values().any(|parameter| {
        parameter.location == ParameterLocation::Query
            && !matches!(parameter.data_type, DataType::Optional(_))
    })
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

fn is_task(operation: &Operation) -> bool {
    operation.id.ends_with("$Task") || operation.path.contains("vmw-task=true")
}

fn path_only(path: &str) -> &str {
    path.split('?').next().unwrap_or(path)
}

fn path_placeholders(path: &str) -> Vec<String> {
    let path_only = path_only(path);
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

fn prefix_before_param(path: &str, param: &str) -> String {
    let path_only = path_only(path);
    let token = format!("/{{{param}}}");
    match path_only.find(&token) {
        Some(idx) => path_only[..idx].to_string(),
        None => path_only.to_string(),
    }
}

fn stub_path(tag: &str) -> String {
    let mut parts = module_path_for(tag);
    parts.push(rust_type_name(tag));
    format!("vc_auto::api::{}", parts.join("::"))
}

fn stats_from_plan(api_model: &ApiModel, planned: &[PlannedGet]) -> SweepStats {
    let mut stats = SweepStats {
        gets: planned.len(),
        ..SweepStats::default()
    };
    let gets = collect_gets(api_model);
    let mut level1_by_path = BTreeMap::new();
    for get in &gets {
        if required_inputs(get.operation).is_empty() {
            stats.level1_paired += 1;
            level1_by_path.insert(path_only(&get.operation.path).to_string(), get);
        }
    }

    for get in &gets {
        let placeholders = path_placeholders(&get.operation.path);
        if placeholders.len() != 1
            || get.operation.request_body.is_some()
            || has_required_query(get.operation)
        {
            continue;
        }
        let prefix = prefix_before_param(&get.operation.path, &placeholders[0]);
        let Some(list) = level1_by_path.get(&prefix) else {
            continue;
        };
        match id_source(api_model, list.operation.output.as_ref(), &placeholders[0]) {
            Ok(IdMatch::Usable { kind, .. }) => {
                stats.level2_paired += 1;
                match kind {
                    IdKind::VecString => stats.vec_string += 1,
                    IdKind::NamedField => stats.named_field += 1,
                    IdKind::IdField => stats.id_field += 1,
                    IdKind::MapKeys => stats.map_keys += 1,
                    IdKind::Items => stats.items += 1,
                }
            }
            Ok(IdMatch::Unusable | IdMatch::NotString) => stats.unusable += 1,
            Err(_) => stats.unusable += 1,
        }
    }

    let mut lists = BTreeSet::new();
    for item in planned {
        match &item.decision {
            Decision::CallLevel1 { .. } => {
                stats.level1_called += 1;
                stats.calls += 1;
            }
            Decision::CallLevel2 {
                list_id, id_kind, ..
            } => {
                stats.level2_called += 1;
                stats.calls += 1;
                lists.insert(list_id.clone());
                if *id_kind == IdKind::NamedField {
                    stats.named_field_called += 1;
                }
            }
            Decision::NotCovered { reason } => {
                *stats.not_covered.entry(reason.clone()).or_insert(0) += 1;
            }
        }
    }
    stats.lists = lists.len();
    stats
}

fn emit_run(planned: &[PlannedGet]) -> Result<String, anyhow::Error> {
    let mut dependents: BTreeMap<String, Vec<&PlannedGet>> = BTreeMap::new();
    for item in planned {
        if let Decision::CallLevel2 { list_id, .. } = &item.decision {
            dependents.entry(list_id.clone()).or_default().push(item);
        }
    }
    for deps in dependents.values_mut() {
        deps.sort_by(|a, b| a.id.cmp(&b.id));
    }

    let mut out = String::from(
        "// Generated read-only sweep\n\n\
         #![allow(deprecated)]\n\
         #![allow(clippy::too_many_lines)]\n\n\
         use crate::probe::Probe;\n\n\
         #[rustfmt::skip]\n\
         pub fn run(p: &mut impl Probe) {\n\
         \x20   let c = vc_auto::SansIo;\n",
    );

    let mut level1: Vec<&PlannedGet> = planned
        .iter()
        .filter(|item| matches!(item.decision, Decision::CallLevel1 { .. }))
        .collect();
    level1.sort_by(|a, b| a.id.cmp(&b.id));

    for item in level1 {
        if let Some(deps) = dependents.get(&item.id) {
            emit_list_block(&mut out, item, deps)?;
        } else {
            emit_simple_call(&mut out, item)?;
        }
    }

    for item in planned {
        if let Decision::NotCovered { reason } = &item.decision {
            out.push_str(&format!(
                "    p.not_covered({:?}, {:?});\n",
                item.id, reason
            ));
        }
    }

    out.push_str("}\n");

    let mut with_id: Vec<&str> = planned
        .iter()
        .filter(|item| matches!(item.decision, Decision::CallLevel2 { .. }))
        .map(|item| item.id.as_str())
        .collect();
    with_id.sort_unstable();
    out.push_str(
        "\n/// Operations called with an ID taken from a list, sorted. A 404 from one of them\n\
         /// can mean the object is gone; from any other operation it means the operation is.\n\
         #[rustfmt::skip]\n\
         pub const WITH_ID: &[&str] = &[\n",
    );
    for id in with_id {
        out.push_str(&format!("    {id:?},\n"));
    }
    out.push_str("];\n");
    Ok(out)
}

fn emit_simple_call(out: &mut String, item: &PlannedGet) -> Result<(), anyhow::Error> {
    let Decision::CallLevel1 { has_options } = item.decision else {
        anyhow::bail!("expected level 1 call for {}", item.id);
    };
    out.push_str(&format!("    if p.wants(&[{:?}]) {{\n", item.id));
    out.push_str(&format!(
        "        p.call({:?}, {});\n",
        item.id,
        call_expr(item, has_options, None)
    ));
    out.push_str("    }\n");
    Ok(())
}

fn emit_list_block(
    out: &mut String,
    list: &PlannedGet,
    deps: &[&PlannedGet],
) -> Result<(), anyhow::Error> {
    let Decision::CallLevel1 { has_options } = list.decision else {
        anyhow::bail!("expected level 1 list for {}", list.id);
    };
    let const_name = dependents_const(&list.id);
    let dep_ids: Vec<String> = deps.iter().map(|d| format!("{:?}", d.id)).collect();
    out.push_str(&format!(
        "    const {const_name}: &[&str] = &[{}];\n",
        dep_ids.join(", ")
    ));
    out.push_str(&format!(
        "    if p.wants(&[{:?}]) || p.wants({const_name}) {{\n",
        list.id
    ));
    out.push_str(&format!(
        "        if let Some(list) = p.call({:?}, {}) {{\n",
        list.id,
        call_expr(list, has_options, None)
    ));

    let extract = match &deps[0].decision {
        Decision::CallLevel2 { extract, .. } => extract.clone(),
        _ => anyhow::bail!("dependent of {} is not a level 2 call", list.id),
    };
    for dep in deps {
        if let Decision::CallLevel2 {
            extract: other,
            list_id,
            ..
        } = &dep.decision
        {
            if list_id != &list.id {
                anyhow::bail!("{} is fed by {list_id}, not {}", dep.id, list.id);
            }
            if other != &extract {
                anyhow::bail!(
                    "dependents of {} disagree on ID extraction: {extract} vs {other}",
                    list.id
                );
            }
        }
    }

    out.push_str(&format!("            let ids: Vec<&str> = {extract};\n"));
    out.push_str(&format!(
        "            p.listed({:?}, ids.len());\n",
        list.id
    ));
    out.push_str("            if ids.is_empty() {\n");
    out.push_str(&format!(
        "                p.skipped({const_name}, {:?});\n",
        format!("{} returned no items", list.id)
    ));
    out.push_str("            } else if p.per_list() == 0 {\n");
    out.push_str(&format!(
        "                p.skipped({const_name}, \"--per-list 0\");\n"
    ));
    out.push_str("            }\n");
    out.push_str("            for id in ids.iter().take(p.per_list()) {\n");
    for dep in deps {
        let Decision::CallLevel2 { has_options, .. } = dep.decision else {
            anyhow::bail!("expected level 2 call for {}", dep.id);
        };
        out.push_str(&format!("                if p.wants(&[{:?}]) {{\n", dep.id));
        out.push_str(&format!(
            "                    p.call({:?}, {});\n",
            dep.id,
            call_expr(dep, has_options, Some("id"))
        ));
        out.push_str("                }\n");
    }
    out.push_str("            }\n");
    out.push_str("        } else {\n");
    out.push_str(&format!(
        "            p.skipped({const_name}, {:?});\n",
        format!("{} failed", list.id)
    ));
    out.push_str("        }\n");
    out.push_str("    }\n");
    Ok(())
}

fn call_expr(item: &PlannedGet, has_options: bool, path_arg: Option<&str>) -> String {
    let mut args = Vec::new();
    if let Some(path_arg) = path_arg {
        args.push(path_arg.to_string());
    }
    if has_options {
        args.push("&Default::default()".into());
    }
    format!(
        "{}::new(&c).{}({})",
        item.stub,
        item.method,
        args.join(", ")
    )
}

fn dependents_const(list_id: &str) -> String {
    let mut name = String::from("DEPS_");
    for ch in list_id.chars() {
        if ch.is_ascii_alphanumeric() {
            name.push(ch.to_ascii_uppercase());
        } else {
            name.push('_');
        }
    }
    name
}
