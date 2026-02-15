use anyhow::Result;
use crate::auto_model::loader::module_tree::safe_module_name;
use crate::auto_model::model::{ApiModel, Structure, DataType, PrimitiveType};
use crate::printer::{Printer, FilePrinter, IndentType};
use convert_case::{Case, Casing};
use check_keyword::CheckKeyword;


pub struct StructGenerator {
    printer: FilePrinter,
}

impl Printer for StructGenerator {
    fn println(&mut self, s: &str) -> crate::printer::Result<()> {
        self.printer.println(s)
    }
    
    fn newline(&mut self) -> crate::printer::Result<()> {
        self.printer.newline()
    }
    
    fn print(&mut self, s: &str) -> crate::printer::Result<()> {
        self.printer.print(s)
    }
    
    fn print_indent(&mut self) -> crate::printer::Result<()> {
        self.printer.print_indent()
    }
    
    fn indent(&mut self) {
        self.printer.indent()
    }
    
    fn dedent(&mut self) {
        self.printer.dedent()
    }
}

impl StructGenerator {
    pub fn new(file: std::fs::File) -> Self {
        Self {
            printer: FilePrinter::new(file, Some(IndentType::Space), Some(4)),
        }
    }

    /// Generate Rust struct from ApiModel structure data
    pub fn generate_struct(&mut self, struct_data: &Structure, api_model: &ApiModel) -> Result<(), Box<dyn std::error::Error>> {
        // Generate documentation from description
        self.generate_documentation(&struct_data.description)?;
        
        // Generate struct declaration
        self.printer.println("#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]")?;
        self.printer.println(&format!("pub struct {} {{", struct_data.get_rust_name()))?;
        
        self.printer.indent();
        
        // Generate struct fields
        for field in struct_data.fields.values() {
            // Generate documentation for each field
            self.generate_documentation(&field.description)?;
            
            // Generate field with proper type, escaping field names that are Rust keywords
            let rust_type = self.convert_data_type_to_rust(&field.data_type, api_model)?;
            let safe_field_name = field.name.clone().into_safe();
            self.printer.println(&format!("pub {}: {},", safe_field_name, rust_type))?;
        }
        
        // Add additional properties field for extensibility
        self.printer.println("")?;
        self.printer.println("/// Additional properties not defined in the schema")?;
        self.printer.println("#[serde(flatten)]")?;
        self.printer.println("pub additional_properties_: indexmap::IndexMap<String, serde_json::Value>,")?;
        
        self.printer.dedent();
        self.printer.println("}")?;
        self.printer.newline()?;

        self.generate_polymorphic_enum(struct_data)?;
        
        Ok(())
    }

    /// Generate polymorphic enum for structures with discriminators
    pub fn generate_polymorphic_enum(&mut self, polymorphic_enum: &crate::auto_model::model::Structure) -> Result<(), Box<dyn std::error::Error>> {
        let Some(discriminator) = &polymorphic_enum.discriminator else {
            return Ok(());
        };

        // Generate documentation from description
        self.generate_documentation(&polymorphic_enum.description)?;

        // Generate addition ot the standard doc that explain the polymorphic enum should be used
        // instead of the base type when polymorphic behavior is needed
        self.printer.println("///")?;
        self.printer.println("/// This struct is a polymorphic type. Use the discriminator field to determine the actual type.")?;
        self.printer.println(&format!("/// The discriminator field is `{}`.", discriminator.property_name))?;
        self.printer.println("/// The actual type is determined by the value of the discriminator field.")?;

        
        // Generate enum declaration with "Base" suffix
        let enum_name = format!("{}Base", polymorphic_enum.get_rust_name());
        self.printer.println("#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]")?;
        self.printer.println(&format!("#[serde(tag = \"{}\")]", discriminator.property_name))?;
        self.printer.println(&format!("pub enum {} {{", enum_name))?;
        
        self.printer.indent();
        
        // Generate enum variants
        for (discriminator_value, type_name) in &discriminator.mapping {
            let full_rust_name = self.convert_full_type_to_rust_path(type_name);
            self.printer.println(&format!("#[serde(rename = \"{discriminator_value}\")]"))?;
            self.printer.println(&format!("{}({}),", convert_to_rust_enum_variant_name(discriminator_value), full_rust_name))?;
        }
        
        // Add Other_ variant for unknown discriminator values
        self.printer.println("/// Unknown discriminator value")?;
        self.printer.println("#[serde(untagged)]")?;
        self.printer.println("Other_(indexmap::IndexMap<String, serde_json::Value>),")?;
        
        self.printer.dedent();
        self.printer.println("}")?;
        
        // Generate accessor methods for base type fields
        //self.generate_polymorphic_enum_impl(&enum_name, polymorphic_enum, api_model)?;
        
        self.printer.newline()?;
        Ok(())
    }

    // Generate implementation block for polymorphic enum with accessor methods
    // fn generate_polymorphic_enum_impl(&mut self, enum_name: &str, polymorphic_enum: &crate::auto_model::model::PolymorphicEnum, api_model: &ApiModel) -> Result<(), Box<dyn std::error::Error>> {
    //     self.printer.println(&format!("impl {} {{", enum_name))?;
    //     self.printer.indent();
        
    //     // Generate accessor method for discriminator field
    //     self.printer.println(&format!("pub fn {}(&self) -> &{} {{", 
    //         polymorphic_enum.discriminator_field, 
    //         self.get_discriminator_field_type(polymorphic_enum, api_model)?))?;
    //     self.printer.indent();
    //     self.printer.println("match self {")?;
    //     self.printer.indent();
        
    //     // Generate match arms for each variant
    //     for (discriminator_value, type_name) in &polymorphic_enum.variants {
    //         if let Some(full_type_name) = self.find_full_name_for_type(type_name, api_model) {
    //             let rust_type_name = self.convert_full_name_to_rust_name(&full_type_name);
    //             self.printer.println(&format!("{}::{}(ref value) => &value.{},", enum_name, rust_type_name, polymorphic_enum.discriminator_field))?;
    //         }
    //     }
        
    //     // Add match arm for Other_ variant
    //     if let Some(base_type_name) = self.find_full_name_for_type(&polymorphic_enum.base_type, api_model) {
    //         let rust_type_name = self.convert_full_name_to_rust_name(&base_type_name);
    //         self.printer.println(&format!("{}::Other_(ref value) => &value.{},", enum_name, polymorphic_enum.discriminator_field))?;
    //     }
        
    //     self.printer.dedent();
    //     self.printer.println("}")?;
    //     self.printer.dedent();
    //     self.printer.println("}")?;
        
    //     self.printer.dedent();
    //     self.printer.println("}")?;
        
    //     Ok(())
    // }

    // Get the Rust type for the discriminator field
    // fn get_discriminator_field_type(&self, polymorphic_enum: &crate::auto_model::model::PolymorphicEnum, api_model: &ApiModel) -> Result<String, Box<dyn std::error::Error>> {
    //     // Find the base type structure
    //     if let Some(base_struct) = api_model.structs.get(&polymorphic_enum.base_type) {
    //         // Find the discriminator field in the base struct
    //         if let Some(field) = base_struct.fields.get(&polymorphic_enum.discriminator_field) {
    //             return Ok(self.convert_data_type_to_rust(&field.data_type, api_model)?);
    //         }
    //     }
    //     Ok("String".to_string()) // fallback
    // }

    /// Generate documentation comments from markdown description
    fn generate_documentation(&mut self, description: &str) -> Result<(), Box<dyn std::error::Error>> {
        // Split description into lines and escape for Rust documentation
        let lines: Vec<&str> = description.lines().collect();
        
        for line in lines {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                // Escape any existing /// in the text
                let escaped = trimmed.replace("///", "// /");
                self.printer.println(&format!("/// {}", escaped))?;
            } else {
                // Empty line becomes just ///
                self.printer.println("///")?;
            }
        }
        
        Ok(())
    }

    /// Convert DataType to Rust type string
    fn convert_data_type_to_rust(&self, data_type: &DataType, api_model: &ApiModel) -> Result<String, Box<dyn std::error::Error>> {
        match data_type {
            DataType::Primitive(primitive_type) => {
                Ok(self.convert_primitive_type_to_rust(primitive_type))
            }
            DataType::Array(item_type) => {
                Ok(format!("Vec<{}>", self.convert_data_type_to_rust(item_type, api_model)?))
            }
            DataType::Set(item_type) => {
                // TODO: check why esx::settings::TaskSummary is used in a Set<TaskSummary>
                // We do not implement Hash and Eq on structs and so IndexSet was not working
                // We use Vec instead of IndexSet
                Ok(format!("Vec<{}>", self.convert_data_type_to_rust(item_type, api_model)?))
            }
            DataType::Map(value_type) => {
                Ok(format!("indexmap::IndexMap<String, {}>", self.convert_data_type_to_rust(value_type, api_model)?))
            }
            DataType::Enum(enum_name) => {
                Ok(self.convert_full_type_to_rust_path(&enum_name))
            }
            DataType::Object(object_name) => {
                Ok(self.convert_full_type_to_rust_path(&object_name))
            }
            DataType::Optional(inner_type) => {
                Ok(format!("Option<{}>", self.convert_data_type_to_rust(inner_type, api_model)?))
            }
            DataType::Boxed(inner_type) => {
                Ok(format!("Box<{}>", self.convert_data_type_to_rust(inner_type, api_model)?))
            }
        }
    }

    /// Convert PrimitiveType to Rust type string
    fn convert_primitive_type_to_rust(&self, primitive_type: &PrimitiveType) -> String {
        match primitive_type {
            PrimitiveType::Boolean => "bool".to_string(),
            PrimitiveType::Long => "i64".to_string(),
            PrimitiveType::Double => "f64".to_string(),
            PrimitiveType::String => "String".to_string(),
            PrimitiveType::Binary => "Vec<u8>".to_string(),
            PrimitiveType::Secret => "String".to_string(),
            PrimitiveType::DateTime => "String".to_string(),
            PrimitiveType::Uri => "String".to_string(),
            PrimitiveType::Opaque => "serde_json::Value".to_string(),
            PrimitiveType::Object => "indexmap::IndexMap<String, serde_json::Value>".to_string(),
        }
    }

    /// Convert a full type name to a Rust path
    fn convert_full_type_to_rust_path(&self, full_name: &str) -> String {
        let parts: Vec<&str> = full_name.split('.').collect();
        if parts.len() == 1 {
            return parts[0].to_case(Case::Pascal);
        }
        
        let mut path_parts = Vec::new();
        // Convert all but the last part to snake_case module names
        for part in &parts[..parts.len()-1] {
            path_parts.push(safe_module_name(part));
        }
        // Convert the last part to PascalCase struct/enum name
        path_parts.push(parts[parts.len()-1].to_case(Case::Pascal));
        
        format!("crate::{}", path_parts.join("::"))
    }

}


/// Helper function to convert a string to a Rust enum variant name.
/// We need to escape arbitrary strings to make them valid Rust enum variant names.
/// First character should be a letter or underscore. If first character is a number, 
/// we prefix the value with an underscore.
/// Second and further characters can be letters, numbers or underscores. If not, 
/// we replace the character with an underscore.
fn convert_to_rust_enum_variant_name(s: &str) -> String {
    if s.is_empty() {
        return "_".to_string();
    }

    let mut result = String::new();
    if s.chars().next().unwrap().is_digit(10) {
        result.push('_');
    }
    for c in s.chars() {
        if c.is_alphanumeric() || c == '_' {
            result.push(c);
        }
    }
    result.to_case(Case::Pascal)
}