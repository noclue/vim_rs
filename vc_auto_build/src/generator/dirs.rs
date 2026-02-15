use anyhow::Result;
use std::{path::Path};
use std::fs;
use crate::auto_model::model::{ApiModel, Module};
use crate::printer::Printer;
use crate::generator::{EnumGenerator, StructGenerator};


pub struct DirectoryGenerator {
    output_dir: String,
    api_model: Option<ApiModel>,
}

impl DirectoryGenerator {
    pub fn new(output_dir: String) -> Self {
        Self { 
            output_dir,
            api_model: None,
        }
    }

    pub fn with_api_model(mut self, api_model: ApiModel) -> Self {
        self.api_model = Some(api_model);
        self
    }

    pub fn generate_directory_structure(&self) -> Result<(), Box<dyn std::error::Error>> {
        let api_model = self.api_model.as_ref()
            .ok_or("ApiModel not set. Call with_api_model() first.")?;
        
        // Create the bindings output directory within vc_auto/src
        let output_path = Path::new(&self.output_dir).join("src").join("bindings");
        if output_path.exists() {
            // Only remove the bindings directory, preserving core functionality
            if let Err(e) = fs::remove_dir_all(&output_path) {
                eprintln!("Warning: Could not remove existing bindings directory: {}. Trying to continue...", e);
            }
        }
        fs::create_dir_all(&output_path)?;

        // Generate bindings/mod.rs instead of Cargo.toml
        self.generate_bindings_mod_rs(&output_path, &api_model.module_tree)?;

        // Generate module structure under bindings/ (skip root module since it's handled in bindings/mod.rs)
        self.generate_module_structure(&output_path, &api_model.module_tree, true, api_model)?;

        Ok(())
    }

    fn generate_bindings_mod_rs(&self, bindings_path: &Path, root_module: &Module) -> Result<(), Box<dyn std::error::Error>> {
        let mut mod_content = String::new();
        
        mod_content.push_str("// Generated vCenter API bindings\n");
        mod_content.push_str("// This module contains all auto-generated code from the OpenAPI specification\n\n");

        // Declare root-level submodules
        for submodule_name in root_module.submodules.keys() {
            mod_content.push_str(&format!("pub mod {};\n", submodule_name));
        }

        // Add placeholders for root-level enums, data structures, and interfaces
        if !root_module.enums.is_empty() || !root_module.data_structures.is_empty() || !root_module.interfaces.is_empty() {
            mod_content.push_str("\n// TODO: Generated types will be added here\n");
            mod_content.push_str("// - Enums: ");
            mod_content.push_str(&root_module.enums.keys().cloned().collect::<Vec<_>>().join(", "));
            mod_content.push_str("\n// - Data Structures: ");
            mod_content.push_str(&root_module.data_structures.keys().cloned().collect::<Vec<_>>().join(", "));
            mod_content.push_str("\n// - Interfaces: ");
            mod_content.push_str(&root_module.interfaces.keys().cloned().collect::<Vec<_>>().join(", "));
            mod_content.push_str("\n");
        }

        fs::write(bindings_path.join("mod.rs"), mod_content)?;
        Ok(())
    }



    fn generate_module_structure(&self, src_path: &Path, module: &Module, is_root: bool, api_model: &ApiModel) -> Result<(), Box<dyn std::error::Error>> {
        // Create module directory
        let module_path = if is_root {
            src_path.to_path_buf()
        } else {
            src_path.join(&module.name)
        };
        
        if !is_root {
            fs::create_dir_all(&module_path)?;
        }

        // Generate mod.rs for this module
        self.generate_mod_rs(&module_path, module)?;

        // Generate enums.rs if this module has enums
        if !module.enums.is_empty() {
            self.generate_enums_rs(&module_path, module, api_model)?;
        }
        
        // Generate data.rs if this module has data structures
        if !module.data_structures.is_empty() {
            self.generate_data_rs(&module_path, module, api_model)?;
        }

        // Generate proxies if this module has interfaces
        // TODO: Generate proxies for interfaces
        // if !module.interfaces.is_empty() {
        //     self.generate_proxies_rs(&module_path, module, api_model)?;
        // }

        // Recursively generate submodules
        for (_, submodule) in &module.submodules {
            self.generate_module_structure(&module_path, submodule, false, api_model)?;
        }

        Ok(())
    }

    /// Generate enums.rs file for a module
    fn generate_enums_rs(&self, module_path: &Path, module: &Module, api_model: &ApiModel) -> Result<(), Box<dyn std::error::Error>> {
        let enums_file_path = module_path.join("enums_.rs");
        let file = fs::File::create(&enums_file_path)?;
        let mut enum_generator = EnumGenerator::new(file);

        // Add file header
        enum_generator.println("// Auto-generated enums from vCenter OpenAPI specification")?;
        enum_generator.println("// This file is generated from the vCenter OpenAPI specification")?;
        enum_generator.newline()?;

        // Generate each enum in this module
        for (full_name, _short_name) in &module.enums {
            if let Some(enum_data) = api_model.enums.get(full_name) {
                enum_generator.generate_enum(enum_data)?;
            }
        }

        Ok(())
    }

    /// Generate data.rs file for a module
    fn generate_data_rs(&self, module_path: &Path, module: &Module, api_model: &ApiModel) -> Result<(), Box<dyn std::error::Error>> {
        let data_file_path = module_path.join("data_.rs");
        let file = fs::File::create(&data_file_path)?;
        let mut struct_generator = StructGenerator::new(file);

        // Add file header
        struct_generator.println("// Auto-generated data structures from vCenter OpenAPI specification")?;
        struct_generator.println("// This file is generated from the vCenter OpenAPI specification")?;
        struct_generator.newline()?;

        // Generate each struct in this module
        for (full_name, _short_name) in &module.data_structures {
            if let Some(struct_data) = api_model.structs.get(full_name) {
                struct_generator.generate_struct(struct_data, api_model)?;
            }
        }

        // Generate some polymorphic enums (simplified approach)
        // let polymorphic_enums = api_model.get_polymorphic_enums();
        // for (full_name, poly_enum) in &polymorphic_enums {
        //     struct_generator.generate_polymorphic_enum(poly_enum, api_model)?;
        // }

        Ok(())
    }

    fn generate_mod_rs(&self, module_path: &Path, module: &Module) -> Result<(), Box<dyn std::error::Error>> {
        let mut content = String::new();

        // Add module documentation
        content.push_str(&format!("// {} module\n", module.name));
        content.push_str("// Auto-generated from vCenter OpenAPI specification\n\n");

        // Declare submodules
        for submodule_name in module.submodules.keys() {
            content.push_str(&format!("pub mod {};\n", submodule_name));
        }

        // Include enums if this module has them
        if !module.enums.is_empty() {
            content.push_str("\n// Include enums from this module\n");
            content.push_str("pub mod enums_;\n");
            content.push_str("pub use enums_::*;\n");
        }
        
        // Include data structures if this module has them
        if !module.data_structures.is_empty() {
            content.push_str("\n// Include data structures from this module\n");
            content.push_str("pub mod data_ ;\n");
            content.push_str("pub use data_::*;\n");
        }

        // Include proxies if this module has interfaces
        // TODO: Generate proxies for interfaces
        // if !module.interfaces.is_empty() {
        //     content.push_str("\n// Include proxies from this module\n");
        //     content.push_str("pub mod proxies_ ;\n");
        //     content.push_str("pub use proxies_::*;\n");
        // }

        fs::write(module_path.join("mod.rs"), content)?;
        Ok(())
    }

    /// Generate proxies.rs file for a module
    fn generate_proxies_rs(&self, module_path: &Path, module: &Module, api_model: &ApiModel) -> Result<(), Box<dyn std::error::Error>> {
        let proxies_file_path = module_path.join("proxies_.rs");
        let file = fs::File::create(&proxies_file_path)?;
        let mut proxy_generator = crate::generator::ProxyGenerator::new(file);

        // Add file header
        proxy_generator.println("// Auto-generated proxies from vCenter OpenAPI specification")?;
        proxy_generator.println("// This file contains HTTP proxy structs and methods for operations grouped by tag")?;
        proxy_generator.newline()?;
        proxy_generator.println("use crate::core::client::HttpClientExt;")?;

        // Generate each interface in this module
        for (full_name, _short_name) in &module.interfaces {
            if let Some(interface) = api_model.interfaces.get(full_name) {
                proxy_generator.generate_interface(interface, api_model)?;
            }
        }

        Ok(())
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::auto_model::model::Module;
    use indexmap::IndexMap;
    use tempfile::TempDir;

    #[test]
    fn test_directory_generation() {
        // Create a temporary directory for testing
        let temp_dir = TempDir::new().unwrap();
        let generator = DirectoryGenerator::new(temp_dir.path().to_string_lossy().to_string());

        // Create a sample module tree
        let mut root_module = Module {
            name: "root".to_string(),
            data_structures: IndexMap::new(),
            enums: IndexMap::new(),
            interfaces: IndexMap::new(),
            submodules: IndexMap::new(),
        };

        // Add a submodule
        let mut appliance_module = Module {
            name: "appliance".to_string(),
            data_structures: IndexMap::new(),
            enums: IndexMap::new(),
            interfaces: IndexMap::new(),
            submodules: IndexMap::new(),
        };

        // Add some types to the appliance module
        appliance_module.enums.insert("Appliance.State".to_string(), "State".to_string());
        appliance_module.data_structures.insert("Appliance.Info".to_string(), "Info".to_string());

        root_module.submodules.insert("appliance".to_string(), appliance_module);

        // Create a mock ApiModel
        let api_model = ApiModel {
            enums: IndexMap::new(),
            structs: IndexMap::new(),
            interfaces: IndexMap::new(),
            module_tree: root_module,
        };

        // Generate the directory structure
        let generator = generator.with_api_model(api_model);
        let result = generator.generate_directory_structure();
        assert!(result.is_ok());

        // Verify that the files were created
        // Note: We now only generate bindings, not the full project structure
        assert!(temp_dir.path().join("src").exists());
        assert!(temp_dir.path().join("src/bindings").exists());
        assert!(temp_dir.path().join("src/bindings/mod.rs").exists());
        assert!(temp_dir.path().join("src/bindings/appliance").exists());
        assert!(temp_dir.path().join("src/bindings/appliance/mod.rs").exists());
    }
}
