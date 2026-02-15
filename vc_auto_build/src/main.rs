mod generator;
mod printer;
mod auto_model;
mod circular_reference_test;

use generator::{load_openapi, DirectoryGenerator};
use auto_model::model::ApiModel;
use std::{path::Path, time::Instant};

fn main() {
    let spec_path = Path::new("data/vcenter.json");
    
    println!("Loading OpenAPI specification from: {:?}", spec_path);
    let start = Instant::now();
    
    // Load the OpenAPI specification
    let openapi = match load_openapi(spec_path) {
        Ok(api) => {
            println!("Successfully loaded OpenAPI specification in {:?}", start.elapsed());
            api
        }
        Err(e) => {
            eprintln!("Failed to load OpenAPI specification: {}", e);
            return;
        }
    };
    
    // Convert to ApiModel
    let start_conversion = Instant::now();
    let api_model = match ApiModel::try_from(openapi) {
        Ok(model) => {
            println!("Successfully converted to ApiModel in {:?}", start_conversion.elapsed());
            model
        }
        Err(e) => {
            eprintln!("Failed to convert to ApiModel: {}", e);
            return;
        }
    };
    
    // Print summary statistics
    println!("\n=== ApiModel Summary ===");
    println!("Total enums: {}", api_model.enums.len());
    println!("Total structs: {}", api_model.structs.len());
    println!("Total interfaces: {}", api_model.interfaces.len());
    
    // Debug module tree
    println!("\n=== Module Tree Debug ===");
    println!("Root module name: {}", api_model.module_tree.name);
    println!("Root module enums: {}", api_model.module_tree.enums.len());
    println!("Root module structs: {}", api_model.module_tree.data_structures.len());
    println!("Root module interfaces: {}", api_model.module_tree.interfaces.len());
    println!("Root module submodules: {}", api_model.module_tree.submodules.len());
    
    // Show some submodules
    for (name, submodule) in api_model.module_tree.submodules.iter().take(5) {
        println!("  Submodule '{}': {} enums, {} structs, {} interfaces, {} submodules", 
                 name, submodule.enums.len(), submodule.data_structures.len(), 
                 submodule.interfaces.len(), submodule.submodules.len());
    }
    
    // Count total operations
    let total_operations: usize = api_model.interfaces.values()
        .map(|interface| interface.operations.len())
        .sum();
    println!("Total operations: {}", total_operations);
    
    // Count boxed fields (circular reference fixes)
    let boxed_fields = api_model.structs.values()
        .filter(|s| s.fields.values().any(|f| matches!(f.data_type, auto_model::model::DataType::Boxed(_))))
        .count();
    println!("Structs with boxed fields (circular refs): {}", boxed_fields);
    
    // Show some examples
    println!("\n=== Sample Enums ===");
    for (i, (name, _)) in api_model.enums.iter().take(5).enumerate() {
        println!("  {}. {}", i + 1, name);
    }
    
    println!("\n=== Sample Structs ===");
    for (i, (name, _)) in api_model.structs.iter().take(5).enumerate() {
        println!("  {}. {}", i + 1, name);
    }
    
    println!("\n=== Sample Interfaces ===");
    for (i, (name, interface)) in api_model.interfaces.iter().take(5).enumerate() {
        println!("  {}. {} ({} operations)", i + 1, name, interface.operations.len());
    }
    
    println!("\nTotal time: {:?}", start.elapsed());
    
    // Generate directory structure
    println!("\n=== Generating Directory Structure ===");
    let start_gen = Instant::now();
    let generator = DirectoryGenerator::new("../vc_auto".to_string()).with_api_model(api_model);
    match generator.generate_directory_structure() {
        Ok(()) => {
            println!("✅ Directory structure generated successfully in {:?}", start_gen.elapsed());
        }
        Err(e) => {
            eprintln!("❌ Failed to generate directory structure: {}", e);
            return;
        }
    }

}