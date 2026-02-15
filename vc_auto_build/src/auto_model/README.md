# Auto Model Module

The `auto_model` module is the core component of the `auto_build` crate that converts vSphere Automation OpenAPI specifications into Rust bindings. This module defines the data structures and types that represent the API model extracted from OpenAPI specifications.

## Overview

The auto_model module provides a complete representation of vSphere API specifications, including:
- **Data Structures**: Rust structs representing API objects
- **Enums**: Rust enums representing API enumerated types
- **Interfaces**: API service interfaces with operations
- **Module Organization**: Hierarchical module structure for organizing types
- **Type System**: Comprehensive type system supporting all OpenAPI data types

## Core Types

### ApiModel

The root container that holds all API components:

```rust
pub struct ApiModel {
    pub structs: IndexMap<String, Structure>,      // All data structures
    pub enums: IndexMap<String, Enum>,            // All enumerated types
    pub interfaces: IndexMap<String, Interface>,  // All service interfaces
    pub module_tree: Module,                      // Hierarchical module organization
}
```

### Module

Represents a namespace or module in the API hierarchy:

```rust
pub struct Module {
    pub name: String,                                    // Module name (e.g., "appliance", "vcenter")
    pub data_structures: IndexMap<String, String>,      // Structs in this module
    pub enums: IndexMap<String, String>,                // Enums in this module
    pub interfaces: IndexMap<String, String>,           // Interfaces in this module
    pub submodules: IndexMap<String, Module>,           // Nested submodules
}
```

Modules organize the API into logical namespaces, making the generated Rust code more organized and easier to navigate.

## Data Structure Types

### Structure

Represents a Rust struct that maps to an OpenAPI schema object:

```rust
pub struct Structure {
    pub full_name: String,                    // Full OpenAPI name (e.g., "Content.Type.Ovf.DiskController")
    pub description: String,                  // Documentation description
    pub fields: IndexMap<String, Field>,     // Struct fields
    pub base_type: Option<String>,           // Inheritance base type (if derived)
    pub discriminator: Option<DiscriminatorInfo>, // Polymorphic discriminator info
}
```

**Example OpenAPI to Rust mapping:**
```json
{
  "Content.Type.Ovf.DiskController": {
    "type": "object",
    "properties": {
      "name": {"type": "string", "description": "Name of the disk controller"},
      "type": {"type": "string", "description": "Disk controller type"}
    }
  }
}
```

Becomes:
```rust
pub struct DiskController {
    pub name: String,
    pub r#type: Option<String>,
}
```

### Field

Represents a single field within a structure:

```rust
pub struct Field {
    pub name: String,           // Field name
    pub data_type: DataType,    // Field type (primitive, array, object, etc.)
    pub description: String,    // Field documentation
}
```

### DiscriminatorInfo

Handles polymorphic types and inheritance in OpenAPI:

```rust
pub struct DiscriminatorInfo {
    pub property_name: String,                    // Discriminator field name
    pub mapping: IndexMap<String, String>,       // Value to type mapping
}
```

## Enumeration Types

### Enum

Represents a Rust enum that maps to OpenAPI enumerated types:

```rust
pub struct Enum {
    pub full_name: String,           // Full OpenAPI name
    pub description: String,         // Enum documentation
    pub values: Vec<EnumValue>,     // Enum variants
}
```

**Example OpenAPI to Rust mapping:**
```json
{
  "DiskType": {
    "type": "string",
    "enum": ["SSD", "HDD"],
    "description": "Type of disk"
  }
}
```

Becomes:
```rust
pub enum DiskType {
    SSD,
    HDD,
}
```

### EnumValue

Represents a single enum variant:

```rust
pub struct EnumValue {
    pub name: String,        // Variant name
    pub description: String, // Variant documentation
}
```

## Interface Types

### Interface

Represents an API service interface with operations:

```rust
pub struct Interface {
    pub name: String,                                    // Interface name (e.g., "Appliance.Access.Consolecli")
    pub description: String,                             // Interface documentation
    pub operations: IndexMap<String, Operation>,         // Available operations
}
```

### Operation

Represents a single API operation (HTTP endpoint):

```rust
pub struct Operation {
    pub name: String,                                    // Operation name
    pub method: String,                                  // HTTP method (GET, POST, etc.)
    pub path: String,                                    // API endpoint path
    pub parameters: IndexMap<String, Parameter>,         // Operation parameters
    pub request_body: Option<RequestBody>,               // Request body schema
    pub success_response: Option<Response>,              // Success response schema
    pub error_schemas: HashSet<DataType>,                // Error response schemas
}
```

### Parameter

Represents an operation parameter:

```rust
pub struct Parameter {
    pub name: String,                    // Parameter name
    pub location: ParameterLocation,     // Where parameter is located (path, query, header)
    pub data_type: DataType,            // Parameter type
    pub description: String,            // Parameter documentation
}
```

**Parameter Locations:**
- `Path`: URL path parameters (e.g., `/vms/{vm_id}`)
- `Query`: Query string parameters (e.g., `?filter=active`)
- `Header`: HTTP header parameters

### RequestBody

Represents the request body for operations:

```rust
pub struct RequestBody {
    pub description: String,     // Body description
    pub data_type: DataType,    // Body schema type
    pub media_type: MediaType,  // Content type (JSON, form-encoded)
}
```

### Response

Represents an operation response:

```rust
pub struct Response {
    pub status_code: HttpStatusCode,  // HTTP status code
    pub description: String,          // Response description
    pub content: DataType,            // Response content schema
}
```

## Type System

### DataType

The core type system that represents all possible data types:

```rust
pub enum DataType {
    Primitive(PrimitiveType),      // Basic types (bool, string, number, etc.)
    Array(Box<DataType>),          // Array of another type
    Set(Box<DataType>),            // Set of another type (unique items)
    Map(Box<DataType>),            // Map/object with dynamic keys
    Enum(String),                  // Reference to enum type
    Object(String),                // Reference to object type
    Optional(Box<DataType>),       // Optional/nullable type
    Boxed(Box<DataType>),          // Boxed type for circular references
}
```

### PrimitiveType

Represents OpenAPI primitive types:

```rust
pub enum PrimitiveType {
    Boolean,    // true/false values
    Long,       // 64-bit integers
    Double,     // 64-bit floating point
    String,     // Text strings
    Binary,     // Binary data (base64 encoded)
    Secret,     // Sensitive data (suppresses logging)
    DateTime,   // ISO 8601 date-time strings
    Uri,        // URL/URI strings
    Opaque,     // Runtime-known types ("any")
    Object,     // Schemaless objects
}
```

## Special Types

### MediaType

Represents HTTP content types:

```rust
pub enum MediaType {
    Json,              // application/json
    FormUrlEncoded,    // application/x-www-form-urlencoded
}
```

### HttpStatusCode

Type alias for HTTP status codes:

```rust
pub type HttpStatusCode = u16;
```

## Usage Examples

### Creating an API Model

```rust
use auto_model::ApiModel;
use openapi30::OpenAPI;

// Load OpenAPI specification
let openapi_spec: OpenAPI = /* ... */;

// Convert to ApiModel
let api_model: ApiModel = openapi_spec.try_into()?;

// Access components
for (name, structure) in &api_model.structs {
    println!("Struct: {} -> {}", name, structure.get_rust_name());
}

for (name, enum_type) in &api_model.enums {
    println!("Enum: {} with {} variants", name, enum_type.values.len());
}
```

### Working with Modules

```rust
fn print_module_tree(module: &Module, indent: usize) {
    let spaces = "  ".repeat(indent);
    println!("{}Module: {}", spaces, module.name);
    
    for (name, _) in &module.data_structures {
        println!("{}  Struct: {}", spaces, name);
    }
    
    for (name, submodule) in &module.submodules {
        print_module_tree(submodule, indent + 1);
    }
}

// Print the entire module hierarchy
print_module_tree(&api_model.module_tree, 0);
```

### Type Checking

```rust
fn analyze_field_type(field: &Field) {
    match &field.data_type {
        DataType::Primitive(prim) => {
            println!("Field {} is primitive: {:?}", field.name, prim);
        }
        DataType::Array(item_type) => {
            println!("Field {} is array of {:?}", field.name, item_type);
        }
        DataType::Optional(inner_type) => {
            println!("Field {} is optional {:?}", field.name, inner_type);
        }
        DataType::Object(type_name) => {
            println!("Field {} references object: {}", field.name, type_name);
        }
        _ => {
            println!("Field {} has complex type: {:?}", field.name, field.data_type);
        }
    }
}
```

## Key Features

1. **Complete OpenAPI Coverage**: Supports all OpenAPI 3.0 features including inheritance, polymorphism, and complex types
2. **Rust-Native Types**: All types are designed to map cleanly to Rust constructs
3. **Circular Reference Handling**: Built-in support for breaking circular references using `Box<T>`
4. **Module Organization**: Hierarchical module structure for clean code organization
5. **Comprehensive Documentation**: Rich documentation support for all API elements
6. **Type Safety**: Strong typing throughout the system for compile-time safety

## Architecture

The auto_model module follows a clean separation of concerns:

- **`model.rs`**: Core type definitions and structures
- **`loader/`**: OpenAPI parsing and model construction
  - **`mod.rs`**: Main loader orchestration
  - **`data_structures.rs`**: Structure parsing logic
  - **`enums.rs`**: Enum parsing logic
  - **`operations.rs`**: Operation parsing logic
  - **`parameters.rs`**: Parameter parsing logic
  - **`type_conversion.rs`**: OpenAPI to Rust type conversion
  - **`circular_references.rs`**: Circular reference detection and resolution
  - **`validation.rs`**: Model validation logic

This architecture ensures that the model is both comprehensive and maintainable, providing a solid foundation for generating high-quality Rust bindings from vSphere API specifications.
