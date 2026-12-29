# Enum Documentation Parsing

This document describes the enum documentation parsing feature implemented in the `auto_build` crate.

## Overview

The enum documentation parsing feature extracts individual enum value descriptions from the OpenAPI schema description field. This allows the generated Rust enums to include proper documentation for each enum variant.

## How It Works

### Input Format

The OpenAPI schema description field contains enum value descriptions in a specific format:

```json
{
  "type": "string",
  "description": "The Appliance.AutoRollbackState enumerated type defines the sub status that can be reported for the auto rollback state during failed operation.\n\nPossible values:\n  - `ROLLBACK_NOT_STARTED`: The auto rollback is not started yet.\n  - `ROLLBACK_IN_PROGRESS`: The auto rollback is in progress.\n  - `ROLLBACK_SUCCEEDED`: The auto rollback is successful.\n  - `ROLLBACK_FAILED`: The auto rollback is failed.\n\n\nThis enumeration was added in __vSphere API 9.0.0.0__.",
  "enum": [
    "ROLLBACK_NOT_STARTED",
    "ROLLBACK_IN_PROGRESS",
    "ROLLBACK_SUCCEEDED",
    "ROLLBACK_FAILED"
  ]
}
```

### Parsing Logic

The `parse_enum_descriptions` function in `src/auto_model/enum_docs.rs` extracts value-description pairs by:

1. Looking for the "Possible values:" section in the description
2. Finding the end boundary by looking for three consecutive newlines (`\n\n\n`)
3. Parsing each line that matches the pattern `  - `VALUE`: Description`
4. Capturing multi-line descriptions that continue on subsequent lines, preserving original formatting
5. Creating a HashMap mapping enum values to their descriptions

### Output

The parsed descriptions are stored in the `EnumValue.description` field, which will be used to generate Rust documentation comments for each enum variant.

## Implementation Details

### Files Modified

1. **`src/auto_model/loader.rs`**:
   - Updated `to_enum` function to use `parse_enum_descriptions`
   - Made `to_enum` function public for testing
   - Added import for `parse_enum_descriptions`

2. **`src/auto_model/enum_docs.rs`** (new file):
   - Contains the `parse_enum_descriptions` function
   - Includes comprehensive test cases with real vCenter enum data
   - Provides sample enum data extracted from `vcenter.json`

3. **`src/auto_model/mod.rs`**:
   - Added `enum_docs` module

### Key Functions

#### `parse_enum_descriptions(description: &str) -> HashMap<&str, String>`

Parses enum value descriptions from the OpenAPI schema description field.

**Parameters:**
- `description`: The description field from the OpenAPI schema

**Returns:**
- A HashMap mapping enum values to their descriptions

**Example:**
```rust
let description = "Possible values:\n  - `VALUE1`: First value description.\n  - `VALUE2`: Second value description with\n    multi-line formatting.";
let descriptions = parse_enum_descriptions(description);
// Returns: HashMap { 
//   "VALUE1" => "First value description.", 
//   "VALUE2" => "Second value description with\n    multi-line formatting." 
// }
```

## Test Coverage

The implementation includes comprehensive test coverage:

1. **`test_parse_enum_descriptions`**: Tests parsing with real vCenter enum data
2. **`test_parse_enum_descriptions_edge_cases`**: Tests edge cases like missing descriptions, malformed entries
3. **`test_parse_enum_descriptions_with_multiline_descriptions`**: Tests handling of multi-line descriptions
4. **`test_complex_enum_with_multiline_and_trailing_text`**: Tests complex enum with multi-line descriptions and trailing text
5. **`test_real_vcenter_enum_integration`**: Integration test with the `to_enum` function
6. **`test_enum_conversion_with_descriptions`**: Tests the updated `to_enum` function

## Sample Data

The test suite includes real enum examples from `vcenter.json`:

- `Appliance.AutoRollbackState`
- `Appliance.Monitoring.IntervalType`
- `Appliance.Networking.Mode`
- `Appliance.Health.Databasestorage.HealthLevel`
- `Esx.Settings.Clusters.Enablement.Software.CheckType` (complex multi-line descriptions)

## Generated Output

With this feature, the generated Rust enums will include proper documentation:

```rust
/// The Appliance.AutoRollbackState enumerated type defines the sub status that can be reported for the auto rollback state during failed operation.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum AutoRollbackState {
    /// The auto rollback is not started yet.
    #[serde(rename = "ROLLBACK_NOT_STARTED")]
    RollbackNotStarted,
    /// The auto rollback is in progress.
    #[serde(rename = "ROLLBACK_IN_PROGRESS")]
    RollbackInProgress,
    /// The auto rollback is successful.
    #[serde(rename = "ROLLBACK_SUCCEEDED")]
    RollbackSucceeded,
    /// The auto rollback is failed.
    #[serde(rename = "ROLLBACK_FAILED")]
    RollbackFailed,
    /// Enumeration value not known at compile time.
    #[serde(untagged)]
    Other_(String),
}
```

## Limitations

1. **Format dependency**: The parser relies on the specific format used in vCenter API documentation. If the format changes, the parser would need to be updated.

2. **Trailing text detection**: The parser uses three consecutive newlines (`\n\n\n`) as the boundary marker, which is specific to the vCenter API documentation format.

## Future Improvements

1. **More robust parsing**: Add support for variations in the documentation format
2. **Performance optimization**: Consider caching parsed descriptions for large schemas
3. **Error handling**: Add more detailed error messages for malformed descriptions
4. **Flexible boundary detection**: Support different boundary markers for different documentation formats 