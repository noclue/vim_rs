# Code Generation

## Overview

The code generator is a Rust application that processes OpenAPI 3.0 specifications and generates Rust code for the `bindings` module within the existing vc_auto crate. The generator is designed to be stable between runs on the same input specification and preserves the existing vc_auto project structure while only regenerating the bindings module.

## Current Implementation Status

### ✅ **COMPLETED PHASES**

#### 1. Data Model Generation - 100% Complete
- **Primitive Types**: All primitive types implemented and tested
- **Enum Generation**: 329 enum files generated successfully, all 481 enums from ApiModel properly converted
- **Struct Generation**: Complete struct generation with comprehensive testing
- **Polymorphic Unions**: Implemented with discriminator patterns and allOf constructs
- **Circular References**: Handled with stable Box<> selection algorithm
- **Field Ordering**: Preserved using IndexMap for stable generation
- **Optional Types**: Full Option<T> handling for required vs optional fields
- **Additional Properties**: Extensibility with `#[serde(flatten)]` for unknown fields

#### 2. Module Structure Generation - 100% Complete
- **Hierarchical Module Tree**: Implemented with proper Rust module hierarchy
- **Directory Structure**: Generated for vc_auto crate's `bindings` module with proper organization
- **Naming Conventions**: Rust naming conventions with keyword safety
- **Module Hierarchy**: Proper module hierarchy with re-exports
- **Integration**: Seamlessly integrates with existing vc_auto project structure

### 🔄 **NEXT PHASE: Interface Generation**

The next major milestone is implementing interface generation, which will include:

#### Interface Structs
- Generate one struct per OpenAPI tag value
- Group all operations marked with the tag in the struct
- Implement proper naming conventions (hierarchical module names)

#### Operation Methods
- Parse OpenAPI operations and generate async method signatures
- Handle different HTTP methods (GET, POST, PUT, DELETE, etc.)
- Generate proper method names from operationId

#### Parameter Handling
- **Path Parameters**: Always required, generate as method parameters
- **Query Parameters**: Handle required vs optional, support complex types
- **Header Parameters**: Authentication and metadata headers
- **Request Bodies**: JSON and multipart form data handling

#### Response and Error Handling
- **Success Responses**: Parse response schemas and generate return types
- **Error Responses**: Handle vapi and oauth2 error families
- **HTTP Details**: Status codes, headers, and response body handling

## Generation Workflow

### 1. OpenAPI Specification Loading ✅ **IMPLEMENTED**
- Load and parse OpenAPI 3.0 specification from JSON
- Validate specification structure and required fields
- Extract components (schemas, operations, tags, etc.)

### 2. Data Model Analysis ✅ **IMPLEMENTED**
- **Schema Analysis**: Parse all schemas and identify types
- **Enum Detection**: Identify string schemas with enum constraints
- **Struct Analysis**: Parse object schemas and field definitions
- **Type Resolution**: Resolve schema references and build type hierarchy
- **Circular Reference Detection**: Identify and resolve circular dependencies

### 3. Code Generation ✅ **IMPLEMENTED**
- **Module Structure**: Generate hierarchical module tree within the `bindings` module
- **Enum Generation**: Generate Rust enums with serde support
- **Struct Generation**: Generate Rust structs with serde support
- **Polymorphic Unions**: Generate discriminator-based enum types
- **Field Handling**: Generate fields with proper types and documentation
- **Project Integration**: Preserve existing vc_auto project structure and dependencies

### 4. Interface Generation 🔄 **TO BE IMPLEMENTED**
- **Tag Analysis**: Parse OpenAPI tags and group operations
- **Operation Parsing**: Extract operation details (parameters, responses, etc.)
- **Method Generation**: Generate async method signatures
- **Parameter Mapping**: Map OpenAPI parameters to Rust method parameters
- **Response Handling**: Generate return types and error handling

### 5. Client Generation 🔄 **TO BE IMPLEMENTED**
- **Connection Management**: Handle connection settings and authentication
- **HTTP Client**: Implement HTTP request/response handling
- **Error Handling**: Implement comprehensive error handling
- **Authentication**: Support various authentication methods

## Generated Code Structure

### Project Organization
The `vc_auto` crate is organized as follows:

```
vc_auto/
├── Cargo.toml          # Static project configuration
├── src/
│   ├── lib.rs          # Static core library with bindings re-export
│   └── bindings/       # Generated API bindings (regenerated on each run)
│       ├── mod.rs      # Generated module declarations
│       ├── appliance/  # Generated appliance module
│       ├── vcenter/    # Generated vcenter module
│       └── ...         # Other generated modules
```

### Data Types ✅ **IMPLEMENTED**
```rust
// Primitive types
pub type Boolean = bool;
pub type Long = i64;
pub type Double = f64;
pub type String = String;
pub type Binary = Vec<u8>;
pub type Secret = String;
pub type DateTime = String;
pub type Uri = String;
pub type Opaque = serde_json::Value;
pub type Object = IndexMap<String, serde_json::Value>;

// Enums with unknown value handling
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum AutoRollbackState {
    #[serde(rename = "ROLLBACK_NOT_STARTED")]
    RollbackNotStarted,
    // ... other variants
    #[serde(untagged)]
    Other_(String),
}

// Structs with serde support
#[derive(Debug, Serialize, Deserialize)]
pub struct ProxyConfiguration {
    pub proxy_settings_source: ProxySettingsSource,
    pub https_proxy_config: Option<String>,
    #[serde(flatten)]
    pub additional_properties_: IndexMap<String, serde_json::Value>,
}

// Polymorphic unions
pub enum ErrorBase {
    Error(Error),
    InvalidClient(InvalidClient),
    // ... other variants
    #[serde(untagged)]
    Other_(indexmap::IndexMap<String, serde_json::Value>),
}
```

### Interface Structure 🔄 **TO BE IMPLEMENTED**
```rust
// Generated in bindings module
pub mod bindings {
    pub mod appliance {
        pub mod local_accounts {
            pub struct Policy {
                // Client configuration
            }
            
            impl Policy {
                pub fn new(client: &Client) -> Self {
                    // Implementation
                }
                
                pub async fn get(&self) -> Result<policy::Info, ApiError<vapi::std::errors::ErrorEnum>> {
                    // Implementation
                }
            }
        }
    }
}
```

## Testing Strategy ✅ **IMPLEMENTED**

### Data Model Testing
- **Compilation Tests**: Ensure generated code compiles without errors
- **Serialization Tests**: Test JSON serialization/deserialization
- **Round-trip Tests**: Verify data consistency through serialization cycles
- **Edge Cases**: Test optional fields, nested structures, and complex types
- **Integration Tests**: Test with vcauto_test project
- **Project Integration**: Verify bindings integrate correctly with existing vc_auto structure

### Interface Testing 🔄 **TO BE IMPLEMENTED**
- **Method Generation**: Verify correct method signatures
- **Parameter Handling**: Test parameter type generation
- **Response Types**: Verify return type generation
- **Error Handling**: Test error type generation

## Future Enhancements

### Performance Optimizations
- **Parallel Generation**: Generate multiple files in parallel
- **Incremental Generation**: Only regenerate changed components
- **Caching**: Cache parsed OpenAPI specifications

### Code Quality Improvements
- **Documentation**: Generate comprehensive API documentation
- **Examples**: Include usage examples in generated code
- **Validation**: Add runtime validation for generated types

### Extended OpenAPI Support
- **Additional Formats**: Support for YAML specifications
- **Custom Extensions**: Handle vendor-specific OpenAPI extensions
- **Schema Evolution**: Support for schema versioning and migration

## Implementation Notes

### Stability Requirements
- **Deterministic Output**: Same input should produce identical output
- **Field Ordering**: Preserve field order from OpenAPI specification
- **Naming Consistency**: Consistent naming across all generated components

### Error Handling
- **Graceful Degradation**: Continue processing when possible
- **Clear Error Messages**: Provide actionable error information
- **Error Collection**: Collect all errors before stopping

### Code Style
- **Rust Conventions**: Follow Rust naming and style guidelines
- **Documentation**: Generate comprehensive doc comments
- **Type Safety**: Maximize compile-time type safety

## Progress Tracking

### Current Status
- **Data Model Generation**: ✅ **100% Complete**
- **Module Structure Generation**: ✅ **100% Complete (including bindings integration)**
- **Interface Generation**: 🔄 **0% Complete (Next Priority)**
- **Client Generation**: 🔄 **0% Complete**
- **Overall Progress**: **45% Complete (2.5/5 phases)**

### Next Milestones
1. **Interface Generation**: Implement operation parsing and method generation
2. **Parameter Handling**: Complete parameter and request body handling
3. **Response Types**: Implement response and error type generation
4. **Client Generation**: Begin client abstraction implementation

### Long-term Goals
- **Production Ready**: Stable, well-tested code generation
- **Performance**: Fast generation for large specifications
- **Maintainability**: Easy to extend and modify
- **Documentation**: Comprehensive user and developer documentation 