use std::collections::HashSet;

use crate::auto_model::model::{ApiModel, Field};

/// Merge inherited fields once in parent-first order.
pub fn expand_inheritance(api_model: &mut ApiModel) -> Result<(), anyhow::Error> {
    let order = parent_first_order(api_model)?;
    for name in order {
        merge_parent_fields(api_model, &name)?;
    }
    Ok(())
}

fn parent_first_order(api_model: &ApiModel) -> Result<Vec<String>, anyhow::Error> {
    let mut order = Vec::new();
    let mut visiting = HashSet::new();
    let mut visited = HashSet::new();
    let mut names: Vec<String> = api_model.structs.keys().cloned().collect();
    names.sort();
    for name in names {
        visit(api_model, &name, &mut visiting, &mut visited, &mut order)?;
    }
    Ok(order)
}

fn visit(
    api_model: &ApiModel,
    name: &str,
    visiting: &mut HashSet<String>,
    visited: &mut HashSet<String>,
    order: &mut Vec<String>,
) -> Result<(), anyhow::Error> {
    if visited.contains(name) {
        return Ok(());
    }
    if !visiting.insert(name.to_string()) {
        return Err(anyhow::anyhow!(
            "Inheritance cycle involving schema '{}'",
            name
        ));
    }
    if let Some(parent) = api_model
        .structs
        .get(name)
        .and_then(|s| s.base_type.clone())
    {
        if !api_model.structs.contains_key(&parent) {
            return Err(anyhow::anyhow!(
                "Schema '{}' inherits missing parent '{}'",
                name,
                parent
            ));
        }
        visit(api_model, &parent, visiting, visited, order)?;
    }
    visiting.remove(name);
    visited.insert(name.to_string());
    order.push(name.to_string());
    Ok(())
}

fn merge_parent_fields(api_model: &mut ApiModel, name: &str) -> Result<(), anyhow::Error> {
    let Some(parent_name) = api_model
        .structs
        .get(name)
        .and_then(|s| s.base_type.clone())
    else {
        return Ok(());
    };
    let parent_fields = api_model
        .structs
        .get(&parent_name)
        .ok_or_else(|| {
            anyhow::anyhow!(
                "Schema '{}' inherits missing parent '{}'",
                name,
                parent_name
            )
        })?
        .fields
        .clone();

    let child = api_model.structs.get_mut(name).unwrap();
    let mut merged = parent_fields;
    for (field_name, child_field) in child.fields.iter() {
        if let Some(existing) = merged.get(field_name) {
            if !fields_compatible(existing, child_field) {
                return Err(anyhow::anyhow!(
                    "Conflicting inherited wire key '{}' on '{}' from '{}' and '{}'",
                    field_name,
                    name,
                    existing.origin_schema,
                    child_field.origin_schema
                ));
            }
            continue;
        }
        merged.insert(field_name.clone(), child_field.clone());
    }
    child.fields = merged;
    Ok(())
}

fn fields_compatible(parent: &Field, child: &Field) -> bool {
    parent.name == child.name && parent.data_type == child.data_type
}
