/// Helper functions for proxy implementation
/// 
/// This module provides utilities for path encoding, query parameter serialization,
/// and other common proxy operations following the PROXY_GENERATION_PLAN.md specifications.

use std::collections::HashMap;

/// Percent-encode path segments for URL construction
/// 
/// Encodes RFC3986 reserved characters and non-ASCII characters for safe URL path usage.
pub fn encode_path_segment(s: &str) -> String {
    percent_encoding::percent_encode(
        s.as_bytes(),
        percent_encoding::NON_ALPHANUMERIC
    ).to_string()
}

/// Serialize query parameters as key-value pairs
/// 
/// Handles multi-valued parameters by allowing duplicate keys in the result vector.
/// This preserves order and handles both comma-collapsed and repeated parameter styles.
pub fn serialize_query_params(params: &HashMap<String, Vec<String>>) -> Vec<(String, String)> {
    let mut result = Vec::new();
    
    // Sort keys for deterministic output
    let mut keys: Vec<&String> = params.keys().collect();
    keys.sort();
    
    for key in keys {
        if let Some(values) = params.get(key) {
            for value in values {
                result.push((key.clone(), value.clone()));
            }
        }
    }
    
    result
}

/// Convert a single value to a query parameter value
/// 
/// Handles proper string conversion for different types including enums
/// that use serde rename attributes for wire format.
pub fn value_to_query_string<T: serde::Serialize>(value: &T) -> Result<String, serde_json::Error> {
    // For enums and complex types, serialize to JSON first to get the wire format
    match serde_json::to_value(value)? {
        serde_json::Value::String(s) => Ok(s),
        serde_json::Value::Number(n) => Ok(n.to_string()),
        serde_json::Value::Bool(b) => Ok(b.to_string()),
        other => Ok(serde_json::to_string(&other)?),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_encode_path_segment() {
        assert_eq!(encode_path_segment("simple"), "simple");
        assert_eq!(encode_path_segment("vm-123"), "vm%2D123");
        assert_eq!(encode_path_segment("test/path"), "test%2Fpath");
        assert_eq!(encode_path_segment("user@domain"), "user%40domain");
    }

    #[test]
    fn test_serialize_query_params() {
        let mut params = HashMap::new();
        params.insert("single".to_string(), vec!["value1".to_string()]);
        params.insert("multiple".to_string(), vec!["value2".to_string(), "value3".to_string()]);
        params.insert("empty".to_string(), vec![]);

        let result = serialize_query_params(&params);
        
        // Should be sorted by key and include all values
        assert!(result.contains(&("single".to_string(), "value1".to_string())));
        assert!(result.contains(&("multiple".to_string(), "value2".to_string())));
        assert!(result.contains(&("multiple".to_string(), "value3".to_string())));
        
        // Empty values should not appear
        assert!(!result.iter().any(|(k, _)| k == "empty"));
    }

    #[test]
    fn test_value_to_query_string() {
        assert_eq!(value_to_query_string(&"test").unwrap(), "test");
        assert_eq!(value_to_query_string(&123).unwrap(), "123");
        assert_eq!(value_to_query_string(&true).unwrap(), "true");
        assert_eq!(value_to_query_string(&false).unwrap(), "false");
    }
}

