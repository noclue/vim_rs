/// Utility functions for HTTP client operations

/// Percent-encode a path segment according to RFC 3986
///
/// This function encodes reserved characters and non-ASCII characters
/// for use in URL paths. Handles UTF-8 by percent-encoding each byte of
/// non-ASCII characters individually, as required by the standard.
/// It's used by generated proxies when building paths with parameters.
pub fn encode_path_segment(s: &str) -> String {
    let mut encoded = String::new();

    for ch in s.chars() {
        // RFC 3986 unreserved characters (ALPHA / DIGIT / "-" / "." / "_" / "~")
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' || ch == '~' {
            encoded.push(ch);
        } else {
            // Percent-encode each byte of the (UTF-8) character
            let mut buf = [0u8; 4];
            for &b in ch.encode_utf8(&mut buf).as_bytes() {
                encoded.push_str(&format!("%{:02X}", b));
            }        }
    }

    encoded
}


/// Percent-encode a string for use as a query parameter (RFC 3986).
///
/// Spaces *should* be percent-encoded as `%20` rather than `+` per RFC 3986.
/// The `+` encoding for spaces is a legacy "application/x-www-form-urlencoded" behavior,
/// but for URL query components, percent encoding is more widely correct.
///
/// This implementation encodes all non-unreserved bytes, handling Unicode/UTF-8 properly.
fn encode_url_component(s: &str) -> String {
    return encode_path_segment(s);
}

/// Build a complete URL by joining base URL and path
/// 
/// This function ensures proper URL construction without double slashes
/// or missing slashes between components.
pub fn build_url(base_url: &str, path: &str) -> String {
    let base = base_url.trim_end_matches('/');
    let path = path.trim_start_matches('/');
    
    if path.is_empty() {
        base.to_string()
    } else {
        format!("{}/{}", base, path)
    }
}

/// Serialize query parameters into a URL query string
/// 
/// This function handles the form-style serialization with explode=true
/// as required by the OpenAPI specification.
pub fn serialize_query_params(params: &[(String, String)]) -> String {
    if params.is_empty() {
        return String::new();
    }
    
    let mut query_parts = Vec::new();
    
    for (key, value) in params {
        // Simple URL encoding for basic characters
        let encoded_key = encode_url_component(key);
        let encoded_value = encode_url_component(value);
        query_parts.push(format!("{}={}", encoded_key, encoded_value));
    }
    
    format!("?{}", query_parts.join("&"))
}

/// Convert a serializable value to its string representation
/// 
/// This function handles the conversion of various types to strings for use
/// in URL path segments. It uses serde_json serialization to get proper
/// wire representation for enums and other complex types.
pub fn to_string<T: serde::Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(s)) => s,
        Ok(v) => {
            if v.is_null() { String::new() } else { v.to_string() }
        }
        Err(_) => format!("{}", std::any::type_name::<T>()),
    }
}

/// Add a query parameter to the query vector
/// 
/// This function handles Option<T>, Vec<T>, enums (with serde rename), 
/// primitives, and complex types. For structs in query parameters, 
/// it serializes as JSON string (fallback).
pub fn push_query<T: serde::Serialize>(dst: &mut Vec<(String, String)>, key: String, value: &T) {
    let mut push_val = |s: String| { dst.push((key.clone(), s)); };
    let ser = serde_json::to_value(value).ok();
    match ser {
        Some(serde_json::Value::Null) => {},
        Some(serde_json::Value::Array(arr)) => {
            for item in arr { 
                match item { 
                    serde_json::Value::Null => {}, 
                    serde_json::Value::String(s) => push_val(s), 
                    other => push_val(other.to_string()) 
                } 
            }
        }
        Some(serde_json::Value::String(s)) => push_val(s),
        Some(other) => push_val(other.to_string()),
        None => {}
    }
}

/// Add a header parameter to the headers vector
/// 
/// This function works the same as push_query but for HTTP headers.
/// It handles all the same serialization cases.
pub fn push_header<T: serde::Serialize>(dst: &mut Vec<(String, String)>, key: String, value: &T) {
    push_query(dst, key, value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_path_segment() {
        assert_eq!(encode_path_segment("hello"), "hello");
        assert_eq!(encode_path_segment("hello world"), "hello%20world");
        assert_eq!(encode_path_segment("hello/world"), "hello%2Fworld");
        assert_eq!(encode_path_segment("hello@world"), "hello%40world");
        assert_eq!(encode_path_segment("hello#world"), "hello%23world");
        assert_eq!(encode_path_segment("hello%world"), "hello%25world");
        assert_eq!(encode_path_segment("тест"), "%D1%82%D0%B5%D1%81%D1%82");
    }

    #[test]
    fn test_build_url() {
        assert_eq!(build_url("https://example.com", "/api/v1"), "https://example.com/api/v1");
        assert_eq!(build_url("https://example.com/", "/api/v1"), "https://example.com/api/v1");
        assert_eq!(build_url("https://example.com", "api/v1"), "https://example.com/api/v1");
        assert_eq!(build_url("https://example.com/", "api/v1"), "https://example.com/api/v1");
        assert_eq!(build_url("https://example.com", ""), "https://example.com");
        assert_eq!(build_url("https://example.com/", ""), "https://example.com");
    }

    #[test]
    fn test_serialize_query_params() {
        assert_eq!(serialize_query_params(&[]), "");
        assert_eq!(
            serialize_query_params(&[("key".to_string(), "value".to_string())]),
            "?key=value"
        );
        assert_eq!(
            serialize_query_params(&[
                ("key1".to_string(), "value1".to_string()),
                ("key2".to_string(), "value2".to_string())
            ]),
            "?key1=value1&key2=value2"
        );
        assert_eq!(
            serialize_query_params(&[("key".to_string(), "value with spaces".to_string())]),
            "?key=value+with+spaces"
        );
    }

    #[test]
    fn test_to_string() {
        assert_eq!(to_string(&"hello"), "hello");
        assert_eq!(to_string(&42i32), "42");
        assert_eq!(to_string(&true), "true");
        assert_eq!(to_string(&None::<String>), "");
        assert_eq!(to_string(&Some("test".to_string())), "test");
    }

    #[test] 
    fn test_push_query() {
        let mut params = Vec::new();
        
        // String value
        push_query(&mut params, "key1".to_string(), &"value1");
        assert_eq!(params, vec![("key1".to_string(), "value1".to_string())]);
        
        // Number value
        push_query(&mut params, "key2".to_string(), &42);
        assert_eq!(params[1], ("key2".to_string(), "42".to_string()));
        
        // Option None (should not add anything)
        let none_val: Option<String> = None;
        let len_before = params.len();
        push_query(&mut params, "key3".to_string(), &none_val);
        assert_eq!(params.len(), len_before);
        
        // Option Some
        push_query(&mut params, "key4".to_string(), &Some("test".to_string()));
        assert_eq!(params.last().unwrap(), &("key4".to_string(), "test".to_string()));
    }

    #[test]
    fn test_push_header() {
        let mut headers = Vec::new();
        push_header(&mut headers, "Content-Type".to_string(), &"application/json");
        assert_eq!(headers, vec![("Content-Type".to_string(), "application/json".to_string())]);
    }
}
