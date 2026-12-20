use crate::auto_model::model::Module;
use check_keyword::CheckKeyword;
use convert_case::{Case, Casing};
use indexmap::IndexMap;
use std::collections::HashMap;

/// Represents a naming collision between different types
#[derive(Debug, Clone)]
pub struct NamingCollision {
    /// The Rust name that collides
    pub rust_name: String,
    /// The module path where the collision occurs
    pub module_path: Vec<String>,
    /// The conflicting items with their full names and types
    pub conflicts: Vec<CollisionItem>,
}

/// Represents a single item involved in a collision
#[derive(Debug, Clone)]
pub struct CollisionItem {
    /// The full name of the item (e.g., "Appliance.State")
    pub full_name: String,
    /// The type of the item (enum, struct, or interface)
    pub item_type: CollisionItemType,
}

/// The type of item that can be involved in a collision
#[derive(Debug, Clone, PartialEq)]
pub enum CollisionItemType {
    Enum,
    Struct,
    Interface,
    Options,
}

impl std::fmt::Display for CollisionItemType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CollisionItemType::Enum => write!(f, "enum"),
            CollisionItemType::Struct => write!(f, "struct"),
            CollisionItemType::Interface => write!(f, "interface"),
            CollisionItemType::Options => write!(f, "options"),
        }
    }
}

impl NamingCollision {
    /// Format the collision as a human-readable error message
    pub fn format_error(&self) -> String {
        let module_path_str = if self.module_path.is_empty() {
            "root module".to_string()
        } else {
            self.module_path.join("::")
        };

        let mut error = format!(
            "Naming collision in module '{}': Rust name '{}' conflicts between:\n",
            module_path_str, self.rust_name
        );

        for conflict in &self.conflicts {
            error.push_str(&format!(
                "  - {} '{}'\n",
                conflict.item_type, conflict.full_name
            ));
        }

        error
    }
}

/// Builder for the module tree.
/// The module tree is a tree of modules.
pub struct ModuleTreeBuilder {
    root_module: Module,
}

impl ModuleTreeBuilder {
    pub fn new() -> Self {
        Self {
            root_module: Module::empty(),
        }
    }

    /// Add an enum to the module tree. Input is a full name of the enum, e.g. "Appliance.AutoRollbackState"
    /// This will add "appliance" to the root module if it is not already there. It will also add "AutoRollbackState"
    /// to the list of enums in the "appliance" module.
    pub fn add_enum(&mut self, enum_name: &str) {
        let (module_path, enum_short_name) = self.split_name(enum_name);
        let target_module = self.ensure_module_path(&module_path);

        // Convert enum name to Rust naming convention (PascalCase)
        let rust_enum_name = enum_short_name.to_case(Case::Pascal).into_safe();

        // Store the full name as the key and the Rust name as the value
        target_module
            .enums
            .insert(enum_name.to_string(), rust_enum_name);
    }

    /// Add a structure to the module tree. Input is a full name of the structure, e.g. "Vcenter.VM.Info"
    /// This will add "vcenter" to the root module if it is not already there. It will also add "vm" to the
    /// "vcenter" module if it is not already there. It will also add "Info" to the list of structures in
    /// the "vm" module.
    pub fn add_structure(&mut self, structure_name: &str) {
        let (module_path, struct_short_name) = self.split_name(structure_name);
        let target_module = self.ensure_module_path(&module_path);

        // Convert struct name to Rust naming convention (PascalCase)
        let rust_struct_name = struct_short_name.to_case(Case::Pascal).into_safe();

        // Store the full name as the key and the Rust name as the value
        target_module
            .data_structures
            .insert(structure_name.to_string(), rust_struct_name);
    }

    /// Add an interface to the module tree. Input is a full name of the interface, e.g. "Appliance.LocalAccounts.Policy"
    /// This will add "appliance" to the root module if it is not already there. It will also add "local_accounts" to
    /// the "appliance" module if it is not already there. It will also add "Policy" to the list of interfaces in
    /// the "local_accounts" module.
    pub fn add_interface(&mut self, interface_name: &str) {
        let (module_path, interface_short_name) = self.split_name(interface_name);
        let target_module = self.ensure_module_path(&module_path);

        // Convert interface name to Rust naming convention (PascalCase)
        let rust_interface_name = interface_short_name.to_case(Case::Pascal).into_safe();

        // Store the full name as the key and the Rust name as the value
        target_module
            .interfaces
            .insert(interface_name.to_string(), rust_interface_name);
    }

    /// Register an options struct in the module named after the API struct.
    pub fn add_options(&mut self, interface_name: &str, options_name: &str) {
        let (mut module_path, struct_short_name) = self.split_name(interface_name);
        module_path.push(safe_module_name(&struct_short_name));
        let target_module = self.ensure_module_path(&module_path);
        target_module.options.insert(
            format!("{interface_name}.{options_name}"),
            options_name.to_string(),
        );
    }

    /// Return the populated root module.
    pub fn build(&self) -> Module {
        self.root_module.clone()
    }

    /// Detect all naming collisions in the module tree.
    /// Returns a vector of all collisions found, with detailed information about each conflict.
    pub fn detect_collisions(&self) -> Vec<NamingCollision> {
        let mut collisions = Vec::new();
        self.detect_collisions_in_module(&self.root_module, &mut collisions, &[]);
        collisions
    }

    /// Recursively detect collisions in a module and its submodules.
    fn detect_collisions_in_module(
        &self,
        module: &Module,
        collisions: &mut Vec<NamingCollision>,
        module_path: &[String],
    ) {
        // Check for collisions within this module
        let mut name_to_items: HashMap<String, Vec<CollisionItem>> = HashMap::new();

        // Collect all enums
        for (full_name, rust_name) in &module.enums {
            name_to_items
                .entry(rust_name.clone())
                .or_insert_with(Vec::new)
                .push(CollisionItem {
                    full_name: full_name.clone(),
                    item_type: CollisionItemType::Enum,
                });
        }

        // Collect all structs
        for (full_name, rust_name) in &module.data_structures {
            name_to_items
                .entry(rust_name.clone())
                .or_insert_with(Vec::new)
                .push(CollisionItem {
                    full_name: full_name.clone(),
                    item_type: CollisionItemType::Struct,
                });
        }

        // Collect all interfaces
        for (full_name, rust_name) in &module.interfaces {
            name_to_items
                .entry(rust_name.clone())
                .or_insert_with(Vec::new)
                .push(CollisionItem {
                    full_name: full_name.clone(),
                    item_type: CollisionItemType::Interface,
                });
        }

        for (full_name, rust_name) in &module.options {
            name_to_items
                .entry(rust_name.clone())
                .or_insert_with(Vec::new)
                .push(CollisionItem {
                    full_name: full_name.clone(),
                    item_type: CollisionItemType::Options,
                });
        }

        // Check for collisions (more than one item with the same Rust name)
        for (rust_name, items) in name_to_items {
            if items.len() > 1 {
                collisions.push(NamingCollision {
                    rust_name,
                    module_path: module_path.to_vec(),
                    conflicts: items,
                });
            }
        }

        // Recursively check submodules
        for (submodule_name, submodule) in &module.submodules {
            let mut new_path = module_path.to_vec();
            new_path.push(submodule_name.clone());
            self.detect_collisions_in_module(submodule, collisions, &new_path);
        }
    }

    /// Split a full name into module path and short name.
    /// For example: "Appliance.LocalAccounts.Policy" -> (["appliance", "local_accounts"], "Policy")
    fn split_name(&self, full_name: &str) -> (Vec<String>, String) {
        let parts: Vec<&str> = full_name.split('.').collect();

        if parts.len() == 1 {
            // Single component - no module path
            return (vec![], parts[0].to_string());
        }

        // Convert module parts to snake_case and make them safe
        let module_parts: Vec<String> = parts[..parts.len() - 1]
            .iter()
            .map(|part| safe_module_name(part))
            .collect();

        let short_name = parts[parts.len() - 1].to_string();

        (module_parts, short_name)
    }

    /// Ensure that a module path exists in the tree, creating any missing modules.
    /// Returns a mutable reference to the target module.
    fn ensure_module_path(&mut self, module_path: &[String]) -> &mut Module {
        let mut current_module = &mut self.root_module;

        for module_name in module_path {
            current_module = current_module
                .submodules
                .entry(module_name.clone())
                .or_insert_with(|| Module {
                    name: module_name.clone(),
                    data_structures: IndexMap::new(),
                    enums: IndexMap::new(),
                    interfaces: IndexMap::new(),
                    options: IndexMap::new(),
                    submodules: IndexMap::new(),
                });
        }

        current_module
    }
}

/// Convert a name to snake case and make safe for rust.
/// If the name is a keyword, add an underscore to the end.
/// For example: "type" -> "type_"
pub fn safe_module_name(name: &str) -> String {
    let snake_name = name.to_case(Case::Snake);
    if snake_name.is_keyword() {
        format!("{}_", snake_name)
    } else {
        snake_name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_name_single_component() {
        let builder = ModuleTreeBuilder::new();
        let (module_path, short_name) = builder.split_name("AutoRollbackState");
        assert_eq!(module_path, Vec::<String>::new());
        assert_eq!(short_name, "AutoRollbackState");
    }

    #[test]
    fn test_split_name_multiple_components() {
        let builder = ModuleTreeBuilder::new();
        let (module_path, short_name) = builder.split_name("Appliance.LocalAccounts.Policy");
        assert_eq!(module_path, vec!["appliance", "local_accounts"]);
        assert_eq!(short_name, "Policy");
    }

    #[test]
    fn test_add_enum() {
        let mut builder = ModuleTreeBuilder::new();
        builder.add_enum("Appliance.AutoRollbackState");

        let module_tree = builder.build();
        assert!(module_tree.submodules.contains_key("appliance"));

        let appliance_module = &module_tree.submodules["appliance"];
        assert!(
            appliance_module
                .enums
                .contains_key("Appliance.AutoRollbackState")
        );
        assert_eq!(
            appliance_module.enums["Appliance.AutoRollbackState"],
            "AutoRollbackState"
        );
    }

    #[test]
    fn test_add_structure() {
        let mut builder = ModuleTreeBuilder::new();
        builder.add_structure("Vcenter.VM.Info");

        let module_tree = builder.build();
        assert!(module_tree.submodules.contains_key("vcenter"));

        let vcenter_module = &module_tree.submodules["vcenter"];
        assert!(vcenter_module.submodules.contains_key("vm"));

        let vm_module = &vcenter_module.submodules["vm"];
        assert!(vm_module.data_structures.contains_key("Vcenter.VM.Info"));
        assert_eq!(vm_module.data_structures["Vcenter.VM.Info"], "Info");
    }

    #[test]
    fn test_add_interface() {
        let mut builder = ModuleTreeBuilder::new();
        builder.add_interface("Appliance.LocalAccounts.Policy");

        let module_tree = builder.build();
        assert!(module_tree.submodules.contains_key("appliance"));

        let appliance_module = &module_tree.submodules["appliance"];
        assert!(appliance_module.submodules.contains_key("local_accounts"));

        let local_accounts_module = &appliance_module.submodules["local_accounts"];
        assert!(
            local_accounts_module
                .interfaces
                .contains_key("Appliance.LocalAccounts.Policy")
        );
        assert_eq!(
            local_accounts_module.interfaces["Appliance.LocalAccounts.Policy"],
            "Policy"
        );
    }

    #[test]
    fn test_naming_conventions() {
        let mut builder = ModuleTreeBuilder::new();

        // Test that names are converted to proper Rust conventions
        builder.add_enum("CNSFileConfig"); // Should become "CnsFileConfig"
        builder.add_structure("VM.Info"); // Should become "Info" in "vm" module
        builder.add_interface("API.Endpoint"); // Should become "Endpoint" in "api" module

        let module_tree = builder.build();

        // Check enum conversion
        assert!(module_tree.enums.contains_key("CNSFileConfig"));
        assert_eq!(module_tree.enums["CNSFileConfig"], "CnsFileConfig");

        // Check structure conversion
        assert!(module_tree.submodules.contains_key("vm"));
        let vm_module = &module_tree.submodules["vm"];
        assert!(vm_module.data_structures.contains_key("VM.Info"));
        assert_eq!(vm_module.data_structures["VM.Info"], "Info");

        // Check interface conversion
        assert!(module_tree.submodules.contains_key("api"));
        let api_module = &module_tree.submodules["api"];
        assert!(api_module.interfaces.contains_key("API.Endpoint"));
        assert_eq!(api_module.interfaces["API.Endpoint"], "Endpoint");
    }

    #[test]
    fn test_collision_detection_no_collisions() {
        let mut builder = ModuleTreeBuilder::new();
        builder.add_enum("Appliance.State");
        builder.add_structure("Appliance.Info");
        builder.add_interface("Appliance.Policy");

        let collisions = builder.detect_collisions();
        assert!(
            collisions.is_empty(),
            "Should not detect collisions for different names"
        );
    }

    #[test]
    fn test_collision_detection_enum_struct_collision() {
        let mut builder = ModuleTreeBuilder::new();
        builder.add_enum("Appliance.State");
        builder.add_structure("Appliance.State"); // Same Rust name after conversion

        let collisions = builder.detect_collisions();
        assert_eq!(collisions.len(), 1, "Should detect one collision");

        let collision = &collisions[0];
        assert_eq!(collision.rust_name, "State");
        assert_eq!(collision.module_path, vec!["appliance"]);
        assert_eq!(collision.conflicts.len(), 2);

        // Check that both types are present
        let has_enum = collision
            .conflicts
            .iter()
            .any(|c| c.item_type == CollisionItemType::Enum);
        let has_struct = collision
            .conflicts
            .iter()
            .any(|c| c.item_type == CollisionItemType::Struct);
        assert!(has_enum, "Should have enum in collision");
        assert!(has_struct, "Should have struct in collision");
    }

    #[test]
    fn test_collision_detection_multiple_collisions() {
        let mut builder = ModuleTreeBuilder::new();
        builder.add_enum("Appliance.State");
        builder.add_structure("Appliance.State");
        builder.add_interface("Appliance.State"); // Three-way collision

        let collisions = builder.detect_collisions();
        assert_eq!(
            collisions.len(),
            1,
            "Should detect one collision with three items"
        );

        let collision = &collisions[0];
        assert_eq!(collision.conflicts.len(), 3);

        // Check that all three types are present
        let has_enum = collision
            .conflicts
            .iter()
            .any(|c| c.item_type == CollisionItemType::Enum);
        let has_struct = collision
            .conflicts
            .iter()
            .any(|c| c.item_type == CollisionItemType::Struct);
        let has_interface = collision
            .conflicts
            .iter()
            .any(|c| c.item_type == CollisionItemType::Interface);
        assert!(has_enum, "Should have enum in collision");
        assert!(has_struct, "Should have struct in collision");
        assert!(has_interface, "Should have interface in collision");
    }

    #[test]
    fn test_collision_detection_nested_modules() {
        let mut builder = ModuleTreeBuilder::new();
        builder.add_enum("Appliance.LocalAccounts.State");
        builder.add_structure("Appliance.LocalAccounts.State");

        let collisions = builder.detect_collisions();
        assert_eq!(
            collisions.len(),
            1,
            "Should detect collision in nested module"
        );

        let collision = &collisions[0];
        assert_eq!(collision.module_path, vec!["appliance", "local_accounts"]);
    }

    #[test]
    fn test_collision_error_formatting() {
        let collision = NamingCollision {
            rust_name: "Info".to_string(),
            module_path: vec!["vcenter".to_string(), "vm".to_string()],
            conflicts: vec![
                CollisionItem {
                    full_name: "Vcenter.VM.Info".to_string(),
                    item_type: CollisionItemType::Struct,
                },
                CollisionItem {
                    full_name: "Vcenter.Vm.Info".to_string(),
                    item_type: CollisionItemType::Struct,
                },
            ],
        };

        let error_msg = collision.format_error();
        assert!(error_msg.contains(
            "Naming collision in module 'vcenter::vm': Rust name 'Info' conflicts between:"
        ));
        assert!(error_msg.contains("Info"));
        assert!(error_msg.contains("vcenter::vm"));
        assert!(error_msg.contains("Vcenter.VM.Info"));
        assert!(error_msg.contains("Vcenter.Vm.Info"));
    }

    #[test]
    fn test_vcenter_vm_vs_vcenter_vm_collision() {
        // This test demonstrates the specific scenario mentioned by the user:
        // "vcenter.Vm" and "vcenter.vm" prefixes both leading to "Info" data structure collision

        let mut builder = ModuleTreeBuilder::new();

        // Add structures that would collide due to case normalization
        builder.add_structure("Vcenter.VM.Info"); // This becomes ["vcenter", "vm"] + "Info"
        builder.add_structure("Vcenter.Vm.Info"); // This also becomes ["vcenter", "vm"] + "Info"

        // Detect collisions
        let collisions = builder.detect_collisions();

        // Should detect exactly one collision
        assert_eq!(collisions.len(), 1);

        let collision = &collisions[0];
        assert_eq!(collision.rust_name, "Info");
        assert_eq!(collision.module_path, vec!["vcenter", "vm"]);
        assert_eq!(collision.conflicts.len(), 2);

        // Check that both conflicting items are present
        let full_names: Vec<&String> = collision.conflicts.iter().map(|c| &c.full_name).collect();
        assert!(full_names.contains(&&"Vcenter.VM.Info".to_string()));
        assert!(full_names.contains(&&"Vcenter.Vm.Info".to_string()));

        // Both should be structs
        for conflict in &collision.conflicts {
            assert!(matches!(conflict.item_type, CollisionItemType::Struct));
        }

        // Verify the error message is informative
        let error_msg = collision.format_error();
        assert!(error_msg.contains(
            "Naming collision in module 'vcenter::vm': Rust name 'Info' conflicts between:"
        ));
        assert!(error_msg.contains("Info"));
        assert!(error_msg.contains("vcenter::vm"));
        assert!(error_msg.contains("Vcenter.VM.Info"));
        assert!(error_msg.contains("Vcenter.Vm.Info"));
    }
}
