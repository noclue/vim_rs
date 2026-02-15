use std::collections::HashSet;
use crate::auto_model::model::{ApiModel, DataType};

/// Represents a suggestion to box a specific field to break a circular reference
#[derive(Debug, Clone)]
pub struct BoxSuggestion {
    pub struct_name: String,
    pub field_name: String,
    pub original_type: String,
    pub boxed_type: String,
    pub score: u32, // Lower score = better choice
}

/// Represents a circular reference cycle with its resolution suggestions
#[derive(Debug, Clone)]
pub struct CircularReference {
    pub cycle: Vec<String>,
    pub box_suggestions: Vec<BoxSuggestion>,
    pub has_inline_cycle: bool,
}

/// Find all circular references in the ApiModel that would cause Rust compiler sizing issues
pub fn find_circular_references(api_model: &ApiModel) -> Vec<CircularReference> {
    let mut cycles = Vec::new();
    let mut visited = HashSet::new();
    let mut recursion_stack = HashSet::new();
    
    // Check each struct for cycles
    for struct_name in api_model.structs.keys() {
        if !visited.contains(struct_name) {
            let mut path = Vec::new();
            if has_cycle_dfs(
                struct_name,
                api_model,
                &mut visited,
                &mut recursion_stack,
                &mut path,
                &mut cycles,
            ) {
                // Cycle was found and added to cycles
            }
        }
    }
    
    // Remove duplicate cycles (same cycle starting from different points)
    deduplicate_cycles(&mut cycles);
    
    // Convert cycles to CircularReference structs with suggestions
    cycles.into_iter()
        .map(|cycle| {
            let has_inline_cycle = check_inline_cycle(&cycle, api_model);
            let box_suggestions = if has_inline_cycle {
                find_optimal_box_fields(&cycle, api_model)
            } else {
                Vec::new()
            };
            
            CircularReference {
                cycle,
                box_suggestions,
                has_inline_cycle,
            }
        })
        .collect()
}

/// Apply circular reference fixes to the ApiModel by boxing the suggested fields
pub fn apply_circular_reference_fixes(api_model: &mut ApiModel) -> Vec<BoxSuggestion> {
    let mut applied_suggestions = Vec::new();
    let mut max_iterations = 10; // Prevent infinite loops
    
    while max_iterations > 0 {
        let circular_refs = find_circular_references(api_model);
        let mut applied_this_iteration = false;
        
        for circular_ref in circular_refs {
            if circular_ref.has_inline_cycle {
                for suggestion in &circular_ref.box_suggestions {
                    if let Some(structure) = api_model.structs.get_mut(&suggestion.struct_name) {
                        if let Some(field) = structure.fields.get_mut(&suggestion.field_name) {
                            // Apply the box transformation to the field's data type
                            field.data_type = box_data_type(&field.data_type);
                            applied_suggestions.push(suggestion.clone());
                            applied_this_iteration = true;
                        }
                    }
                }
            }
        }
        
        // If no fixes were applied this iteration, we're done
        if !applied_this_iteration {
            break;
        }
        
        max_iterations -= 1;
    }
    
    applied_suggestions
}

/// Transform a DataType to its boxed version (preferring Option<Box<T>> over Box<Option<T>>)
fn box_data_type(data_type: &DataType) -> DataType {
    match data_type {
        DataType::Optional(inner) => {
            // For Optional types, prefer Option<Box<T>> over Box<Option<T>>
            DataType::Optional(Box::new(DataType::Boxed(Box::new((**inner).clone()))))
        }
        _ => {
            // For non-optional types, just box the type
            DataType::Boxed(Box::new(data_type.clone()))
        }
    }
}

/// Remove duplicate cycles that represent the same circular reference
fn deduplicate_cycles(cycles: &mut Vec<Vec<String>>) {
    let mut unique_cycles: Vec<Vec<String>> = Vec::new();
    
    for cycle in cycles.iter() {
        let normalized = normalize_cycle(cycle);
        let is_duplicate = unique_cycles.iter().any(|existing| {
            let existing_normalized = normalize_cycle(existing);
            normalized == existing_normalized
        });
        
        if !is_duplicate {
            unique_cycles.push(cycle.clone());
        }
    }
    
    *cycles = unique_cycles;
}

/// Normalize a cycle by rotating it to start with the lexicographically smallest element
fn normalize_cycle(cycle: &[String]) -> Vec<String> {
    if cycle.is_empty() {
        return vec![];
    }
    
    let min_index = cycle.iter()
        .enumerate()
        .min_by_key(|(_, item)| item.as_str())
        .map(|(index, _)| index)
        .unwrap_or(0);
    
    let mut normalized = Vec::new();
    normalized.extend_from_slice(&cycle[min_index..]);
    normalized.extend_from_slice(&cycle[..min_index]);
    normalized
}

/// DFS to detect cycles in the type graph
fn has_cycle_dfs(
    current_type: &str,
    api_model: &ApiModel,
    visited: &mut HashSet<String>,
    recursion_stack: &mut HashSet<String>,
    path: &mut Vec<String>,
    cycles: &mut Vec<Vec<String>>,
) -> bool {
    // If we're already in the recursion stack, we found a cycle
    if recursion_stack.contains(current_type) {
        // Find the cycle in the current path
        if let Some(cycle_start) = path.iter().position(|t| t == current_type) {
            let cycle: Vec<String> = path[cycle_start..].to_vec();
            cycles.push(cycle);
        }
        return true;
    }
    
    // If we've already visited this node and it's not in recursion stack, no cycle
    if visited.contains(current_type) {
        return false;
    }
    
    // Mark as visited and add to recursion stack
    visited.insert(current_type.to_string());
    recursion_stack.insert(current_type.to_string());
    path.push(current_type.to_string());
    
    // Get the struct definition
    if let Some(structure) = api_model.structs.get(current_type) {
        // Check all fields for references to other types
        for field in structure.fields.values() {
            let referenced_types = get_inline_referenced_types(&field.data_type);
            
            for referenced_type in referenced_types {
                if has_cycle_dfs(
                    &referenced_type,
                    api_model,
                    visited,
                    recursion_stack,
                    path,
                    cycles,
                ) {
                    // Cycle found in subtree
                }
            }
        }
    }
    
    // Remove from recursion stack and path
    recursion_stack.remove(current_type);
    path.pop();
    
    false
}

/// Extract all referenced type names from a DataType
fn get_referenced_types(data_type: &DataType) -> Vec<String> {
    match data_type {
        DataType::Primitive(_) => Vec::new(),
        DataType::Array(inner) => get_referenced_types(inner),
        DataType::Set(inner) => get_referenced_types(inner),
        DataType::Map(inner) => get_referenced_types(inner),
        DataType::Enum(enum_name) => vec![enum_name.clone()],
        DataType::Object(type_name) => vec![type_name.clone()],
        DataType::Optional(inner) => get_referenced_types(inner),
        DataType::Boxed(inner) => get_referenced_types(inner),
    }
}

/// Extract referenced type names that would cause Rust compiler sizing issues
/// Only returns types that are inline with the struct (not heap-allocated containers)
fn get_inline_referenced_types(data_type: &DataType) -> Vec<String> {
    match data_type {
        DataType::Primitive(_) => Vec::new(),
        // Array, Set, Map allocate contents on heap - no sizing issues
        DataType::Array(_) => Vec::new(),
        DataType::Set(_) => Vec::new(),
        DataType::Map(_) => Vec::new(),
        DataType::Enum(enum_name) => Vec::new(),
        // Objects are inline - if there is a loop like linked list it will cause  sizing issues
        DataType::Object(type_name) => vec![type_name.clone()],
        // Optional wraps the type inline - potential sizing issues
        DataType::Optional(inner) => get_inline_referenced_types(inner),
        // Boxed types are heap-allocated - no sizing issues
        DataType::Boxed(_) => Vec::new(),
    }
}

/// Check if a cycle contains any inline references that would cause Rust compiler sizing issues
fn check_inline_cycle(cycle: &[String], api_model: &ApiModel) -> bool {
    for (i, type_name) in cycle.iter().enumerate() {
        let next_type = if i + 1 < cycle.len() { &cycle[i + 1] } else { &cycle[0] };
        
        if let Some(structure) = api_model.structs.get(type_name) {
            for field in structure.fields.values() {
                let inline_referenced_types = get_inline_referenced_types(&field.data_type);
                if inline_referenced_types.contains(next_type) {
                    return true; // Found an inline reference in the cycle
                }
            }
        }
    }
    false // No inline references found in the cycle
}

/// Find the optimal field(s) to box to break the cycle
fn find_optimal_box_fields(cycle: &[String], api_model: &ApiModel) -> Vec<BoxSuggestion> {
    let mut suggestions = Vec::new();
    
    // Collect all inline references in the cycle
    for (i, type_name) in cycle.iter().enumerate() {
        let next_type = if i + 1 < cycle.len() { &cycle[i + 1] } else { &cycle[0] };
        
        if let Some(structure) = api_model.structs.get(type_name) {
            for (field_name, field) in &structure.fields {
                let inline_referenced_types = get_inline_referenced_types(&field.data_type);
                if inline_referenced_types.contains(next_type) {
                    let score = calculate_box_score(type_name, field_name, &field.data_type);
                    
                    suggestions.push(BoxSuggestion {
                        struct_name: type_name.clone(),
                        field_name: field_name.clone(),
                        original_type: format!("{:?}", field.data_type),
                        boxed_type: format!("{}", get_boxed_type_name(&field.data_type)),
                        score,
                    });
                }
            }
        }
    }
    
    // Group suggestions by struct and find the best option for each struct
    let mut struct_groups: std::collections::HashMap<String, Vec<BoxSuggestion>> = std::collections::HashMap::new();
    for suggestion in suggestions {
        struct_groups.entry(suggestion.struct_name.clone()).or_default().push(suggestion);
    }
    
    // For each struct, keep only the best suggestion (lowest score)
    let mut best_suggestions: Vec<BoxSuggestion> = Vec::new();
    for (_, struct_suggestions) in struct_groups {
        if let Some(best) = struct_suggestions.into_iter().min_by_key(|s| s.score) {
            best_suggestions.push(best);
        }
    }
    
    // Sort by score, then by struct name for stability
    best_suggestions.sort_by(|a, b| {
        a.score.cmp(&b.score)
            .then(a.struct_name.cmp(&b.struct_name))
    });
    
    // Return all suggestions to ensure we break the cycle completely
    best_suggestions
}

/// Calculate a score for boxing a field (lower = better)
fn calculate_box_score(_struct_name: &str, _field_name: &str, data_type: &DataType) -> u32 {
    let mut score = 0u32;
    
    // Factor 2: Field type complexity (prefer simpler types)
    score += calculate_type_complexity(data_type);
    
    // Factor 3: Field optionality (prefer optional fields)
    if is_optional_type(data_type) {
        // Use saturating subtraction to avoid overflow
        score = score.saturating_sub(10); // Bonus for optional fields
    }
    
    score
}

/// Calculate complexity score for a type (lower = simpler)
fn calculate_type_complexity(data_type: &DataType) -> u32 {
    match data_type {
        DataType::Primitive(_) => 0,
        DataType::Array(inner) => 5 + calculate_type_complexity(inner),
        DataType::Set(inner) => 5 + calculate_type_complexity(inner),
        DataType::Map(inner) => 5 + calculate_type_complexity(inner),
        DataType::Enum(_) => 1,
        DataType::Object(_) => 1,
        DataType::Optional(inner) => 2 + calculate_type_complexity(inner),
        DataType::Boxed(inner) => 1 + calculate_type_complexity(inner),
    }
}

/// Check if a type is optional
fn is_optional_type(data_type: &DataType) -> bool {
    matches!(data_type, DataType::Optional(_))
}

/// Extract the type name from a DataType for display purposes
fn get_type_name(data_type: &DataType) -> String {
    match data_type {
        DataType::Primitive(prim) => format!("{:?}", prim),
        DataType::Array(inner) => format!("Vec<{}>", get_type_name(inner)),
        DataType::Set(inner) => format!("Set<{}>", get_type_name(inner)),
        DataType::Map(inner) => format!("Map<{}>", get_type_name(inner)),
        DataType::Enum(name) => name.clone(),
        DataType::Object(name) => name.clone(),
        DataType::Optional(inner) => format!("Option<{}>", get_type_name(inner)),
        DataType::Boxed(inner) => format!("Box<{}>", get_type_name(inner)),
    }
}

/// Get the optimal boxed type name (preferring Option<Box<T>> over Box<Option<T>>)
fn get_boxed_type_name(data_type: &DataType) -> String {
    match data_type {
        DataType::Optional(inner) => {
            // For Optional types, prefer Option<Box<T>> over Box<Option<T>>
            format!("Option<Box<{}>>", get_type_name(inner))
        }
        _ => {
            // For non-optional types, just box the type
            format!("Box<{}>", get_type_name(data_type))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auto_model::model::{ApiModel, Field, Module, PrimitiveType, Structure};
    use indexmap::IndexMap;
    
    /// Helper function to create a simple ApiModel for testing
    fn create_test_api_model() -> ApiModel {
        let mut structs = IndexMap::new();
        let mut enums = IndexMap::new();
        let mut interfaces = IndexMap::new();
        
        ApiModel {
            structs,
            enums,
            interfaces,
            module_tree: Module::empty(),
        }
    }
    
    /// Helper function to add a struct to an ApiModel
    fn add_struct(api_model: &mut ApiModel, name: &str, fields: Vec<(&str, DataType, &str)>) {
        let mut field_map = IndexMap::new();
        for (field_name, data_type, description) in fields {
            field_map.insert(
                field_name.to_string(),
                Field {
                    name: field_name.to_string(),
                    data_type,
                    description: description.to_string(),
                },
            );
        }
        
        api_model.structs.insert(
            name.to_string(),
            Structure {
                full_name: name.to_string(),
                description: format!("Test struct {}", name),
                fields: field_map,
                base_type: None,
                discriminator: None,
            },
        );
    }
    
    #[test]
    fn test_no_circular_references() {
        let mut api_model = create_test_api_model();
        
        // Add two unrelated structs
        add_struct(
            &mut api_model,
            "TestA",
            vec![
                ("field1", DataType::Primitive(PrimitiveType::String), "A string field"),
                ("field2", DataType::Primitive(PrimitiveType::Boolean), "A boolean field"),
            ],
        );
        
        add_struct(
            &mut api_model,
            "TestB",
            vec![
                ("field1", DataType::Primitive(PrimitiveType::Long), "A long field"),
                ("field2", DataType::Object("TestA".to_string()), "A reference to TestA"),
            ],
        );
        
        let circular_refs = find_circular_references(&api_model);
        assert!(circular_refs.is_empty(), "Should not find circular references in unrelated structs");
    }
    
    #[test]
    fn test_self_referential_loop() {
        let mut api_model = create_test_api_model();
        
        // Add a struct that references itself
        add_struct(
            &mut api_model,
            "SelfRef",
            vec![
                ("next", DataType::Object("SelfRef".to_string()), "Next node in the list"),
                ("value", DataType::Primitive(PrimitiveType::String), "Value stored in node"),
            ],
        );
        
        let circular_refs = find_circular_references(&api_model);
        assert_eq!(circular_refs.len(), 1, "Should find one circular reference");
        assert_eq!(circular_refs[0].cycle.len(), 1, "Should be a self-referential cycle");
        assert_eq!(circular_refs[0].cycle[0], "SelfRef", "Cycle should contain SelfRef");
        assert!(circular_refs[0].has_inline_cycle, "Should have inline cycle");
        assert!(!circular_refs[0].box_suggestions.is_empty(), "Should have box suggestions");
    }
    
    #[test]
    fn test_two_struct_cycle() {
        let mut api_model = create_test_api_model();
        
        // Add two structs that reference each other
        add_struct(
            &mut api_model,
            "Parent",
            vec![
                ("child", DataType::Object("Child".to_string()), "Child reference"),
                ("name", DataType::Primitive(PrimitiveType::String), "Parent name"),
            ],
        );
        
        add_struct(
            &mut api_model,
            "Child",
            vec![
                ("parent", DataType::Object("Parent".to_string()), "Parent reference"),
                ("age", DataType::Primitive(PrimitiveType::Long), "Child age"),
            ],
        );
        
        let circular_refs = find_circular_references(&api_model);
        assert_eq!(circular_refs.len(), 1, "Should find one circular reference");
        assert_eq!(circular_refs[0].cycle.len(), 2, "Should be a two-struct cycle");
        assert!(circular_refs[0].cycle.contains(&"Parent".to_string()));
        assert!(circular_refs[0].cycle.contains(&"Child".to_string()));
        assert!(circular_refs[0].has_inline_cycle, "Should have inline cycle");
        assert!(!circular_refs[0].box_suggestions.is_empty(), "Should have box suggestions");
    }
    
    #[test]
    fn test_cycle_through_heap_allocated_containers() {
        let mut api_model = create_test_api_model();
        
        // Add two structs that reference each other through arrays/maps (heap-allocated)
        add_struct(
            &mut api_model,
            "ContainerA",
            vec![
                ("items", DataType::Array(Box::new(DataType::Object("ContainerB".to_string()))), "Array of ContainerB"),
                ("name", DataType::Primitive(PrimitiveType::String), "Container name"),
            ],
        );
        
        add_struct(
            &mut api_model,
            "ContainerB",
            vec![
                ("parent", DataType::Map(Box::new(DataType::Object("ContainerA".to_string()))), "Map of ContainerA"),
                ("id", DataType::Primitive(PrimitiveType::Long), "Container ID"),
            ],
        );
        
        let circular_refs = find_circular_references(&api_model);
        // Cycles through heap-allocated containers should not be detected as problematic
        assert_eq!(circular_refs.len(), 0, "Should not find problematic circular references through heap-allocated containers");
    }
    
    #[test]
    fn test_cycle_with_optional_fields() {
        let mut api_model = create_test_api_model();
        
        // Add two structs that reference each other through optional fields
        add_struct(
            &mut api_model,
            "OptionalA",
            vec![
                ("optional_b", DataType::Optional(Box::new(DataType::Object("OptionalB".to_string()))), "Optional reference to B"),
                ("name", DataType::Primitive(PrimitiveType::String), "Name"),
            ],
        );
        
        add_struct(
            &mut api_model,
            "OptionalB",
            vec![
                ("optional_a", DataType::Optional(Box::new(DataType::Object("OptionalA".to_string()))), "Optional reference to A"),
                ("value", DataType::Primitive(PrimitiveType::Long), "Value"),
            ],
        );
        
        let circular_refs = find_circular_references(&api_model);
        assert_eq!(circular_refs.len(), 1, "Should find one circular reference");
        assert!(circular_refs[0].has_inline_cycle, "Should have inline cycle");
        assert!(!circular_refs[0].box_suggestions.is_empty(), "Should have box suggestions");
        
        // Check that optional fields get preference in scoring
        let suggestions = &circular_refs[0].box_suggestions;
        assert!(suggestions.iter().any(|s| s.score < 10), "Optional fields should have lower scores");
    }
    
    #[test]
    fn test_cycle_with_boxed_fields() {
        let mut api_model = create_test_api_model();
        
        // Add two structs that reference each other, but one field is already boxed
        add_struct(
            &mut api_model,
            "BoxedA",
            vec![
                ("boxed_b", DataType::Boxed(Box::new(DataType::Object("BoxedB".to_string()))), "Boxed reference to B"),
                ("name", DataType::Primitive(PrimitiveType::String), "Name"),
            ],
        );
        
        add_struct(
            &mut api_model,
            "BoxedB",
            vec![
                ("a", DataType::Object("BoxedA".to_string()), "Reference to A"),
                ("value", DataType::Primitive(PrimitiveType::Long), "Value"),
            ],
        );
        
        let circular_refs = find_circular_references(&api_model);
        // Since one field is boxed and the other is not, we should still detect the cycle
        // but it should be considered resolved since the boxed field doesn't cause sizing issues
        assert_eq!(circular_refs.len(), 0, "Should not find problematic circular references when one field is already boxed");
    }
    
    #[test]
    fn test_cycle_with_both_fields_boxed() {
        let mut api_model = create_test_api_model();
        
        // Add two structs that reference each other, with both fields boxed
        add_struct(
            &mut api_model,
            "BothBoxedA",
            vec![
                ("boxed_b", DataType::Boxed(Box::new(DataType::Object("BothBoxedB".to_string()))), "Boxed reference to B"),
                ("name", DataType::Primitive(PrimitiveType::String), "Name"),
            ],
        );
        
        add_struct(
            &mut api_model,
            "BothBoxedB",
            vec![
                ("boxed_a", DataType::Boxed(Box::new(DataType::Object("BothBoxedA".to_string()))), "Boxed reference to A"),
                ("value", DataType::Primitive(PrimitiveType::Long), "Value"),
            ],
        );
        
        let circular_refs = find_circular_references(&api_model);
        // When both fields are boxed, no problematic circular references should be detected
        assert_eq!(circular_refs.len(), 0, "Should not find problematic circular references when both fields are boxed");
    }
    
    #[test]
    fn test_cycle_with_mixed_boxed_and_inline() {
        let mut api_model = create_test_api_model();
        
        // Add two structs that reference each other, with one field boxed and one inline
        add_struct(
            &mut api_model,
            "MixedA",
            vec![
                ("inline_b", DataType::Object("MixedB".to_string()), "Inline reference to B"),
                ("name", DataType::Primitive(PrimitiveType::String), "Name"),
            ],
        );
        
        add_struct(
            &mut api_model,
            "MixedB",
            vec![
                ("boxed_a", DataType::Boxed(Box::new(DataType::Object("MixedA".to_string()))), "Boxed reference to A"),
                ("value", DataType::Primitive(PrimitiveType::Long), "Value"),
            ],
        );
        
        let circular_refs = find_circular_references(&api_model);
        // When one field is inline and one is boxed, we should detect the cycle
        // but it should be considered resolved since the boxed field doesn't cause sizing issues
        assert_eq!(circular_refs.len(), 0, "Should not find problematic circular references when one field is boxed");
    }
    
    #[test]
    fn test_complex_cycle_with_multiple_paths() {
        let mut api_model = create_test_api_model();
        
        // Create a more complex cycle: A -> B -> C -> A, and also A -> C directly
        add_struct(
            &mut api_model,
            "ComplexA",
            vec![
                ("to_b", DataType::Object("ComplexB".to_string()), "Direct reference to B"),
                ("to_c", DataType::Object("ComplexC".to_string()), "Direct reference to C"),
                ("name", DataType::Primitive(PrimitiveType::String), "Name"),
            ],
        );
        
        add_struct(
            &mut api_model,
            "ComplexB",
            vec![
                ("to_c", DataType::Object("ComplexC".to_string()), "Reference to C"),
                ("id", DataType::Primitive(PrimitiveType::Long), "ID"),
            ],
        );
        
        add_struct(
            &mut api_model,
            "ComplexC",
            vec![
                ("to_a", DataType::Object("ComplexA".to_string()), "Reference to A"),
                ("value", DataType::Primitive(PrimitiveType::Boolean), "Value"),
            ],
        );
        
        let circular_refs = find_circular_references(&api_model);
        assert_eq!(circular_refs.len(), 1, "Should find one circular reference");
        assert!(circular_refs[0].cycle.len() >= 3, "Should have at least 3 nodes in cycle");
        assert!(circular_refs[0].has_inline_cycle, "Should have inline cycle");
        assert!(!circular_refs[0].box_suggestions.is_empty(), "Should have box suggestions");
    }
    
    #[test]
    fn test_apply_circular_reference_fixes() {
        let mut api_model = create_test_api_model();
        
        // Create a simple two-struct cycle
        add_struct(
            &mut api_model,
            "FixA",
            vec![
                ("b", DataType::Object("FixB".to_string()), "Reference to B"),
                ("name", DataType::Primitive(PrimitiveType::String), "Name"),
            ],
        );
        
        add_struct(
            &mut api_model,
            "FixB",
            vec![
                ("a", DataType::Object("FixA".to_string()), "Reference to A"),
                ("value", DataType::Primitive(PrimitiveType::Long), "Value"),
            ],
        );
        
        // Check that there's a circular reference before fixes
        let circular_refs_before = find_circular_references(&api_model);
        assert_eq!(circular_refs_before.len(), 1, "Should find circular reference before fixes");
        
        // Apply fixes
        let applied_suggestions = apply_circular_reference_fixes(&mut api_model);
        assert!(!applied_suggestions.is_empty(), "Should apply some fixes");
        
        // Check that circular references are resolved
        let circular_refs_after = find_circular_references(&api_model);
        assert_eq!(circular_refs_after.len(), 0, "Should have no circular references after fixes");
    }
    
    #[test]
    fn test_box_data_type_function() {
        // Test boxing primitive types
        let primitive = DataType::Primitive(PrimitiveType::String);
        let boxed = box_data_type(&primitive);
        assert!(matches!(boxed, DataType::Boxed(_)), "Should box primitive type");
        
        // Test boxing optional types (should prefer Option<Box<T>>)
        let optional = DataType::Optional(Box::new(DataType::Primitive(PrimitiveType::Long)));
        let boxed_optional = box_data_type(&optional);
        assert!(matches!(boxed_optional, DataType::Optional(_)), "Should keep Optional wrapper");
        
        // Test boxing already boxed types
        let already_boxed = DataType::Boxed(Box::new(DataType::Primitive(PrimitiveType::Boolean)));
        let double_boxed = box_data_type(&already_boxed);
        assert!(matches!(double_boxed, DataType::Boxed(_)), "Should handle already boxed types");
    }
    
    #[test]
    fn test_get_inline_referenced_types() {
        // Test that heap-allocated containers return empty vectors
        let array_type = DataType::Array(Box::new(DataType::Object("Test".to_string())));
        let inline_refs = get_inline_referenced_types(&array_type);
        assert!(inline_refs.is_empty(), "Array should not cause inline sizing issues");
        
        let map_type = DataType::Map(Box::new(DataType::Object("Test".to_string())));
        let inline_refs = get_inline_referenced_types(&map_type);
        assert!(inline_refs.is_empty(), "Map should not cause inline sizing issues");
        
        let set_type = DataType::Set(Box::new(DataType::Object("Test".to_string())));
        let inline_refs = get_inline_referenced_types(&set_type);
        assert!(inline_refs.is_empty(), "Set should not cause inline sizing issues");
        
        let boxed_type = DataType::Boxed(Box::new(DataType::Object("Test".to_string())));
        let inline_refs = get_inline_referenced_types(&boxed_type);
        assert!(inline_refs.is_empty(), "Boxed should not cause inline sizing issues");
        
        // Test that inline types return the referenced type
        let object_type = DataType::Object("Test".to_string());
        let inline_refs = get_inline_referenced_types(&object_type);
        assert_eq!(inline_refs, vec!["Test"], "Object should cause inline sizing issues");
        
        let enum_type = DataType::Enum("TestEnum".to_string());
        let inline_refs = get_inline_referenced_types(&enum_type);
        assert!(inline_refs.is_empty(), "Enum should not cause inline sizing issues"); // This is OpenAPI enum not a complex Rust enum
        
        // Test that optional types propagate the inner type
        let optional_object = DataType::Optional(Box::new(DataType::Object("Test".to_string())));
        let inline_refs = get_inline_referenced_types(&optional_object);
        assert_eq!(inline_refs, vec!["Test"], "Optional should propagate inner type");
    }
    
    #[test]
    fn test_calculate_box_score() {
        // Test that optional fields get lower scores (better)
        let optional_type = DataType::Optional(Box::new(DataType::Object("Test".to_string())));
        let optional_score = calculate_box_score("TestStruct", "optional_field", &optional_type);
        
        let non_optional_type = DataType::Object("Test".to_string());
        let non_optional_score = calculate_box_score("TestStruct", "non_optional_field", &non_optional_type);
        
        assert!(optional_score < non_optional_score, "Optional fields should have lower scores");
    }
    
    #[test]
    fn test_get_type_name() {
        assert_eq!(get_type_name(&DataType::Primitive(PrimitiveType::String)), "String");
        assert_eq!(get_type_name(&DataType::Object("Test".to_string())), "Test");
        assert_eq!(get_type_name(&DataType::Enum("TestEnum".to_string())), "TestEnum");
        assert_eq!(get_type_name(&DataType::Optional(Box::new(DataType::Object("Test".to_string())))), "Option<Test>");
        assert_eq!(get_type_name(&DataType::Boxed(Box::new(DataType::Object("Test".to_string())))), "Box<Test>");
    }
    
    #[test]
    fn test_get_boxed_type_name() {
        // Test optional types (should prefer Option<Box<T>>)
        let optional_type = DataType::Optional(Box::new(DataType::Object("Test".to_string())));
        let boxed_name = get_boxed_type_name(&optional_type);
        assert_eq!(boxed_name, "Option<Box<Test>>", "Should prefer Option<Box<T>> for optional types");
        
        // Test non-optional types (should use Box<T>)
        let non_optional_type = DataType::Object("Test".to_string());
        let boxed_name = get_boxed_type_name(&non_optional_type);
        assert_eq!(boxed_name, "Box<Test>", "Should use Box<T> for non-optional types");
    }
} 