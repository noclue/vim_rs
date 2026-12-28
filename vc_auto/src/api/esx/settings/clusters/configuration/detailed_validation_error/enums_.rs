// Auto-generated enums

/// The Esx.Settings.Clusters.Configuration.DetailedValidationError.ErrorType enum contains the possible types of errors related to property validation.
///
/// Possible values:
///   - `GENERIC`: A generic error. Check the message property for more information.
///   - `ADDITIONAL_PROPERTY`: A property that is not specified in the schema was found.
///   - `INVALID_ENUM_OPTION`: The value of an enum property does not match one of the allowed values.
///   - `INVALID_TYPE`: The value of a property is not the expected type.
///   - `MAX_STRING_LENGTH`: The length of a string is larger than the maximum allowed.
///   - `MIN_STRING_LENGTH`: The length of a string is smaller than the minimum allowed.
///   - `MISSING_REQUIRED`: A required property is missing.
///   - `INVALID_UNION_TAG`: A property that is dependent on another property is invalid.
///   - `DUPLICATE_INSTANCE_ID`: An instance has an instance ID that was already used in another instance.
///   - `MAX_ARRAY_LENGTH`: The length of an array is larger than the maximum allowed.
///   - `MIN_ARRAY_LENGTH`: The length of an array is smaller than the minimum allowed.
///   - `MAX_VALUE`: The value of a numeric property is larger than the maximum allowed.
///   - `MIN_VALUE`: The value of a numeric property is smaller than the minimum allowed.
///   - `PATTERN_MISMATCH`: The value of a string property does not match the allowed pattern.
///   - `SCHEMA_NOT_FOUND`: A configuration was found for software that is not in the image associated with the cluster.
///   - `NULL_VALUE`: A property has a null value.
///   - `INVALID_DELETE_DEFAULT`: The property is only valid for mutable default configurations.
///   - `HOST_SPECIFIC_IN_PROFILE`: The property is host-specific, but was found in the profile section.
///   - `NOT_HOST_SPECIFIC`: The property is not host-specific, but was found in the host-specific section.
///   - `MISSING_INSTANCE_ID`: An instance does not have the required ID property.
///   - `EMPTY_PROPERTY`: An object or array property is empty.
///   - `KEY_IN_HOST_OVERRIDE`: The configuration exists in both host-override and host-specific sections.
///   - `PLACEHOLDER_FOUND`: The property contains a placeholder that must be replaced.
///   - `PROPERTY_NAME_MISMATCH`: A property name does not match the required pattern.
///   - `MISSING_REQUIRED_PROFILE_INSTANCE`: The host-specific configuration refers to an instance that does not exist in the profile section.
///   - `MISSING_REQUIRED_PROFILE_KEY`: The host-specific configuration refers to a configuration key that does not exist in the profile section.
///   - `HOST_SPECIFIC_KEY_IN_OVERRIDE`: A host-specific configuration was found in the host-override section.
///   - `UNION_CASE_WITHOUT_UNION_TAG`: A union-case property was provided, but the corresponding union tag property was not set.
///   - `MISSING_UNION_CASE`: A union-case property is missing when the corresponding union tag property is set.
///
/// This constant was added in __vSphere API 9.1.0.0__.
///
///
/// This enumeration was added in __vSphere API 8.0.2.0__.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ErrorType {
    /// A generic error. Check the message property for more information.
    Generic,
    /// A property that is not specified in the schema was found.
    AdditionalProperty,
    /// The value of an enum property does not match one of the allowed values.
    InvalidEnumOption,
    /// The value of a property is not the expected type.
    InvalidType,
    /// The length of a string is larger than the maximum allowed.
    MaxStringLength,
    /// The length of a string is smaller than the minimum allowed.
    MinStringLength,
    /// A required property is missing.
    MissingRequired,
    /// A property that is dependent on another property is invalid.
    InvalidUnionTag,
    /// An instance has an instance ID that was already used in another instance.
    DuplicateInstanceId,
    /// The length of an array is larger than the maximum allowed.
    MaxArrayLength,
    /// The length of an array is smaller than the minimum allowed.
    MinArrayLength,
    /// The value of a numeric property is larger than the maximum allowed.
    MaxValue,
    /// The value of a numeric property is smaller than the minimum allowed.
    MinValue,
    /// The value of a string property does not match the allowed pattern.
    PatternMismatch,
    /// A configuration was found for software that is not in the image associated with the cluster.
    SchemaNotFound,
    /// A property has a null value.
    NullValue,
    /// The property is only valid for mutable default configurations.
    InvalidDeleteDefault,
    /// The property is host-specific, but was found in the profile section.
    HostSpecificInProfile,
    /// The property is not host-specific, but was found in the host-specific section.
    NotHostSpecific,
    /// An instance does not have the required ID property.
    MissingInstanceId,
    /// An object or array property is empty.
    EmptyProperty,
    /// The configuration exists in both host-override and host-specific sections.
    KeyInHostOverride,
    /// The property contains a placeholder that must be replaced.
    PlaceholderFound,
    /// A property name does not match the required pattern.
    PropertyNameMismatch,
    /// The host-specific configuration refers to an instance that does not exist in the profile section.
    MissingRequiredProfileInstance,
    /// The host-specific configuration refers to a configuration key that does not exist in the profile section.
    MissingRequiredProfileKey,
    /// A host-specific configuration was found in the host-override section.
    HostSpecificKeyInOverride,
    /// A union-case property was provided, but the corresponding union tag property was not set.
    UnionCaseWithoutUnionTag,
    /// A union-case property is missing when the corresponding union tag property is set.
    ///
    /// This constant was added in __vSphere API 9.1.0.0__.
    MissingUnionCase,
    /// Enumeration value not known at compile time.
    Other_(String),
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown: string_variant
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    fn midiserde_classify(midiserde_text: &::core::primitive::str) -> ErrorType {
        const KEYS: &[(&::core::primitive::str, ::core::primitive::usize)] = &[
            ("ADDITIONAL_PROPERTY", 0usize),
            ("DUPLICATE_INSTANCE_ID", 1usize),
            ("EMPTY_PROPERTY", 2usize),
            ("GENERIC", 3usize),
            ("HOST_SPECIFIC_IN_PROFILE", 4usize),
            ("HOST_SPECIFIC_KEY_IN_OVERRIDE", 5usize),
            ("INVALID_DELETE_DEFAULT", 6usize),
            ("INVALID_ENUM_OPTION", 7usize),
            ("INVALID_TYPE", 8usize),
            ("INVALID_UNION_TAG", 9usize),
            ("KEY_IN_HOST_OVERRIDE", 10usize),
            ("MAX_ARRAY_LENGTH", 11usize),
            ("MAX_STRING_LENGTH", 12usize),
            ("MAX_VALUE", 13usize),
            ("MIN_ARRAY_LENGTH", 14usize),
            ("MIN_STRING_LENGTH", 15usize),
            ("MIN_VALUE", 16usize),
            ("MISSING_INSTANCE_ID", 17usize),
            ("MISSING_REQUIRED", 18usize),
            ("MISSING_REQUIRED_PROFILE_INSTANCE", 19usize),
            ("MISSING_REQUIRED_PROFILE_KEY", 20usize),
            ("MISSING_UNION_CASE", 21usize),
            ("NOT_HOST_SPECIFIC", 22usize),
            ("NULL_VALUE", 23usize),
            ("PATTERN_MISMATCH", 24usize),
            ("PLACEHOLDER_FOUND", 25usize),
            ("PROPERTY_NAME_MISMATCH", 26usize),
            ("SCHEMA_NOT_FOUND", 27usize),
            ("UNION_CASE_WITHOUT_UNION_TAG", 28usize),
        ];
        let midiserde_at = KEYS
            .partition_point(|midiserde_probe| midiserde_probe.0 < midiserde_text);
        if midiserde_at < KEYS.len() && KEYS[midiserde_at].0 == midiserde_text {
            match KEYS[midiserde_at].1 {
                0usize => ErrorType::AdditionalProperty,
                1usize => ErrorType::DuplicateInstanceId,
                2usize => ErrorType::EmptyProperty,
                3usize => ErrorType::Generic,
                4usize => ErrorType::HostSpecificInProfile,
                5usize => ErrorType::HostSpecificKeyInOverride,
                6usize => ErrorType::InvalidDeleteDefault,
                7usize => ErrorType::InvalidEnumOption,
                8usize => ErrorType::InvalidType,
                9usize => ErrorType::InvalidUnionTag,
                10usize => ErrorType::KeyInHostOverride,
                11usize => ErrorType::MaxArrayLength,
                12usize => ErrorType::MaxStringLength,
                13usize => ErrorType::MaxValue,
                14usize => ErrorType::MinArrayLength,
                15usize => ErrorType::MinStringLength,
                16usize => ErrorType::MinValue,
                17usize => ErrorType::MissingInstanceId,
                18usize => ErrorType::MissingRequired,
                19usize => ErrorType::MissingRequiredProfileInstance,
                20usize => ErrorType::MissingRequiredProfileKey,
                21usize => ErrorType::MissingUnionCase,
                22usize => ErrorType::NotHostSpecific,
                23usize => ErrorType::NullValue,
                24usize => ErrorType::PatternMismatch,
                25usize => ErrorType::PlaceholderFound,
                26usize => ErrorType::PropertyNameMismatch,
                27usize => ErrorType::SchemaNotFound,
                28usize => ErrorType::UnionCaseWithoutUnionTag,
                _ => ErrorType::Other_(::std::borrow::ToOwned::to_owned(midiserde_text)),
            }
        } else {
            ErrorType::Other_(::std::borrow::ToOwned::to_owned(midiserde_text))
        }
    }
    impl ::midiserde::Deserialize for ErrorType {
        fn begin(
            midiserde_value: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_value)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<ErrorType> {
        fn string(
            &mut self,
            midiserde_text: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<()> {
            let midiserde_value = midiserde_classify(midiserde_text);
            self.out = ::core::option::Option::Some(midiserde_value);
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_wire(midiserde_this: &ErrorType) -> &::core::primitive::str {
        match midiserde_this {
            ErrorType::Generic => "GENERIC",
            ErrorType::AdditionalProperty => "ADDITIONAL_PROPERTY",
            ErrorType::InvalidEnumOption => "INVALID_ENUM_OPTION",
            ErrorType::InvalidType => "INVALID_TYPE",
            ErrorType::MaxStringLength => "MAX_STRING_LENGTH",
            ErrorType::MinStringLength => "MIN_STRING_LENGTH",
            ErrorType::MissingRequired => "MISSING_REQUIRED",
            ErrorType::InvalidUnionTag => "INVALID_UNION_TAG",
            ErrorType::DuplicateInstanceId => "DUPLICATE_INSTANCE_ID",
            ErrorType::MaxArrayLength => "MAX_ARRAY_LENGTH",
            ErrorType::MinArrayLength => "MIN_ARRAY_LENGTH",
            ErrorType::MaxValue => "MAX_VALUE",
            ErrorType::MinValue => "MIN_VALUE",
            ErrorType::PatternMismatch => "PATTERN_MISMATCH",
            ErrorType::SchemaNotFound => "SCHEMA_NOT_FOUND",
            ErrorType::NullValue => "NULL_VALUE",
            ErrorType::InvalidDeleteDefault => "INVALID_DELETE_DEFAULT",
            ErrorType::HostSpecificInProfile => "HOST_SPECIFIC_IN_PROFILE",
            ErrorType::NotHostSpecific => "NOT_HOST_SPECIFIC",
            ErrorType::MissingInstanceId => "MISSING_INSTANCE_ID",
            ErrorType::EmptyProperty => "EMPTY_PROPERTY",
            ErrorType::KeyInHostOverride => "KEY_IN_HOST_OVERRIDE",
            ErrorType::PlaceholderFound => "PLACEHOLDER_FOUND",
            ErrorType::PropertyNameMismatch => "PROPERTY_NAME_MISMATCH",
            ErrorType::MissingRequiredProfileInstance => {
                "MISSING_REQUIRED_PROFILE_INSTANCE"
            }
            ErrorType::MissingRequiredProfileKey => "MISSING_REQUIRED_PROFILE_KEY",
            ErrorType::HostSpecificKeyInOverride => "HOST_SPECIFIC_KEY_IN_OVERRIDE",
            ErrorType::UnionCaseWithoutUnionTag => "UNION_CASE_WITHOUT_UNION_TAG",
            ErrorType::MissingUnionCase => "MISSING_UNION_CASE",
            ErrorType::Other_(midiserde_payload) => midiserde_payload,
        }
    }
    impl ::midiserde::Serialize for ErrorType {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Str(
                ::std::borrow::Cow::Borrowed(midiserde_wire(self)),
            )
        }
    }
};

