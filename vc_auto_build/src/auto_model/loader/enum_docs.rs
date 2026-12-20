use std::collections::HashMap;

/// Parse enum value descriptions from the description field
///
/// The description field contains a pattern like:
/// "Possible values:\n  - `VALUE1`: Description1.\n  - `VALUE2`: Description2."
///
/// This function extracts the value-description pairs from this pattern.
/// Multi-line descriptions are supported and will be captured in full.
/// The parser stops when it encounters trailing text separated by three newlines.
pub fn parse_enum_descriptions(description: &str) -> HashMap<&str, String> {
    let mut descriptions = HashMap::new();

    // Look for the "Possible values:" section
    if let Some(pos) = description.find("Possible values:") {
        let values_section = &description[pos..];

        // Find the end of the enum values section by looking for three consecutive newlines
        let end_pos = if let Some(end) = values_section.find("\n\n\n") {
            end
        } else {
            values_section.len()
        };

        let enum_section = &values_section[..end_pos];

        // Extract descriptions by finding each enum value pattern
        let mut pos = 0;
        while pos < enum_section.len() {
            if let Some(start) = enum_section[pos..].find("  - `") {
                let value_start = pos + start + 5; // Skip "  - `"

                // Find the end of the value name
                if let Some(value_end) = enum_section[value_start..].find("`: ") {
                    let value_name = &enum_section[value_start..value_start + value_end];
                    let desc_start = value_start + value_end + 3; // Skip "`: "

                    // Find the next enum value or end of section
                    let next_value_pos = enum_section[desc_start..].find("\n  - `");
                    let description = if let Some(next_pos) = next_value_pos {
                        &enum_section[desc_start..desc_start + next_pos]
                    } else {
                        &enum_section[desc_start..]
                    };

                    descriptions.insert(value_name, description.trim().to_string());
                    pos = desc_start + next_value_pos.unwrap_or(0);
                } else {
                    pos = value_start;
                }
            } else {
                break;
            }
        }

        // All values are processed in the loop above
    }

    descriptions
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// Sample enum data extracted from vcenter.json for testing enum documentation parsing
    const SAMPLE_ENUMS: &[(&str, &str)] = &[
        (
            "Appliance.AutoRollbackState",
            r#"{
                "type": "string",
                "description": "The Appliance.AutoRollbackState enumerated type defines the sub status that can be reported for the auto rollback state during failed operation.\n\nPossible values:\n  - `ROLLBACK_NOT_STARTED`: The auto rollback is not started yet.\n  - `ROLLBACK_IN_PROGRESS`: The auto rollback is in progress.\n  - `ROLLBACK_SUCCEEDED`: The auto rollback is successful.\n  - `ROLLBACK_FAILED`: The auto rollback is failed.\n\n\nThis enumeration was added in __vSphere API 9.0.0.0__.",
                "enum": [
                    "ROLLBACK_NOT_STARTED",
                    "ROLLBACK_IN_PROGRESS", 
                    "ROLLBACK_SUCCEEDED",
                    "ROLLBACK_FAILED"
                ]
            }"#,
        ),
        (
            "Appliance.Monitoring.IntervalType",
            r#"{
                "type": "string",
                "description": "Appliance.Monitoring.IntervalType enumerated type Defines interval between the values in hours and mins, for which aggregation will apply\n\nPossible values:\n  - `MINUTES30`: Thirty minutes interval between values. One week is 336 values.\n  - `HOURS2`: Two hours interval between values. One month has 360 values.\n  - `MINUTES5`: Five minutes interval between values (finest). One day would have 288 values, one week is 2016.\n  - `DAY1`: 24 hours interval between values. One year has 365 values.\n  - `HOURS6`: Six hour interval between values. One quarter is 360 values.",
                "enum": [
                    "MINUTES30",
                    "HOURS2", 
                    "MINUTES5",
                    "DAY1",
                    "HOURS6"
                ]
            }"#,
        ),
        (
            "Appliance.Networking.Mode",
            r#"{
                "type": "string",
                "description": "The Appliance.Networking.Mode enumerated type defines the different networking modes supported by the vCenter Server Appliance.\n\nPossible values:\n  - `DHCP`: DHCP-based networking.\n  - `STATIC`: Static IP-based networking.\n\n\nThis enumeration was added in __vSphere API 6.7__.",
                "enum": [
                    "DHCP",
                    "STATIC"
                ]
            }"#,
        ),
        (
            "Appliance.Health.Databasestorage.HealthLevel",
            r#"{
                "type": "string",
                "description": "Database storage health\n\nPossible values:\n  - `orange`: The service health is degraded. The service might have serious problems.\n  - `gray`: No health data is available for this service.\n  - `green`: The service is healthy.\n  - `red`: The service is unavaiable, not functioning properly, or will stop functioning soon.\n  - `yellow`: The service is healthy but experiencing some problems.\n\n\nFor more information see: *Appliance.Health.Databasestorage.HealthLevel*.",
                "enum": [
                    "orange",
                    "gray",
                    "green", 
                    "red",
                    "yellow"
                ]
            }"#,
        ),
        (
            "Esx.Settings.Clusters.Enablement.Software.CheckType",
            r#"{
                "type": "string",
                "description": "The Esx.Settings.Clusters.Enablement.Software.CheckType enumerated type contains various checks to identify the possibility to enable the feature that manages the cluster with a single software specification.\n\nPossible values:\n  - `SOFTWARE`: Perform host software check. This check is to report standalone VIBs (VIBs which are not part of any component) and the features on the given cluster that cannot coexist with the feature which manages the cluster with a single software specification.\n  - `VERSION`: Perform host version check. This feature does not support hosts with version less than XYZ.\n  - `STATELESSNESS`: Perform host statelessness check. This feature does not support stateless hosts.\n  - `VUM_REMEDIATION`: Perform VUM active remediation check.\n  - `SOFTWARE_SPECIFICATION_EXISTENCE`: Perform cluster's software specification existence check.\n  - `VSAN_WITNESS_ELIGIBILITY`: Checks to verify if the cluster software specification can be used to manage any vSAN witness hosts in the cluster.\n\nThis constant was added in __vSphere API 7.0.2.1__.\n\n\nThis enumeration was added in __vSphere API 7.0.0.0__.",
                "enum": [
                    "SOFTWARE",
                    "VERSION",
                    "STATELESSNESS",
                    "VUM_REMEDIATION",
                    "SOFTWARE_SPECIFICATION_EXISTENCE",
                    "VSAN_WITNESS_ELIGIBILITY"
                ]
            }"#,
        ),
    ];

    /// Expected enum value descriptions extracted from the sample enums
    pub const EXPECTED_ENUM_DESCRIPTIONS: &[(&str, &[(&str, &str)])] = &[
        (
            "Appliance.AutoRollbackState",
            &[
                (
                    "ROLLBACK_NOT_STARTED",
                    "The auto rollback is not started yet.",
                ),
                ("ROLLBACK_IN_PROGRESS", "The auto rollback is in progress."),
                ("ROLLBACK_SUCCEEDED", "The auto rollback is successful."),
                ("ROLLBACK_FAILED", "The auto rollback is failed."),
            ],
        ),
        (
            "Appliance.Monitoring.IntervalType",
            &[
                (
                    "MINUTES30",
                    "Thirty minutes interval between values. One week is 336 values.",
                ),
                (
                    "HOURS2",
                    "Two hours interval between values. One month has 360 values.",
                ),
                (
                    "MINUTES5",
                    "Five minutes interval between values (finest). One day would have 288 values, one week is 2016.",
                ),
                (
                    "DAY1",
                    "24 hours interval between values. One year has 365 values.",
                ),
                (
                    "HOURS6",
                    "Six hour interval between values. One quarter is 360 values.",
                ),
            ],
        ),
        (
            "Appliance.Networking.Mode",
            &[
                ("DHCP", "DHCP-based networking."),
                ("STATIC", "Static IP-based networking."),
            ],
        ),
        (
            "Appliance.Health.Databasestorage.HealthLevel",
            &[
                (
                    "orange",
                    "The service health is degraded. The service might have serious problems.",
                ),
                ("gray", "No health data is available for this service."),
                ("green", "The service is healthy."),
                (
                    "red",
                    "The service is unavaiable, not functioning properly, or will stop functioning soon.",
                ),
                (
                    "yellow",
                    "The service is healthy but experiencing some problems.",
                ),
            ],
        ),
        (
            "Esx.Settings.Clusters.Enablement.Software.CheckType",
            &[
                (
                    "SOFTWARE",
                    "Perform host software check. This check is to report standalone VIBs (VIBs which are not part of any component) and the features on the given cluster that cannot coexist with the feature which manages the cluster with a single software specification.",
                ),
                (
                    "VERSION",
                    "Perform host version check. This feature does not support hosts with version less than XYZ.",
                ),
                (
                    "STATELESSNESS",
                    "Perform host statelessness check. This feature does not support stateless hosts.",
                ),
                ("VUM_REMEDIATION", "Perform VUM active remediation check."),
                (
                    "SOFTWARE_SPECIFICATION_EXISTENCE",
                    "Perform cluster's software specification existence check.",
                ),
                (
                    "VSAN_WITNESS_ELIGIBILITY",
                    "Checks to verify if the cluster software specification can be used to manage any vSAN witness hosts in the cluster.\n\nThis constant was added in __vSphere API 7.0.2.1__.",
                ),
            ],
        ),
    ];

    #[test]
    fn test_parse_enum_descriptions() {
        for (enum_name, expected_descriptions) in EXPECTED_ENUM_DESCRIPTIONS {
            // Find the corresponding sample enum
            let sample_enum = SAMPLE_ENUMS
                .iter()
                .find(|(name, _)| name == enum_name)
                .expect(&format!("Sample enum not found for {}", enum_name));

            // Parse the JSON to get the description
            let json_value: Value = serde_json::from_str(sample_enum.1)
                .expect(&format!("Failed to parse JSON for {}", enum_name));

            let description = json_value["description"]
                .as_str()
                .expect(&format!("No description field in {}", enum_name));

            // Parse the descriptions
            let parsed_descriptions = parse_enum_descriptions(description);

            // Verify all expected descriptions are present
            for (expected_value, expected_description) in *expected_descriptions {
                assert_eq!(
                    parsed_descriptions.get(expected_value),
                    Some(&expected_description.to_string()),
                    "Missing or incorrect description for {} in {}",
                    expected_value,
                    enum_name
                );
            }

            // Verify no extra descriptions were parsed
            assert_eq!(
                parsed_descriptions.len(),
                expected_descriptions.len(),
                "Extra descriptions found for {}",
                enum_name
            );
        }
    }

    #[test]
    fn test_parse_enum_descriptions_edge_cases() {
        // Test with no "Possible values:" section
        let description = "Just a regular description without enum values.";
        let descriptions = parse_enum_descriptions(description);
        assert!(descriptions.is_empty());

        // Test with empty "Possible values:" section
        let description = "Description\n\nPossible values:\n\nEnd of description";
        let descriptions = parse_enum_descriptions(description);
        assert!(descriptions.is_empty());

        // Test with malformed value entries
        let description = "Description\n\nPossible values:\n  - `VALUE1`: Description1\n  - MALFORMED_ENTRY\n  - `VALUE2`: Description2";
        let descriptions = parse_enum_descriptions(description);
        assert_eq!(descriptions.len(), 2);
        assert_eq!(
            descriptions.get("VALUE1"),
            Some(&"Description1\n  - MALFORMED_ENTRY".to_string())
        );
        assert_eq!(
            descriptions.get("VALUE2"),
            Some(&"Description2".to_string())
        );
    }

    #[test]
    fn test_parse_enum_descriptions_with_multiline_descriptions() {
        let description = "Description\n\nPossible values:\n  - `VALUE1`: This is a multi-line\n    description that continues\n    on multiple lines.\n  - `VALUE2`: Simple description.";

        let descriptions = parse_enum_descriptions(description);

        // The parser now preserves original formatting including newlines and indentation
        assert_eq!(
            descriptions.get("VALUE1"),
            Some(
                &"This is a multi-line\n    description that continues\n    on multiple lines."
                    .to_string()
            )
        );
        assert_eq!(
            descriptions.get("VALUE2"),
            Some(&"Simple description.".to_string())
        );
    }

    #[test]
    fn test_complex_enum_with_multiline_and_trailing_text() {
        // Test the complex Esx.Settings.Clusters.Enablement.Software.CheckType case
        let description = "The Esx.Settings.Clusters.Enablement.Software.CheckType enumerated type contains various checks to identify the possibility to enable the feature that manages the cluster with a single software specification.\n\nPossible values:\n  - `SOFTWARE`: Perform host software check. This check is to report standalone VIBs (VIBs which are not part of any component) and the features on the given cluster that cannot coexist with the feature which manages the cluster with a single software specification.\n  - `VERSION`: Perform host version check. This feature does not support hosts with version less than XYZ.\n  - `STATELESSNESS`: Perform host statelessness check. This feature does not support stateless hosts.\n  - `VUM_REMEDIATION`: Perform VUM active remediation check.\n  - `SOFTWARE_SPECIFICATION_EXISTENCE`: Perform cluster's software specification existence check.\n  - `VSAN_WITNESS_ELIGIBILITY`: Checks to verify if the cluster software specification can be used to manage any vSAN witness hosts in the cluster.\n\nThis constant was added in __vSphere API 7.0.2.1__.\n\n\nThis enumeration was added in __vSphere API 7.0.0.0__.";

        let descriptions = parse_enum_descriptions(description);

        // Verify all 6 enum values are parsed correctly
        assert_eq!(descriptions.len(), 6);

        // Check specific values with their full descriptions
        assert_eq!(
            descriptions.get("SOFTWARE"),
            Some(&"Perform host software check. This check is to report standalone VIBs (VIBs which are not part of any component) and the features on the given cluster that cannot coexist with the feature which manages the cluster with a single software specification.".to_string())
        );

        assert_eq!(
            descriptions.get("VERSION"),
            Some(&"Perform host version check. This feature does not support hosts with version less than XYZ.".to_string())
        );

        assert_eq!(
            descriptions.get("STATELESSNESS"),
            Some(
                &"Perform host statelessness check. This feature does not support stateless hosts."
                    .to_string()
            )
        );

        assert_eq!(
            descriptions.get("VUM_REMEDIATION"),
            Some(&"Perform VUM active remediation check.".to_string())
        );

        assert_eq!(
            descriptions.get("SOFTWARE_SPECIFICATION_EXISTENCE"),
            Some(&"Perform cluster's software specification existence check.".to_string())
        );

        assert_eq!(
            descriptions.get("VSAN_WITNESS_ELIGIBILITY"),
            Some(&"Checks to verify if the cluster software specification can be used to manage any vSAN witness hosts in the cluster.\n\nThis constant was added in __vSphere API 7.0.2.1__.".to_string())
        );

        // Verify that the final trailing text after the enum values is not included in any description
        for (_, desc) in &descriptions {
            assert!(!desc.contains("This enumeration was added in __vSphere API 7.0.0.0__."));
        }
    }

    #[test]
    fn test_real_vcenter_enum_integration() {
        use crate::auto_model::loader::data_structures::to_enum;
        use indexmap::IndexMap;
        use openapi30::{RefOr, Schema};

        // Test with a real enum from vcenter.json
        let enum_json = r#"{
            "type": "string",
            "description": "The Appliance.AutoRollbackState enumerated type defines the sub status that can be reported for the auto rollback state during failed operation.\n\nPossible values:\n  - `ROLLBACK_NOT_STARTED`: The auto rollback is not started yet.\n  - `ROLLBACK_IN_PROGRESS`: The auto rollback is in progress.\n  - `ROLLBACK_SUCCEEDED`: The auto rollback is successful.\n  - `ROLLBACK_FAILED`: The auto rollback is failed.\n\n\nThis enumeration was added in __vSphere API 9.0.0.0__.",
            "enum": [
                "ROLLBACK_NOT_STARTED",
                "ROLLBACK_IN_PROGRESS",
                "ROLLBACK_SUCCEEDED",
                "ROLLBACK_FAILED"
            ]
        }"#;

        let enum_value: serde_json::Value =
            serde_json::from_str(enum_json).expect("Failed to parse enum JSON");
        let schema: Schema =
            serde_json::from_value(enum_value).expect("Failed to parse enum schema");
        let mut schemas = IndexMap::new();
        let ref_or_schema = RefOr::Val(Box::new(schema));
        schemas.insert("Appliance.AutoRollbackState".to_string(), ref_or_schema);

        let result = to_enum(
            "Appliance.AutoRollbackState",
            &schemas.get("Appliance.AutoRollbackState").unwrap(),
            &schemas,
        );
        assert!(result.is_ok(), "to_enum should succeed");

        let enum_data = result.unwrap().expect("Should return Some(Enum)");
        assert_eq!(enum_data.full_name, "Appliance.AutoRollbackState");
        assert_eq!(enum_data.values.len(), 4);

        // Check that descriptions were parsed correctly
        let rollback_not_started = enum_data
            .values
            .iter()
            .find(|v| v.name == "ROLLBACK_NOT_STARTED")
            .expect("Should find ROLLBACK_NOT_STARTED");
        assert_eq!(
            rollback_not_started.description,
            "The auto rollback is not started yet."
        );

        let rollback_in_progress = enum_data
            .values
            .iter()
            .find(|v| v.name == "ROLLBACK_IN_PROGRESS")
            .expect("Should find ROLLBACK_IN_PROGRESS");
        assert_eq!(
            rollback_in_progress.description,
            "The auto rollback is in progress."
        );

        let rollback_succeeded = enum_data
            .values
            .iter()
            .find(|v| v.name == "ROLLBACK_SUCCEEDED")
            .expect("Should find ROLLBACK_SUCCEEDED");
        assert_eq!(
            rollback_succeeded.description,
            "The auto rollback is successful."
        );

        let rollback_failed = enum_data
            .values
            .iter()
            .find(|v| v.name == "ROLLBACK_FAILED")
            .expect("Should find ROLLBACK_FAILED");
        assert_eq!(rollback_failed.description, "The auto rollback is failed.");
    }
}
