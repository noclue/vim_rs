use std::collections::HashSet;

use crate::auto_model::model::{ApiModel, DataType};

/// One field boxed to break a by-value size cycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoxedField {
    pub struct_name: String,
    pub field_name: String,
    pub original_type: String,
    pub boxed_type: String,
}

/// Box by-value fields that point at a struct still on the DFS stack.
/// Each cyclic component is searched from its sorted-first struct so the
/// boxed edge is deterministic. On 9.1.2.0 that is `Type.generic_instantiation`.
pub fn apply_circular_reference_fixes(api_model: &mut ApiModel) -> Vec<BoxedField> {
    let mut boxed = Vec::new();
    for component in cyclic_components(api_model) {
        let members: HashSet<String> = component.iter().cloned().collect();
        let mut visited = HashSet::new();
        let mut stack = HashSet::new();
        for name in component {
            visit(
                api_model,
                &name,
                &members,
                &mut visited,
                &mut stack,
                &mut boxed,
            );
        }
    }
    boxed
}

/// True when any by-value field still participates in a size cycle.
pub fn has_by_value_cycle(api_model: &ApiModel) -> bool {
    let mut names: Vec<&String> = api_model.structs.keys().collect();
    names.sort();
    let mut visited = HashSet::new();
    let mut stack = HashSet::new();
    for name in names {
        if cycle_from(api_model, name, &mut visited, &mut stack) {
            return true;
        }
    }
    false
}

fn visit(
    api_model: &mut ApiModel,
    name: &str,
    members: &HashSet<String>,
    visited: &mut HashSet<String>,
    stack: &mut HashSet<String>,
    boxed: &mut Vec<BoxedField>,
) {
    if !members.contains(name) || visited.contains(name) {
        return;
    }
    if !stack.insert(name.to_string()) {
        return;
    }

    let field_names: Vec<String> = api_model
        .structs
        .get(name)
        .map(|s| s.fields.keys().cloned().collect())
        .unwrap_or_default();

    for field_name in field_names {
        let targets = api_model
            .structs
            .get(name)
            .and_then(|s| s.fields.get(&field_name))
            .map(|f| by_value_targets(&f.data_type))
            .unwrap_or_default();

        let mut boxes_this_field = false;
        for target in targets {
            if !members.contains(&target) {
                continue;
            }
            if stack.contains(&target) {
                boxes_this_field = true;
                break;
            }
            visit(api_model, &target, members, visited, stack, boxed);
        }

        if boxes_this_field {
            if let Some(field) = api_model
                .structs
                .get_mut(name)
                .and_then(|s| s.fields.get_mut(&field_name))
            {
                if !already_boxed(&field.data_type) {
                    let original_type = format_data_type(&field.data_type);
                    field.data_type = box_data_type(&field.data_type);
                    boxed.push(BoxedField {
                        struct_name: name.to_string(),
                        field_name: field_name.clone(),
                        original_type,
                        boxed_type: format_data_type(&field.data_type),
                    });
                }
            }
        }
    }

    stack.remove(name);
    visited.insert(name.to_string());
}

fn cycle_from(
    api_model: &ApiModel,
    name: &str,
    visited: &mut HashSet<String>,
    stack: &mut HashSet<String>,
) -> bool {
    if stack.contains(name) {
        return true;
    }
    if !visited.insert(name.to_string()) {
        return false;
    }
    stack.insert(name.to_string());
    if let Some(structure) = api_model.structs.get(name) {
        for field in structure.fields.values() {
            for target in by_value_targets(&field.data_type) {
                if cycle_from(api_model, &target, visited, stack) {
                    return true;
                }
            }
        }
    }
    stack.remove(name);
    false
}

fn cyclic_components(api_model: &ApiModel) -> Vec<Vec<String>> {
    let mut names: Vec<String> = api_model.structs.keys().cloned().collect();
    names.sort();
    let mut index = 0usize;
    let mut indices = std::collections::HashMap::new();
    let mut lowlink = std::collections::HashMap::new();
    let mut stack = Vec::new();
    let mut on_stack = HashSet::new();
    let mut components = Vec::new();

    fn strongconnect(
        name: &str,
        api_model: &ApiModel,
        index: &mut usize,
        indices: &mut std::collections::HashMap<String, usize>,
        lowlink: &mut std::collections::HashMap<String, usize>,
        stack: &mut Vec<String>,
        on_stack: &mut HashSet<String>,
        components: &mut Vec<Vec<String>>,
    ) {
        indices.insert(name.to_string(), *index);
        lowlink.insert(name.to_string(), *index);
        *index += 1;
        stack.push(name.to_string());
        on_stack.insert(name.to_string());

        if let Some(structure) = api_model.structs.get(name) {
            for field in structure.fields.values() {
                for target in by_value_targets(&field.data_type) {
                    if !api_model.structs.contains_key(&target) {
                        continue;
                    }
                    if !indices.contains_key(&target) {
                        strongconnect(
                            &target, api_model, index, indices, lowlink, stack, on_stack,
                            components,
                        );
                        let low = lowlink[name].min(lowlink[&target]);
                        lowlink.insert(name.to_string(), low);
                    } else if on_stack.contains(&target) {
                        let low = lowlink[name].min(indices[&target]);
                        lowlink.insert(name.to_string(), low);
                    }
                }
            }
        }

        if lowlink[name] == indices[name] {
            let mut component = Vec::new();
            loop {
                let node = stack.pop().unwrap();
                on_stack.remove(&node);
                component.push(node.clone());
                if node == name {
                    break;
                }
            }
            component.sort();
            let cyclic = component.len() > 1
                || api_model.structs.get(name).is_some_and(|s| {
                    s.fields
                        .values()
                        .any(|f| by_value_targets(&f.data_type).iter().any(|t| t == name))
                });
            if cyclic {
                components.push(component);
            }
        }
    }

    for name in names {
        if !indices.contains_key(&name) {
            strongconnect(
                &name,
                api_model,
                &mut index,
                &mut indices,
                &mut lowlink,
                &mut stack,
                &mut on_stack,
                &mut components,
            );
        }
    }
    components
}

fn by_value_targets(data_type: &DataType) -> Vec<String> {
    match data_type {
        DataType::Object(name) => vec![name.clone()],
        DataType::Optional(inner) => by_value_targets(inner),
        DataType::Primitive(_)
        | DataType::Array(_)
        | DataType::Set(_)
        | DataType::Map(_)
        | DataType::Enum(_)
        | DataType::Boxed(_) => Vec::new(),
    }
}

fn already_boxed(data_type: &DataType) -> bool {
    match data_type {
        DataType::Boxed(_) => true,
        DataType::Optional(inner) => already_boxed(inner),
        _ => false,
    }
}

fn box_data_type(data_type: &DataType) -> DataType {
    match data_type {
        DataType::Optional(inner) => DataType::Optional(Box::new(DataType::Boxed(inner.clone()))),
        other => DataType::Boxed(Box::new(other.clone())),
    }
}

fn format_data_type(data_type: &DataType) -> String {
    match data_type {
        DataType::Primitive(prim) => format!("{prim:?}"),
        DataType::Array(inner) => format!("Vec<{}>", format_data_type(inner)),
        DataType::Set(inner) => format!("Set<{}>", format_data_type(inner)),
        DataType::Map(inner) => format!("Map<{}>", format_data_type(inner)),
        DataType::Enum(name) | DataType::Object(name) => name.clone(),
        DataType::Optional(inner) => format!("Option<{}>", format_data_type(inner)),
        DataType::Boxed(inner) => format!("Box<{}>", format_data_type(inner)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auto_model::model::{Field, Module, PrimitiveType, Structure};
    use indexmap::IndexMap;

    fn empty_model() -> ApiModel {
        ApiModel {
            structs: IndexMap::new(),
            enums: IndexMap::new(),
            interfaces: IndexMap::new(),
            module_tree: Module::empty(),
            decisions: Vec::new(),
            enum_recoveries: Vec::new(),
        }
    }

    fn add_struct(api_model: &mut ApiModel, name: &str, fields: Vec<(&str, DataType)>) {
        let mut field_map = IndexMap::new();
        for (field_name, data_type) in fields {
            field_map.insert(
                field_name.to_string(),
                Field {
                    name: field_name.to_string(),
                    data_type,
                    description: String::new(),
                    origin_schema: name.to_string(),
                    origin_field: field_name.to_string(),
                    secret: false,
                },
            );
        }
        api_model.structs.insert(
            name.to_string(),
            Structure {
                full_name: name.to_string(),
                description: String::new(),
                fields: field_map,
                base_type: None,
                discriminator: None,
            },
        );
    }

    fn field_type<'a>(api_model: &'a ApiModel, strukt: &str, field: &str) -> &'a DataType {
        &api_model.structs[strukt].fields[field].data_type
    }

    #[test]
    fn unrelated_structs_are_not_boxed() {
        let mut model = empty_model();
        add_struct(
            &mut model,
            "TestA",
            vec![("name", DataType::Primitive(PrimitiveType::String))],
        );
        add_struct(
            &mut model,
            "TestB",
            vec![("a", DataType::Object("TestA".into()))],
        );
        let boxed = apply_circular_reference_fixes(&mut model);
        assert!(boxed.is_empty());
        assert!(!has_by_value_cycle(&model));
    }

    #[test]
    fn self_reference_is_boxed() {
        let mut model = empty_model();
        add_struct(
            &mut model,
            "SelfRef",
            vec![("next", DataType::Object("SelfRef".into()))],
        );
        let boxed = apply_circular_reference_fixes(&mut model);
        assert_eq!(boxed.len(), 1);
        assert_eq!(boxed[0].field_name, "next");
        assert!(matches!(
            field_type(&model, "SelfRef", "next"),
            DataType::Boxed(_)
        ));
        assert!(!has_by_value_cycle(&model));
    }

    #[test]
    fn heap_containers_do_not_need_boxing() {
        let mut model = empty_model();
        add_struct(
            &mut model,
            "ContainerA",
            vec![(
                "items",
                DataType::Array(Box::new(DataType::Object("ContainerB".into()))),
            )],
        );
        add_struct(
            &mut model,
            "ContainerB",
            vec![(
                "parent",
                DataType::Map(Box::new(DataType::Object("ContainerA".into()))),
            )],
        );
        let boxed = apply_circular_reference_fixes(&mut model);
        assert!(boxed.is_empty());
        assert!(!has_by_value_cycle(&model));
    }

    #[test]
    fn optional_cycle_boxes_inside_option() {
        let mut model = empty_model();
        add_struct(
            &mut model,
            "OptionalA",
            vec![(
                "b",
                DataType::Optional(Box::new(DataType::Object("OptionalB".into()))),
            )],
        );
        add_struct(
            &mut model,
            "OptionalB",
            vec![(
                "a",
                DataType::Optional(Box::new(DataType::Object("OptionalA".into()))),
            )],
        );
        apply_circular_reference_fixes(&mut model);
        match field_type(&model, "OptionalB", "a") {
            DataType::Optional(inner) => assert!(matches!(inner.as_ref(), DataType::Boxed(_))),
            other => panic!("{other:?}"),
        }
        assert!(!has_by_value_cycle(&model));
    }

    #[test]
    fn two_cycles_sharing_a_field_box_once() {
        let mut model = empty_model();
        // A <-> B and B <-> C share B.to_a / B.to_c. The old scorer could box
        // the same field twice and emit Option<Box<Box<T>>>.
        add_struct(&mut model, "A", vec![("b", DataType::Object("B".into()))]);
        add_struct(
            &mut model,
            "B",
            vec![
                (
                    "a",
                    DataType::Optional(Box::new(DataType::Object("A".into()))),
                ),
                (
                    "c",
                    DataType::Optional(Box::new(DataType::Object("C".into()))),
                ),
            ],
        );
        add_struct(&mut model, "C", vec![("b", DataType::Object("B".into()))]);
        apply_circular_reference_fixes(&mut model);
        assert!(!has_by_value_cycle(&model));
        for structure in model.structs.values() {
            for field in structure.fields.values() {
                assert!(
                    !contains_double_box(&field.data_type),
                    "{}.{} is double-boxed: {:?}",
                    structure.full_name,
                    field.name,
                    field.data_type
                );
            }
        }
    }

    fn contains_double_box(data_type: &DataType) -> bool {
        match data_type {
            DataType::Boxed(inner) => {
                matches!(inner.as_ref(), DataType::Boxed(_)) || contains_double_box(inner)
            }
            DataType::Optional(inner)
            | DataType::Array(inner)
            | DataType::Set(inner)
            | DataType::Map(inner) => contains_double_box(inner),
            _ => false,
        }
    }
}
