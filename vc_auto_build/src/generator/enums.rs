use anyhow::Result;
use std::{io::Read, path::Path};
use std::collections::HashMap;
use std::fs;
use crate::auto_model::model::{ApiModel, Module, Enum, EnumValue};
use crate::printer::{Printer, FilePrinter, IndentType};
use indexmap::IndexMap;
use convert_case::{Case, Casing};
use check_keyword::CheckKeyword;


pub struct EnumGenerator {
    printer: FilePrinter,
}

impl Printer for EnumGenerator {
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

impl EnumGenerator {
    pub fn new(file: std::fs::File) -> Self {
        Self {
            printer: FilePrinter::new(file, Some(IndentType::Space), Some(4)),
        }
    }

    /// Generate Rust enum from ApiModel enum data
    pub fn generate_enum(&mut self, enum_data: &Enum) -> Result<(), Box<dyn std::error::Error>> {
        // Generate documentation from description
        self.generate_documentation(&enum_data.description)?;
        
        // Generate enum declaration
        self.printer.println(&format!("#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Hash)]"))?;
        self.printer.println(&format!("pub enum {} {{", enum_data.full_name.split('.').last().unwrap()))?;
        
        self.printer.indent();
        
        // Generate enum variants
        for value in &enum_data.values {
            // Generate documentation for each variant
            self.generate_documentation(&value.description)?;
            
            // Generate serde rename annotation
            self.printer.println(&format!("#[serde(rename = \"{}\")]", value.name))?;
            
            // Generate variant name using Rust naming conventions
            let variant_name = self.convert_to_rust_enum_variant(&value.name);
            self.printer.println(&format!("{},", variant_name))?;
        }
        
        // Generate Other_ variant for unknown values
        self.printer.println("/// Enumeration value not known at compile time.")?;
        self.printer.println("#[serde(untagged)]")?;
        self.printer.println("Other_(String),")?;
        
        self.printer.dedent();
        self.printer.println("}")?;
        self.printer.newline()?;
        
        Ok(())
    }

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

    /// Convert enum value name to Rust enum variant naming convention
    fn convert_to_rust_enum_variant(&self, name: &str) -> String {
        // Convert to PascalCase and ensure it's a safe identifier
        name.to_case(Case::Pascal).into_safe()
    }
}
