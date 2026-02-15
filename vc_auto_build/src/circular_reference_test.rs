use std::fs;
use anyhow::Result;
use openapi30::OpenAPI;
use crate::auto_model::model::ApiModel;
use crate::auto_model::loader::circular_references::{find_circular_references, CircularReference, apply_circular_reference_fixes};

/// Test function to load vcenter.json and check for circular references
#[test]
pub fn test_circular_references() -> Result<()> {
    println!("Loading vcenter.json...");
    
    // Read the JSON file
    let json_content = fs::read_to_string("data/vcenter.json")?;
    
    // Parse the JSON into OpenAPI
    let openapi: OpenAPI = serde_json::from_str(&json_content)?;
    
    // Convert to ApiModel using the new loader
    let (api_model, errors) = crate::auto_model::loader::load_api_model_from_openapi(openapi);
    
    // Log any errors (including circular references)
    if !errors.is_empty() {
        println!("⚠️  Warnings/errors during loading:");
        for error in &errors {
            println!("  • {}", error);
        }
    }
    
    println!("Successfully loaded ApiModel with {} structs", api_model.structs.len());
    
    // Check for circular references
    let circular_refs = find_circular_references(&api_model);
    
    if circular_refs.is_empty() {
        println!("✅ No circular references found!");
    } else {
        println!("❌ Found {} circular reference(s):", circular_refs.len());
        for (i, circular_ref) in circular_refs.iter().enumerate() {
            println!("  Cycle {}: {}", i + 1, circular_ref.cycle.join(" -> "));
        }
        
        // Get detailed information about the cycles
        println!("\n📋 Detailed cycle analysis:");
        for (i, circular_ref) in circular_refs.iter().enumerate() {
            println!("\n  Cycle {} details:", i + 1);
            analyze_circular_reference(circular_ref, &api_model);
        }
    }
    
    Ok(())
}

/// Test function to demonstrate applying circular reference fixes
#[test]
pub fn test_apply_circular_reference_fixes() -> Result<()> {
    println!("Loading vcenter.json for fix application test...");
    
    // Read the JSON file
    let json_content = fs::read_to_string("data/vcenter.json")?;
    
    // Parse the JSON into OpenAPI
    let openapi: OpenAPI = serde_json::from_str(&json_content)?;
    
    // Convert to ApiModel using the new loader
    let (mut api_model, errors) = crate::auto_model::loader::load_api_model_from_openapi(openapi);
    
    // Log any errors (including circular references)
    if !errors.is_empty() {
        println!("⚠️  Warnings/errors during loading:");
        for error in &errors {
            println!("  • {}", error);
        }
    }
    
    println!("Successfully loaded ApiModel with {} structs", api_model.structs.len());
    
    // Check for circular references before fixes
    let circular_refs_before = find_circular_references(&api_model);
    println!("Found {} circular reference(s) before fixes", circular_refs_before.len());
    
    // Apply circular reference fixes
    let applied_suggestions = apply_circular_reference_fixes(&mut api_model);
    
    println!("Applied {} box suggestions:", applied_suggestions.len());
    for suggestion in &applied_suggestions {
        println!("  • Boxed field '{}' in struct '{}'", suggestion.field_name, suggestion.struct_name);
        println!("    Original: {}", suggestion.original_type);
        println!("    Boxed: {}", suggestion.boxed_type);
    }
    
    // Check for circular references after fixes
    let circular_refs_after = find_circular_references(&api_model);
    println!("Found {} circular reference(s) after fixes", circular_refs_after.len());
    
    if circular_refs_after.is_empty() {
        println!("✅ All circular references have been resolved!");
    } else {
        println!("⚠️  Some circular references remain:");
        for (i, circular_ref) in circular_refs_after.iter().enumerate() {
            println!("  Cycle {}: {}", i + 1, circular_ref.cycle.join(" -> "));
        }
    }
    
    Ok(())
}

/// Analyze a circular reference and show detailed information
fn analyze_circular_reference(circular_ref: &CircularReference, api_model: &ApiModel) {
    // Show the cycle path
    for (i, type_name) in circular_ref.cycle.iter().enumerate() {
        let next_type = if i + 1 < circular_ref.cycle.len() { &circular_ref.cycle[i + 1] } else { &circular_ref.cycle[0] };
        
        if let Some(structure) = api_model.structs.get(type_name) {
            println!("    {} -> {}:", type_name, next_type);
            
            // Find fields that reference the next type in the cycle
            for (field_name, field) in &structure.fields {
                let referenced_types = get_referenced_types(&field.data_type);
                let inline_referenced_types = get_inline_referenced_types(&field.data_type);
                
                if referenced_types.contains(next_type) {
                    let is_inline = inline_referenced_types.contains(next_type);
                    let status = if is_inline { "⚠️  INLINE (sizing issue)" } else { "✅ HEAP-ALLOCATED (no issue)" };
                    println!("      field '{}': {:?} {}", field_name, field.data_type, status);
                }
            }
        }
    }
    
    // Show solutions
    suggest_solutions(circular_ref);
}

/// Suggest solutions for handling circular references
fn suggest_solutions(circular_ref: &CircularReference) {
    println!("    💡 Suggested solutions:");
    
    if !circular_ref.has_inline_cycle {
        println!("      ✅ This cycle only goes through heap-allocated containers (Map/Array/Set)");
        println!("      ✅ No Rust compiler sizing issues - no changes needed!");
        return;
    }
    
    if circular_ref.box_suggestions.is_empty() {
        println!("      ⚠️  No box suggestions available for this cycle");
        return;
    }
    
    println!("      🔧 Recommended changes to break the cycle:");
    for suggestion in &circular_ref.box_suggestions {
        println!("        • Box field '{}' in struct '{}'", suggestion.field_name, suggestion.struct_name);
        println!("          Current: {}", suggestion.original_type);
        println!("          Change to: {}", suggestion.boxed_type);
        println!("          Score: {} (lower = better choice)", suggestion.score);
    }
    
    if circular_ref.cycle.len() == 1 {
        // Self-referential cycle
        let type_name = &circular_ref.cycle[0];
        println!("      • Consider using a separate type for the recursive structure");
        println!("      • Use a reference-counted type like Rc<{}> if shared ownership is needed", type_name);
    } else {
        // Cross-referential cycle
        println!("      • Consider using weak references (Weak<T>) if appropriate");
        println!("      • Split the types or introduce intermediate types");
        println!("      • Use serde's #[serde(skip_serializing_if = \"Option::is_none\")] for optional fields");
    }
    
    // Specific suggestions based on the cycle
    if circular_ref.cycle.contains(&"Vapi.Std.LocalizationParam".to_string()) {
        println!("      • For Vapi.Std.* types: Consider using Box<dyn std::fmt::Display> for localization");
    }
    
    if circular_ref.cycle.contains(&"Esx.Settings.TaskInfo".to_string()) {
        println!("      • For TaskInfo: Use Box<TaskInfo> for subtasks to enable recursive task structures");
    }
    
    if circular_ref.cycle.contains(&"Vapi.Metadata.Metamodel.Type".to_string()) {
        println!("      • For Metamodel types: Consider using an enum with variants for different type kinds");
    }
}

/// Extract all referenced type names from a DataType
fn get_referenced_types(data_type: &crate::auto_model::model::DataType) -> Vec<String> {
    match data_type {
        crate::auto_model::model::DataType::Primitive(_) => Vec::new(),
        crate::auto_model::model::DataType::Array(inner) => get_referenced_types(inner),
        crate::auto_model::model::DataType::Set(inner) => get_referenced_types(inner),
        crate::auto_model::model::DataType::Map(inner) => get_referenced_types(inner),
        crate::auto_model::model::DataType::Enum(enum_name) => vec![enum_name.clone()],
        crate::auto_model::model::DataType::Object(type_name) => vec![type_name.clone()],
        crate::auto_model::model::DataType::Optional(inner) => get_referenced_types(inner),
        crate::auto_model::model::DataType::Boxed(inner) => get_referenced_types(inner),
    }
}

/// Extract referenced type names that would cause Rust compiler sizing issues
fn get_inline_referenced_types(data_type: &crate::auto_model::model::DataType) -> Vec<String> {
    match data_type {
        crate::auto_model::model::DataType::Primitive(_) => Vec::new(),
        // Array, Set, Map allocate contents on heap - no sizing issues
        crate::auto_model::model::DataType::Array(_) => Vec::new(),
        crate::auto_model::model::DataType::Set(_) => Vec::new(),
        crate::auto_model::model::DataType::Map(_) => Vec::new(),
        // Enum and Object references are inline - potential sizing issues
        crate::auto_model::model::DataType::Enum(enum_name) => vec![enum_name.clone()],
        crate::auto_model::model::DataType::Object(type_name) => vec![type_name.clone()],
        // Optional wraps the type inline - potential sizing issues
        crate::auto_model::model::DataType::Optional(inner) => get_inline_referenced_types(inner),
        // Boxed types are heap-allocated - no sizing issues
        crate::auto_model::model::DataType::Boxed(inner) => get_inline_referenced_types(inner),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_load_and_check_circular_references() {
        let result = test_circular_references();
        match result {
            Ok(()) => println!("Test completed successfully"),
            Err(e) => panic!("Test failed: {}", e),
        }
    }
    
    #[test]
    fn test_apply_fixes() {
        let result = test_apply_circular_reference_fixes();
        match result {
            Ok(()) => println!("Fix application test completed successfully"),
            Err(e) => panic!("Fix application test failed: {}", e),
        }
    }
} 