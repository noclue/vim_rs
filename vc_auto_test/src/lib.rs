/// Proxy modules for vCenter API operations
pub mod proxies;

#[cfg(test)]
mod tests {
    use vc_auto::bindings::appliance::AutoRollbackState;
    use vc_auto::bindings::appliance::monitoring::{FunctionType, IntervalType};
    use vc_auto::bindings::appliance::{Notification, Notifications};
    use vc_auto::bindings::vapi::std::{DynamicId, LocalizableMessage, LocalizationParam, NestedLocalizableMessage};
    use vc_auto::bindings::cis::task::Progress;
    use indexmap::IndexMap;
    use serde_json::Value;

    
    #[test]
    fn test_enum_compilation() {
        println!("Testing enum compilation...");
        
        // Test AutoRollbackState enum
        let _rollback_not_started = AutoRollbackState::RollbackNotStarted;
        let _rollback_in_progress = AutoRollbackState::RollbackInProgress;
        let _rollback_succeeded = AutoRollbackState::RollbackSucceeded;
        let _rollback_failed = AutoRollbackState::RollbackFailed;
        let _other = AutoRollbackState::Other_("UNKNOWN_VALUE".to_string());
        
        // Test FunctionType enum
        let _count = FunctionType::Count;
        let _max = FunctionType::Max;
        let _avg = FunctionType::Avg;
        let _min = FunctionType::Min;
        let _other_func = FunctionType::Other_("UNKNOWN_FUNC".to_string());
        
        // Test IntervalType enum
        let _minutes30 = IntervalType::Minutes30;
        let _hours2 = IntervalType::Hours2;
        let _minutes5 = IntervalType::Minutes5;
        let _day1 = IntervalType::Day1;
        let _hours6 = IntervalType::Hours6;
        let _other_interval = IntervalType::Other_("UNKNOWN_INTERVAL".to_string());
        
        println!("  ✅ Enum compilation successful");
    }

    #[test]
    fn test_enum_serialization() {
        println!("Testing enum serialization...");
        
        // Test AutoRollbackState serialization
        let rollback_not_started = AutoRollbackState::RollbackNotStarted;
        let serialized = serde_json::to_string(&rollback_not_started).unwrap();
        assert_eq!(serialized, "\"ROLLBACK_NOT_STARTED\"");
        
        let rollback_in_progress = AutoRollbackState::RollbackInProgress;
        let serialized = serde_json::to_string(&rollback_in_progress).unwrap();
        assert_eq!(serialized, "\"ROLLBACK_IN_PROGRESS\"");
        
        let other = AutoRollbackState::Other_("CUSTOM_VALUE".to_string());
        let serialized = serde_json::to_string(&other).unwrap();
        assert_eq!(serialized, "\"CUSTOM_VALUE\"");
        
        // Test FunctionType serialization
        let count = FunctionType::Count;
        let serialized = serde_json::to_string(&count).unwrap();
        assert_eq!(serialized, "\"COUNT\"");
        
        let max = FunctionType::Max;
        let serialized = serde_json::to_string(&max).unwrap();
        assert_eq!(serialized, "\"MAX\"");
        
        // Test IntervalType serialization
        let minutes30 = IntervalType::Minutes30;
        let serialized = serde_json::to_string(&minutes30).unwrap();
        assert_eq!(serialized, "\"MINUTES30\"");
        
        let hours2 = IntervalType::Hours2;
        let serialized = serde_json::to_string(&hours2).unwrap();
        assert_eq!(serialized, "\"HOURS2\"");
        
        println!("  ✅ Enum serialization successful");
    }

    #[test]
    fn test_enum_deserialization() {
        println!("Testing enum deserialization...");
        
        // Test AutoRollbackState deserialization
        let json = "\"ROLLBACK_NOT_STARTED\"";
        let deserialized: AutoRollbackState = serde_json::from_str(json).unwrap();
        assert!(matches!(deserialized, AutoRollbackState::RollbackNotStarted));
        
        let json = "\"ROLLBACK_IN_PROGRESS\"";
        let deserialized: AutoRollbackState = serde_json::from_str(json).unwrap();
        assert!(matches!(deserialized, AutoRollbackState::RollbackInProgress));
        
        let json = "\"ROLLBACK_SUCCEEDED\"";
        let deserialized: AutoRollbackState = serde_json::from_str(json).unwrap();
        assert!(matches!(deserialized, AutoRollbackState::RollbackSucceeded));
        
        let json = "\"ROLLBACK_FAILED\"";
        let deserialized: AutoRollbackState = serde_json::from_str(json).unwrap();
        assert!(matches!(deserialized, AutoRollbackState::RollbackFailed));
        
        // Test FunctionType deserialization
        let json = "\"COUNT\"";
        let deserialized: FunctionType = serde_json::from_str(json).unwrap();
        assert!(matches!(deserialized, FunctionType::Count));
        
        let json = "\"MAX\"";
        let deserialized: FunctionType = serde_json::from_str(json).unwrap();
        assert!(matches!(deserialized, FunctionType::Max));
        
        let json = "\"AVG\"";
        let deserialized: FunctionType = serde_json::from_str(json).unwrap();
        assert!(matches!(deserialized, FunctionType::Avg));
        
        let json = "\"MIN\"";
        let deserialized: FunctionType = serde_json::from_str(json).unwrap();
        assert!(matches!(deserialized, FunctionType::Min));
        
        // Test IntervalType deserialization
        let json = "\"MINUTES30\"";
        let deserialized: IntervalType = serde_json::from_str(json).unwrap();
        assert!(matches!(deserialized, IntervalType::Minutes30));
        
        let json = "\"HOURS2\"";
        let deserialized: IntervalType = serde_json::from_str(json).unwrap();
        assert!(matches!(deserialized, IntervalType::Hours2));
        
        let json = "\"MINUTES5\"";
        let deserialized: IntervalType = serde_json::from_str(json).unwrap();
        assert!(matches!(deserialized, IntervalType::Minutes5));
        
        let json = "\"DAY1\"";
        let deserialized: IntervalType = serde_json::from_str(json).unwrap();
        assert!(matches!(deserialized, IntervalType::Day1));
        
        let json = "\"HOURS6\"";
        let deserialized: IntervalType = serde_json::from_str(json).unwrap();
        assert!(matches!(deserialized, IntervalType::Hours6));
        
        println!("  ✅ Enum deserialization successful");
    }

    #[test]
    fn test_unknown_value_handling() {
        println!("Testing unknown value handling...");
        
        // Test AutoRollbackState with unknown value
        let json = "\"UNKNOWN_ROLLBACK_STATE\"";
        let deserialized: AutoRollbackState = serde_json::from_str(json).unwrap();
        match deserialized {
            AutoRollbackState::Other_(value) => {
                assert_eq!(value, "UNKNOWN_ROLLBACK_STATE");
            }
            _ => panic!("Expected Other_ variant for unknown value"),
        }
        
        // Test FunctionType with unknown value
        let json = "\"UNKNOWN_FUNCTION\"";
        let deserialized: FunctionType = serde_json::from_str(json).unwrap();
        match deserialized {
            FunctionType::Other_(value) => {
                assert_eq!(value, "UNKNOWN_FUNCTION");
            }
            _ => panic!("Expected Other_ variant for unknown value"),
        }
        
        // Test IntervalType with unknown value
        let json = "\"UNKNOWN_INTERVAL\"";
        let deserialized: IntervalType = serde_json::from_str(json).unwrap();
        match deserialized {
            IntervalType::Other_(value) => {
                assert_eq!(value, "UNKNOWN_INTERVAL");
            }
            _ => panic!("Expected Other_ variant for unknown value"),
        }
        
        // Test serialization of Other_ variants
        let other_rollback = AutoRollbackState::Other_("CUSTOM_ROLLBACK".to_string());
        let serialized = serde_json::to_string(&other_rollback).unwrap();
        assert_eq!(serialized, "\"CUSTOM_ROLLBACK\"");
        
        let other_func = FunctionType::Other_("CUSTOM_FUNCTION".to_string());
        let serialized = serde_json::to_string(&other_func).unwrap();
        assert_eq!(serialized, "\"CUSTOM_FUNCTION\"");
        
        let other_interval = IntervalType::Other_("CUSTOM_INTERVAL".to_string());
        let serialized = serde_json::to_string(&other_interval).unwrap();
        assert_eq!(serialized, "\"CUSTOM_INTERVAL\"");
        
        println!("  ✅ Unknown value handling successful");
    }

    #[test]
    fn test_round_trip_serialization() {
        println!("Testing round-trip serialization...");
        
        // Test AutoRollbackState round-trip
        let original = AutoRollbackState::RollbackSucceeded;
        let serialized = serde_json::to_string(&original).unwrap();
        let deserialized: AutoRollbackState = serde_json::from_str(&serialized).unwrap();
        assert!(matches!(deserialized, AutoRollbackState::RollbackSucceeded));
        
        // Test FunctionType round-trip
        let original = FunctionType::Avg;
        let serialized = serde_json::to_string(&original).unwrap();
        let deserialized: FunctionType = serde_json::from_str(&serialized).unwrap();
        assert!(matches!(deserialized, FunctionType::Avg));
        
        // Test IntervalType round-trip
        let original = IntervalType::Day1;
        let serialized = serde_json::to_string(&original).unwrap();
        let deserialized: IntervalType = serde_json::from_str(&serialized).unwrap();
        assert!(matches!(deserialized, IntervalType::Day1));
        
        // Test Other_ variant round-trip
        let original = AutoRollbackState::Other_("ROUND_TRIP_TEST".to_string());
        let serialized = serde_json::to_string(&original).unwrap();
        let deserialized: AutoRollbackState = serde_json::from_str(&serialized).unwrap();
        match deserialized {
            AutoRollbackState::Other_(value) => {
                assert_eq!(value, "ROUND_TRIP_TEST");
            }
            _ => panic!("Expected Other_ variant for round-trip test"),
        }
        
        println!("  ✅ Round-trip serialization successful");
    }
    
    #[test]
    fn test_struct_compilation() {
        println!("Testing struct compilation...");
        
        // Test basic struct initialization
        let _dynamic_id = DynamicId {
            r#type: "test.type".to_string(),
            id: "test-id".to_string(),
            additional_properties_: IndexMap::new(),
        };
        
        let _localizable_message = LocalizableMessage {
            id: "test.message".to_string(),
            default_message: "Test message".to_string(),
            args: vec!["arg1".to_string(), "arg2".to_string()],
            params: None,
            localized: None,
            additional_properties_: IndexMap::new(),
        };
        
        let _progress = Progress {
            total: 100,
            completed: 50,
            message: LocalizableMessage {
                id: "progress.message".to_string(),
                default_message: "Progress message".to_string(),
                args: vec![],
                params: None,
                localized: None,
                additional_properties_: IndexMap::new(),
            },
            additional_properties_: IndexMap::new(),
        };
        
        let _notification = Notification {
            id: "notification-1".to_string(),
            time: Some("2023-01-01T12:00:00Z".to_string()),
            message: LocalizableMessage {
                id: "notification.message".to_string(),
                default_message: "Notification message".to_string(),
                args: vec![],
                params: None,
                localized: None,
                additional_properties_: IndexMap::new(),
            },
            resolution: None,
            additional_properties_: IndexMap::new(),
        };
        
        println!("  ✅ Struct compilation successful");
    }
    
    #[test]
    fn test_struct_serialization() {
        println!("Testing struct serialization...");
        
        // Test DynamicId serialization
        let dynamic_id = DynamicId {
            r#type: "com.vmware.test".to_string(),
            id: "test-123".to_string(),
            additional_properties_: IndexMap::new(),
        };
        let serialized = serde_json::to_string(&dynamic_id).unwrap();
        let expected = r#"{"type":"com.vmware.test","id":"test-123"}"#;
        assert_eq!(serialized, expected);
        
        // Test LocalizableMessage serialization
        let message = LocalizableMessage {
            id: "test.message".to_string(),
            default_message: "Hello, world!".to_string(),
            args: vec!["world".to_string()],
            params: None,
            localized: None,
            additional_properties_: IndexMap::new(),
        };
        let serialized = serde_json::to_string(&message).unwrap();
        let expected = r#"{"id":"test.message","default_message":"Hello, world!","args":["world"],"params":null,"localized":null}"#;
        assert_eq!(serialized, expected);
        
        // Test Progress serialization
        let progress = Progress {
            total: 100,
            completed: 75,
            message: LocalizableMessage {
                id: "progress.message".to_string(),
                default_message: "75% complete".to_string(),
                args: vec![],
                params: None,
                localized: None,
                additional_properties_: IndexMap::new(),
            },
            additional_properties_: IndexMap::new(),
        };
        let serialized = serde_json::to_string(&progress).unwrap();
        let expected = r#"{"total":100,"completed":75,"message":{"id":"progress.message","default_message":"75% complete","args":[],"params":null,"localized":null}}"#;
        assert_eq!(serialized, expected);
        
        // Test Notification serialization
        let notification = Notification {
            id: "notif-001".to_string(),
            time: Some("2023-01-01T12:00:00Z".to_string()),
            message: LocalizableMessage {
                id: "notification.message".to_string(),
                default_message: "System notification".to_string(),
                args: vec![],
                params: None,
                localized: None,
                additional_properties_: IndexMap::new(),
            },
            resolution: None,
            additional_properties_: IndexMap::new(),
        };
        let serialized = serde_json::to_string(&notification).unwrap();
        let expected = r#"{"id":"notif-001","time":"2023-01-01T12:00:00Z","message":{"id":"notification.message","default_message":"System notification","args":[],"params":null,"localized":null},"resolution":null}"#;
        assert_eq!(serialized, expected);
        
        println!("  ✅ Struct serialization successful");
    }
    
    #[test]
    fn test_struct_deserialization() {
        println!("Testing struct deserialization...");
        
        // Test DynamicId deserialization
        let json = r#"{"type":"com.vmware.test","id":"test-123"}"#;
        let deserialized: DynamicId = serde_json::from_str(json).unwrap();
        assert_eq!(deserialized.r#type, "com.vmware.test");
        assert_eq!(deserialized.id, "test-123");
        
        // Test LocalizableMessage deserialization
        let json = r#"{"id":"test.message","default_message":"Hello, world!","args":["world"]}"#;
        let deserialized: LocalizableMessage = serde_json::from_str(json).unwrap();
        assert_eq!(deserialized.id, "test.message");
        assert_eq!(deserialized.default_message, "Hello, world!");
        assert_eq!(deserialized.args, vec!["world"]);
        
        // Test Progress deserialization
        let json = r#"{"total":100,"completed":75,"message":{"id":"progress.message","default_message":"75% complete","args":[]}}"#;
        let deserialized: Progress = serde_json::from_str(json).unwrap();
        assert_eq!(deserialized.total, 100);
        assert_eq!(deserialized.completed, 75);
        assert_eq!(deserialized.message.id, "progress.message");
        
        // Test Notification deserialization
        let json = r#"{"id":"notif-001","time":"2023-01-01T12:00:00Z","message":{"id":"notification.message","default_message":"System notification","args":[]}}"#;
        let deserialized: Notification = serde_json::from_str(json).unwrap();
        assert_eq!(deserialized.id, "notif-001");
        assert_eq!(deserialized.time, Some("2023-01-01T12:00:00Z".to_string()));
        assert_eq!(deserialized.message.id, "notification.message");
        
        println!("  ✅ Struct deserialization successful");
    }
    
    #[test]
    fn test_struct_round_trip() {
        println!("Testing struct round-trip serialization...");
        
        // Test DynamicId round-trip
        let original = DynamicId {
            r#type: "com.vmware.test".to_string(),
            id: "test-123".to_string(),
            additional_properties_: IndexMap::new(),
        };
        let serialized = serde_json::to_string(&original).unwrap();
        let deserialized: DynamicId = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized.r#type, original.r#type);
        assert_eq!(deserialized.id, original.id);
        
        // Test LocalizableMessage round-trip
        let original = LocalizableMessage {
            id: "test.message".to_string(),
            default_message: "Hello, world!".to_string(),
            args: vec!["world".to_string()],
            params: None,
            localized: None,
            additional_properties_: IndexMap::new(),
        };
        let serialized = serde_json::to_string(&original).unwrap();
        let deserialized: LocalizableMessage = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized.id, original.id);
        assert_eq!(deserialized.default_message, original.default_message);
        assert_eq!(deserialized.args, original.args);
        
        // Test Progress round-trip
        let original = Progress {
            total: 100,
            completed: 75,
            message: LocalizableMessage {
                id: "progress.message".to_string(),
                default_message: "75% complete".to_string(),
                args: vec![],
                params: None,
                localized: None,
                additional_properties_: IndexMap::new(),
            },
            additional_properties_: IndexMap::new(),
        };
        let serialized = serde_json::to_string(&original).unwrap();
        let deserialized: Progress = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized.total, original.total);
        assert_eq!(deserialized.completed, original.completed);
        assert_eq!(deserialized.message.id, original.message.id);
        
        println!("  ✅ Struct round-trip serialization successful");
    }
    
    #[test]
    fn test_complex_struct_serialization() {
        println!("Testing complex struct serialization...");
        
        // Test Notifications struct with nested data
        let notification1 = Notification {
            id: "notif-1".to_string(),
            time: Some("2023-01-01T12:00:00Z".to_string()),
            message: LocalizableMessage {
                id: "info.message".to_string(),
                default_message: "Info message".to_string(),
                args: vec![],
                params: None,
                localized: None,
                additional_properties_: IndexMap::new(),
            },
            resolution: None,
            additional_properties_: IndexMap::new(),
        };
        
        let notification2 = Notification {
            id: "notif-2".to_string(),
            time: Some("2023-01-01T13:00:00Z".to_string()),
            message: LocalizableMessage {
                id: "warning.message".to_string(),
                default_message: "Warning message".to_string(),
                args: vec![],
                params: None,
                localized: None,
                additional_properties_: IndexMap::new(),
            },
            resolution: Some(LocalizableMessage {
                id: "resolution.message".to_string(),
                default_message: "Resolution message".to_string(),
                args: vec![],
                params: None,
                localized: None,
                additional_properties_: IndexMap::new(),
            }),
            additional_properties_: IndexMap::new(),
        };
        
        let notifications = Notifications {
            info: Some(vec![notification1]),
            warnings: Some(vec![notification2]),
            errors: None,
            additional_properties_: IndexMap::new(),
        };
        
        let serialized = serde_json::to_string(&notifications).unwrap();
        let deserialized: Notifications = serde_json::from_str(&serialized).unwrap();
        
        assert!(deserialized.info.is_some());
        assert!(deserialized.warnings.is_some());
        assert!(deserialized.errors.is_none());
        
        let info_notifications = deserialized.info.unwrap();
        assert_eq!(info_notifications.len(), 1);
        assert_eq!(info_notifications[0].id, "notif-1");
        
        let warning_notifications = deserialized.warnings.unwrap();
        assert_eq!(warning_notifications.len(), 1);
        assert_eq!(warning_notifications[0].id, "notif-2");
        assert!(warning_notifications[0].resolution.is_some());
        
        println!("  ✅ Complex struct serialization successful");
    }
    
    #[test]
    fn test_optional_fields() {
        println!("Testing optional fields...");
        
        // Test struct with all optional fields as None
        let message = LocalizableMessage {
            id: "test.message".to_string(),
            default_message: "Test message".to_string(),
            args: vec![],
            params: None,
            localized: None,
            additional_properties_: IndexMap::new(),
        };
        
        let serialized = serde_json::to_string(&message).unwrap();
        let deserialized: LocalizableMessage = serde_json::from_str(&serialized).unwrap();
        
        assert_eq!(deserialized.id, "test.message");
        assert_eq!(deserialized.default_message, "Test message");
        assert_eq!(deserialized.args, vec![] as Vec<String>);
        assert!(deserialized.params.is_none());
        assert!(deserialized.localized.is_none());
        
        // Test struct with some optional fields set
        let message_with_params = LocalizableMessage {
            id: "test.message".to_string(),
            default_message: "Test message".to_string(),
            args: vec![],
            params: Some(IndexMap::new()),
            localized: Some("Localized message".to_string()),
            additional_properties_: IndexMap::new(),
        };
        
        let serialized = serde_json::to_string(&message_with_params).unwrap();
        let deserialized: LocalizableMessage = serde_json::from_str(&serialized).unwrap();
        
        assert!(deserialized.params.is_some());
        assert!(deserialized.localized.is_some());
        assert_eq!(deserialized.localized.unwrap(), "Localized message");
        
        println!("  ✅ Optional fields handling successful");
    }
    
    #[test]
    fn test_additional_properties() {
        println!("Testing additional properties...");
        
        // Test struct with additional properties
        let mut additional_props = IndexMap::new();
        additional_props.insert("custom_field".to_string(), Value::String("custom_value".to_string()));
        additional_props.insert("numeric_field".to_string(), Value::Number(serde_json::Number::from(42)));
        
        let dynamic_id = DynamicId {
            r#type: "com.vmware.test".to_string(),
            id: "test-123".to_string(),
            additional_properties_: additional_props,
        };
        
        let serialized = serde_json::to_string(&dynamic_id).unwrap();
        let deserialized: DynamicId = serde_json::from_str(&serialized).unwrap();
        
        assert_eq!(deserialized.r#type, "com.vmware.test");
        assert_eq!(deserialized.id, "test-123");
        assert!(deserialized.additional_properties_.contains_key("custom_field"));
        assert!(deserialized.additional_properties_.contains_key("numeric_field"));
        
        let custom_value = deserialized.additional_properties_.get("custom_field").unwrap();
        assert_eq!(custom_value.as_str().unwrap(), "custom_value");
        
        let numeric_value = deserialized.additional_properties_.get("numeric_field").unwrap();
        assert_eq!(numeric_value.as_i64().unwrap(), 42);
        
        println!("  ✅ Additional properties handling successful");
    }
    
    #[test]
    fn test_nested_structs() {
        println!("Testing nested structs...");
        
        // Test LocalizationParam with nested LocalizableMessage
        let nested_message = NestedLocalizableMessage {
            id: "nested.message".to_string(),
            params: Some(IndexMap::new()),
            additional_properties_: IndexMap::new(),
        };
        
        let localization_param = LocalizationParam {
            s: Some("string_value".to_string()),
            dt: None,
            i: Some(123),
            d: Some(45.67),
            l: Some(nested_message),
            format: None,
            precision: None,
            additional_properties_: IndexMap::new(),
        };
        
        let serialized = serde_json::to_string(&localization_param).unwrap();
        let deserialized: LocalizationParam = serde_json::from_str(&serialized).unwrap();
        
        assert_eq!(deserialized.s, Some("string_value".to_string()));
        assert_eq!(deserialized.i, Some(123));
        assert_eq!(deserialized.d, Some(45.67));
        assert!(deserialized.l.is_some());
        
        let nested = deserialized.l.unwrap();
        assert_eq!(nested.id, "nested.message");
        
        println!("  ✅ Nested structs handling successful");
    }

    // TODO: These tests depend on polymorphic ErrorBase enum which isn't generated yet
    #[test]
    fn test_enum_deserialization_with_unknown_value() {
        println!("Testing enum deserialization with unknown value...");

        let json = r#"{"error_type": "MCP_ERROR", "messages": [], "data": null}"#;
        let deserialized: vc_auto::bindings::vapi::std::errors::ErrorBase = serde_json::from_str(json).unwrap();
        // assert_eq!(deserialized, vc_auto::bindings::vapi::std::errors::ErrorBase::Other_(vc_auto::bindings::vapi::std::errors::Error {
        //     messages: vec![],
        //     data: None,
        //     error_type: "MCP_ERROR".to_string(),
        //     additional_properties_: IndexMap::new(),
        // }));
        let vc_auto::bindings::vapi::std::errors::ErrorBase::Other_(err) = deserialized else {
            panic!("Expected Other_ variant");
        };

        assert_eq!(err["error_type"].as_str().unwrap(), "MCP_ERROR");

    }

    #[test]
    fn test_serialize_not_found_error() {
        println!("Testing serialize not found error...");
        let error = vc_auto::bindings::vapi::std::errors::ErrorBase::NotFound(vc_auto::bindings::vapi::std::errors::NotFound {
            messages: vec![],
            data: None,
            additional_properties_: IndexMap::new(),
        });
        let serialized = serde_json::to_string(&error).unwrap();
        let expected = r#"{"error_type":"NOT_FOUND","messages":[],"data":null}"#;
        assert_eq!(serialized, expected);
    }

    #[test]
    fn test_enum_deserialization_with_known_type() {
        println!("Testing enum deserialization with known type...");

        let json = r#"{"error_type": "NOT_FOUND", "messages": [], "data": null}"#;
        let deserialized: vc_auto::bindings::vapi::std::errors::ErrorBase = serde_json::from_str(json).unwrap();
        match deserialized {
            vc_auto::bindings::vapi::std::errors::ErrorBase::NotFound(_) => {
                println!("Found NOT_FOUND Error variant.");
            }
            vc_auto::bindings::vapi::std::errors::ErrorBase::Other_(other) => {
                panic!("Found OTHER Error variant - {:?}", other);
            }
            _ => {
                panic!("Expected NOT_FOUND Error variant found something else completely different.");
            }
        }
    }
}
