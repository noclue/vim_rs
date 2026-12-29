# Loader Module Documentation

## Overview

The `loader` module is responsible for converting OpenAPI 3.0 specifications into our internal `ApiModel` representation. It was refactored from a monolithic `loader.rs` file into a modular structure for better maintainability and focused testing.

## Architecture

```
loader/
├── mod.rs                    # Main orchestrator and public API
├── data_structures.rs        # Enum/struct conversion logic
├── type_conversion.rs        # Schema to DataType mapping and reference resolution
├── operations.rs             # Interface and operation loading
├── parameters.rs             # Parameter loading and resolution
├── request_body.rs           # Request body loading and resolution
├── response.rs               # Response loading and error schema collection
├── validation.rs             # Advanced OpenAPI construct validation
├── enum_docs.rs              # Enum description parsing
├── circular_references.rs    # Circular reference detection and fixing
└── README.md                 # This file
```

## Module Responsibilities

### `mod.rs` - Main Orchestrator
- **Primary Function**: `load_api_model_from_openapi(OpenAPI) -> (ApiModel, Vec<Error>)`
- **Responsibilities**:
  - Orchestrates the entire loading process
  - Manages error collection across all modules
  - Integrates circular reference detection and automatic fixing
  - Contains comprehensive test suite for end-to-end functionality

### `data_structures.rs` - Data Structure Conversion
- **Functions**: `to_enum()`, `to_structure()`
- **Responsibilities**:
  - Converts OpenAPI schemas to internal `Enum` and `Structure` models
  - Handles field parsing and type mapping
  - Manages optional field wrapping based on OpenAPI `required` arrays

### `type_conversion.rs` - Type System
- **Functions**: `resolve_schema_ref()`, `map_schema_to_datatype()`, `get_schemas()`
- **Responsibilities**:
  - Maps OpenAPI schema types to internal `DataType` enum
  - Resolves `$ref` references within `#/components/schemas/`
  - Handles primitive types, arrays, maps, and complex types

### `operations.rs` - API Operations
- **Functions**: `load_interfaces_from_openapi()`, `load_operations_from_openapi()`
- **Responsibilities**:
  - Parses OpenAPI `tags` to create `Interface` structs
  - Loads operations from `paths` and associates them with interfaces
  - Handles missing tags by creating "Default" interface
  - Logs errors for problematic cases (multiple tags, missing operationId)

### `parameters.rs` - Parameter Loading
- **Functions**: `load_parameters_from_operation()`, `load_parameter_from_openapi()`, `validate_parameter_type()`
- **Responsibilities**:
  - Loads parameters from both `PathItem` and `Operation` levels
  - Resolves parameter references within `#/components/parameters/`
  - Handles path, query, header, and cookie parameters
  - Provides detailed error context with path and verb information
  - Validates parameter types according to vSphere API requirements:
    - Path and Header parameters must be primitive types (including enums)
    - Query parameters can be primitive types, arrays of primitive types, or structures with only primitive/array fields
  - Supports enum parameters (serialize to strings, treated as primitive types)

### `request_body.rs` - Request Body Loading
- **Functions**: `load_request_body_from_operation()`, `resolve_request_body()`, `resolve_request_body_ref()`
- **Responsibilities**:
  - Loads request bodies from OpenAPI operations
  - Resolves request body references within `#/components/requestBodies/`
  - Supports `application/json` and `application/x-www-form-urlencoded` media types
  - Handles required vs optional request bodies based on `required` field
  - Provides detailed error context with path and method information
  - Integrates schema reference resolution for request body schemas

### `response.rs` - Response Loading
- **Functions**: `load_responses_from_operation()`, `load_success_response()`, `load_error_schema()`, `resolve_allof_to_base_type()`
- **Responsibilities**:
  - Loads responses from OpenAPI operations
  - Handles single success response (first 2xx, logs error for multiple 2xx)
  - Collects error schemas in `HashSet<DataType>` for unique error types
  - Resolves `allOf` chains for error schemas to find base error types
  - Validates content types (logs error for non-JSON, continues as JSON)
  - Resolves response references within `#/components/responses/`
  - Supports primitive types, arrays, and schema references in responses
  - Provides detailed error context with path and method information
  - Logs errors for unexpected status codes (not 2xx, 4xx, or 5xx)
  - Collects all errors encountered and returns successfully processed data

### `validation.rs` - Advanced Construct Validation
- **Functions**: `validate_advanced_constructs()`
- **Responsibilities**:
  - Validates unsupported OpenAPI constructs (`oneOf`, `anyOf`)
  - Validates `allOf` patterns (must have exactly one reference item)
  - Validates discriminator configurations
  - Reports validation errors for problematic schemas

### `enum_docs.rs` - Enum Documentation
- **Functions**: `parse_enum_descriptions()`
- **Responsibilities**:
  - Parses enum value descriptions from OpenAPI schema descriptions
  - Handles multi-line descriptions and edge cases
  - Integrates with vCenter API enum descriptions

### `circular_references.rs` - Circular Reference Management
- **Functions**: `find_circular_references()`, `apply_circular_reference_fixes()`
- **Responsibilities**:
  - Detects circular references that would cause Rust compiler sizing issues
  - Provides intelligent suggestions for breaking cycles via boxing
  - Automatically applies fixes to resolve circular references
  - Distinguishes between inline cycles (problematic) and heap-allocated cycles (safe)

## Key Features

### 1. Automatic Circular Reference Resolution
The loader automatically detects and fixes circular references:
```rust
// Detects: Type -> GenericInstantiation -> Type
// Applies: Boxes problematic fields to break cycles
// Result: ApiModel free of circular references
```

### 2. Comprehensive Error Handling
All modules collect and return errors with context:
- Schema validation errors
- Reference resolution failures
- Parameter loading issues
- Circular reference detection and fixes

### 3. Modular Testing
Each module has its own focused test suite:
- **80 total tests** (up from 39 original)
- Module-specific test coverage
- Integration tests in `mod.rs`
- Real-world testing with vCenter API
- Comprehensive parameter validation testing including enum support
- Complete request body loading with reference resolution testing
- Complete response loading with error schema collection testing

## Usage

```rust
use auto_model::loader::load_api_model_from_openapi;

let openapi_spec: OpenAPI = serde_json::from_str(json_content)?;
let (api_model, errors) = load_api_model_from_openapi(openapi_spec);

// Handle any errors (including circular reference notifications)
for error in &errors {
    eprintln!("Warning: {}", error);
}

// Use the ApiModel (guaranteed to be free of circular references)
```

## Error Types

The loader returns various error types for different scenarios:

1. **Validation Errors**: Unsupported OpenAPI constructs
2. **Reference Errors**: Unresolvable `$ref` pointers
3. **Parameter Errors**: Invalid parameter configurations
4. **Circular Reference Notifications**: Detected and fixed cycles
5. **Schema Errors**: Invalid schema configurations

## Testing Strategy

### Unit Tests
Each module contains focused unit tests for its specific functionality:
- `data_structures.rs`: 5 tests for enum/struct conversion
- `type_conversion.rs`: 4 tests for type mapping and reference resolution
- `operations.rs`: 4 tests for interface and operation loading
- `parameters.rs`: 8 tests for parameter loading and validation (including enum support)
- `request_body.rs`: 10 tests for request body loading and reference resolution
- `response.rs`: 7 tests for response loading and error schema collection
- `validation.rs`: 7 tests for advanced construct validation
- `enum_docs.rs`: 5 tests for enum description parsing
- `circular_references.rs`: 10 tests for circular reference detection

### Integration Tests
`mod.rs` contains comprehensive integration tests:
- End-to-end OpenAPI loading
- Complex schema scenarios
- Error condition handling
- Real-world API patterns

### Real-World Testing
`circular_reference_test.rs` provides real-world testing with the vCenter API:
- Tests with actual large-scale API specifications
- Validates circular reference detection and fixing
- Ensures performance with complex schemas

## Future Development

### Potential Enhancements
1. **Performance Optimization**: Parallel processing of large schemas
2. **Additional OpenAPI Features**: Support for more advanced constructs
3. **Custom Validation Rules**: User-configurable validation
4. **Schema Caching**: Cache resolved schemas for performance

### Maintenance Notes
- All modules maintain backward compatibility
- Error handling is consistent across all modules
- Test coverage should be maintained at current levels
- Circular reference detection is automatic and transparent

## Migration History

This module was refactored from a monolithic `loader.rs` file using an incremental approach:
1. Created modular structure
2. Moved functions one module at a time
3. Updated imports and tests incrementally
4. Maintained all tests passing throughout the process
5. Integrated circular reference detection as final step

The refactoring improved code organization, testability, and maintainability while preserving all existing functionality. 