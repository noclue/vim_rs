use convert_case::{Case, Casing};
use std::collections::HashSet;

use indexmap::IndexMap;
use openapi30::OpenAPI; // Ensure OpenAPI is imported for TryFrom signature
// Other openapi30 types like DataFormat, RefOr, SchemaType are not directly used here anymore
// serde_json::Value is no longer used here
// use serde_json::Value;

///! This file is part of the `auto_build` crate, which converts vSphere Automation OpenAPI spec
///! into Rust bindings.

pub struct ApiModel {
    /// The structs that are part of this API
    pub structs: IndexMap<String, Structure>,
    /// The enums that are part of this API
    pub enums: IndexMap<String, Enum>,
    /// The interfaces that are part of this API
    pub interfaces: IndexMap<String, Interface>,
    /// Module tree starting wiht the root module
    pub module_tree: Module,
    /// Boxing and compatibility decisions recorded during load/transform.
    pub decisions: Vec<String>,
    /// Documented enum recoveries applied to original declaration sites.
    pub enum_recoveries: Vec<EnumRecovery>,
}

/// One documented enum-link recovery at an original source site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumRecovery {
    pub site: String,
    pub target: String,
    pub kind: String,
}

impl TryFrom<OpenAPI> for ApiModel {
    // Changed to use the imported OpenAPI directly
    type Error = anyhow::Error;

    fn try_from(value: OpenAPI) -> Result<Self, Self::Error> {
        // Changed to use the imported OpenAPI directly
        // Delegate to the loader module
        crate::auto_model::loader::load_validated_api_model(&value)
    }
}

/// Represents a module in the API.
/// A module is a collection of data structures, enums, interfaces and submodules.
/// The module tree is a tree of modules.
/// The root module is the top level module.
#[derive(Debug, Clone)]
pub struct Module {
    /// The name of the module, e.g. "appliance", "content", "vcenter", "vm"
    pub name: String,
    /// The full names of the data structures that are part of this module
    pub data_structures: IndexMap<String, String>,
    /// The full names of the enums that are part of this module
    pub enums: IndexMap<String, String>,
    /// The full names of the interfaces that are part of this module
    pub interfaces: IndexMap<String, String>,
    /// The submodules of this module
    pub submodules: IndexMap<String, Module>,
}

impl Module {
    pub fn empty() -> Self {
        Self {
            name: "".to_string(),
            data_structures: IndexMap::new(),
            enums: IndexMap::new(),
            interfaces: IndexMap::new(),
            submodules: IndexMap::new(),
        }
    }
}

/// Represents a single tag from the OpenAPI spec that translates to a Rust struct. For example the
/// "Appliance.Access.Consolecli" tag will be translated to the "Consolecli" struct in Rust. The
/// "Appliance.Access.Consolecli" tag will host the "Appliance.Access.Consolecli_get" and
/// "Appliance.Access.Consolecli_set" operations.
#[derive(Clone)]
pub struct Interface {
    /// The name of the interface, e.g. "Appliance.Access.Consolecli"
    pub name: String,
    /// The description of the interface, e.g. "Appliance.Access.Consolecli resource provides operations Get/Set enabled state of CLI."
    /// This is used to generate the doc comment for the interface.
    pub description: String,
    /// The operations that are part of this interface e.g. "Appliance.Access.Shell_get"
    pub operations: IndexMap<String, Operation>,
}

/// HTTP Status code
pub type HttpStatusCode = u16;

/// Represents a single operation from the OpenAPI spec that translates to a Rust function. For
/// example the "Appliance.Access.Consolecli_get" operation will be translated to the "get" function
/// in Rust. The "Appliance.Access.Consolecli_get" operation will be part of the "Consolecli"
/// struct implementation.
#[derive(Clone)]
pub struct Operation {
    /// The name of the operation, e.g. "Appliance.Access.Consolecli_get"
    pub name: String,
    /// The HTTP method of the operation, e.g. "GET"
    pub method: String,
    /// The path of the operation, e.g. "/appliance/access/consolecli"
    pub path: String,
    /// The parameters of the operation, e.g. "name", "type", "sub_type"
    pub parameters: IndexMap<String, Parameter>,
    /// The request body of the operation
    pub request_body: Option<RequestBody>,
    /// The success response of the operation, e.g. "200"
    pub success_response: Option<Response>,
    /// The error schemas of the operation, e.g. "Vapi.Std.Errors.Error"
    pub error_schemas: HashSet<DataType>,
}

#[derive(Debug, Clone)]
pub struct Response {
    /// The HTTP status code of the response, e.g. "200", "400", "500"
    pub status_code: HttpStatusCode,
    /// The description of the response, e.g. "OK", "Bad Request", "Internal Server Error"
    pub description: String,
    /// The content of the response, e.g. "application/json", "text/plain"
    pub content: DataType,
}

/// The type of content in the HTTP body. This is used to determine how the response is deserialized.
#[derive(Debug, PartialEq, Clone)]
pub enum MediaType {
    /// The content is in JSON format.
    Json,
    /// The content is in form urlencoded format. See hhttps://datatracker.ietf.org/doc/html/rfc1866#section-8.2.1
    FormUrlEncoded,
}

/// Represents a single request body from the OpenAPI spec that translates to a Rust function
/// argument.
#[derive(Debug, PartialEq, Clone)]
pub struct RequestBody {
    /// A brief description of the request body. This could contain examples of use. CommonMark
    /// syntax MAY be used for rich text representation.
    pub description: String,
    /// The content of the request body.
    pub data_type: DataType,
    /// The media type of the request body. This is used to determine how the request body is
    /// serialized and the content type of the request.
    /// For example, if the media type is "application/json", the request body will be serialized
    /// as JSON and the content type will be set to "application/json".
    /// If the media type is "application/x-www-form-urlencoded", the request body will be serialized
    /// as form urlencoded and the content type will be set to "application/x-www-form-urlencoded".
    pub media_type: MediaType,
}

/// The location of the parameter in the HTTP request. This is used to determine how the parameter
/// is passed to the function. For example, a "path" parameter is passed as a path argument, a
/// "query" parameter is passed as a query argument, and a "header" parameter is passed as a header
/// argument.
#[derive(Debug, PartialEq, Clone)]
pub enum ParameterLocation {
    // Made public
    Path,
    Query,
    Header,
}

/// Represents a single parameter from the OpenAPI spec that translates to a Rust function argument.
/// For example the "name" parameter will be translated to the "name" argument in Rust.
#[derive(Debug, PartialEq, Clone)] // Added Clone for testing
pub struct Parameter {
    // Made public
    /// The name of the parameter, e.g. "name"
    pub name: String,
    /// The location of the parameter, e.g. "path", "query", "header"
    pub location: ParameterLocation,
    /// The type of the parameter, e.g. "String", "Long", "Boolean"
    pub data_type: DataType,
    /// The description of the parameter, e.g. "Name of the disk controller"
    pub description: String,
}

#[derive(Debug, PartialEq, Clone, Hash, Eq)]
pub enum PrimitiveType {
    /// Represent a boolean value in the OpenAPI spec.
    /// Example OpenAPI schema:
    /// ```json
    /// "enabled": {
    ///  "type": "boolean",
    ///  "description": "Whether the service is enabled.\n\nThis field is required."
    /// }
    /// ```
    Boolean,
    /// Represent a number value in the OpenAPI spec.
    /// Example OpenAPI schema:
    /// ```json
    /// "size": {
    ///   "type": "number",
    ///   "format": "int64",
    ///   "description": "Size of the disk in bytes.\n\nThis field is required."
    ///  }
    /// ```
    Long,
    /// Represent a floating point number value in the OpenAPI spec.
    /// Example OpenAPI schema:
    /// ```json
    /// "size": {
    ///  "type": "number",
    ///  "format": "double",
    /// }
    /// ```
    Double,
    /// Represent a string value in the OpenAPI spec.
    /// Example OpenAPI schema:
    /// ```json
    /// "service": {
    ///     "type": "string",
    ///     "description": "Identifier of the service containing the operation.\n\nThis ..."
    /// },
    /// ```
    String,
    /// Represent a binary value in the OpenAPI spec.
    /// Example OpenAPI schema:
    /// ```json
    /// "data": {
    ///  "type": "string",
    ///  "format": "byte",
    ///  "description": "Data to be uploaded.\n\nThis field is required."
    /// }
    /// ```
    Binary,
    /// Represent a secret value in the OpenAPI spec like password or key. This type is meant to
    /// suppress logging of the value.
    /// Example OpenAPI schema:
    /// ```json
    /// "password": {
    ///   "type": "string",
    ///   "format": "password",
    ///   "description": "Password for the user.\n\nThis field is required."
    /// }
    /// ```
    Secret,
    /// Represent a date time value in the OpenAPI spec.
    /// Example OpenAPI schema:
    /// ```json
    /// "created": {
    ///  "type": "string",
    ///  "format": "date-time",
    ///  "description": "Date and time when the disk was created.\n\nThis field is required."
    /// }
    /// ```
    DateTime,
    /// Represent a URL value in the OpenAPI spec.
    /// Example OpenAPI schema:
    /// ```json
    /// "url": {
    ///  "type": "string",
    ///  "format": "uri",
    ///  "description": "URL of the resource.\n\nThis field is required."
    /// }
    /// ```
    Uri,
    /// Represents a type that is only known at runtime i.e. "any"
    /// Example OpenAPI schema:
    /// ```json
    /// "result": {
    ///    "description": "Result of the operation. \n\n If an operation reports partial ..."
    ///  },
    /// ```
    Opaque,
    /// Schemaless object type in the OpenAPI spec.
    /// Example OpenAPI schema:
    /// ```json
    /// "object": {
    ///    "type": "object",
    ///    "description": "Object containing the operation.\n\nThis field is required."
    /// }
    /// ```
    Object,
}

/// Represents a single enum value from the OpenAPI spec that translates to a Rust enum variant.
/// For example:
/// ```json
/// "Esx.Settings.Clusters.Configuration.ComplianceStatus": {
///     "type": "string",
///     "description": "This Esx.Settings.Clusters.Configuration.ComplianceStatus enumerated type represents the compliance status of desired configuration on the ESXi host.\n\nPossible values:\n  - `COMPLIANT`: ESXi host is in compliance with Desired configuration.\n  - `NON_COMPLIANT`: ESXi host is not in compliance with Desired configuration.\n\n\nThis enumeration was added in __vSphere API 8.0.1.0__.",
///     "enum": [
///         "COMPLIANT",
///         "NON_COMPLIANT"
///     ]
/// },
/// ```
/// The "COMPLIANT" and "NON_COMPLIANT" values will be translated to the "COMPLIANT" and "NON_COMPLIANT" variants in Rust.
/// The "Esx.Settings.Clusters.Configuration.ComplianceStatus" enum will be translated to the "ComplianceStatus" enum in Rust.
/// The "ESXi host is in compliance with Desired configuration." will be translated to the "description" field of the "COMPLIANT" enum value.
/// The "ESXi host is not in compliance with Desired configuration." will be translated to the "description" field of the "NON_COMPLIANT" enum value.
/// The documentation of the enum values is terminated by 3 newlines. Each enum value documentation starts with "\n  - `{value}`: " token.
#[derive(Debug, PartialEq, Clone)]
pub struct EnumValue {
    /// The name of the enum value, e.g. "SSD"
    pub name: String,
    /// The description of the enum value, e.g. "SSD"
    pub description: String,
}

/// Represents a single enum from the OpenAPI spec that translates to a Rust enum. For example the
/// "DiskType" enum will be translated to the "DiskType" enum in Rust. The "DiskType" enum will
/// contain the "SSD" and "HDD" variants.
#[derive(Debug, PartialEq, Clone)]
pub struct Enum {
    // Made public
    /// The full original name of the enum from the OpenAPI spec, e.g., "Appliance.AutoRollbackState"
    pub full_name: String,
    /// The description of the enum, e.g. "The Appliance.AutoRollbackState enumerated type defines..."
    pub description: String,
    /// The values of the enum, e.g. "SSD", "HDD"
    pub values: Vec<EnumValue>,
}

/// Represents a schema object from the OpenAPI spec that translates to a Rust struct. For example:
/// ```json
/// "Content.Type.Ovf.DiskController": {
/// "required": [
///     "name"
///   ],
///   "type": "object",
///   "properties": {
///     "name": {
///       "type": "string",
///       "description": "Name of the disk controller"
///     },
///     "type": {
///       "type": "string",
///       "description": "Disk controller type: DiskControllerType.IDE.SATA.SCSI;\n\nIt is optional to specify a disk controller type."
///     },
///     "sub_type": {
///       "type": "string",
///       "description": "Disk controller sub type: DiskControllerSubType\n\nIt is optional to specify a disk controller subtype."
///     }
///   },
///   "description": "Provide the disk controller information in a template VM."
/// },
/// ```
/// The "Content.Type.Ovf.DiskController" object will be translated to the "DiskController" struct in
/// Rust. The "DiskController" struct will contain the "name", "type" and "sub_type" fields.
/// The "DiskController" struct will be part of the "Content::Type::Ovf" module.
#[derive(Debug, PartialEq, Clone)]
pub struct Structure {
    // Made public
    /// The full original name of the struct from the OpenAPI spec, e.g., "Content.Type.Ovf.DiskController"
    pub full_name: String,
    /// The description of the struct, e.g. "Provide the disk controller information in a template VM."
    /// This is used to generate the doc comment for the struct.
    pub description: String,
    /// The fields of the struct, e.g. "name", "type", "sub_type"
    pub fields: IndexMap<String, Field>,
    /// If this struct is a derived type (allOf), this is Some(base type name)
    pub base_type: Option<String>,
    /// If this struct is a polymorphic root, this is Some(discriminator info)
    pub discriminator: Option<DiscriminatorInfo>,
}

impl Structure {
    pub fn get_rust_name(&self) -> String {
        self.full_name
            .split('.')
            .last()
            .unwrap()
            .to_case(Case::Pascal)
    }
}

/// Information about a discriminator for polymorphic types (OpenAPI inheritance)
#[derive(Debug, PartialEq, Clone)]
pub struct DiscriminatorInfo {
    /// The name of the discriminator field (e.g., "error")
    pub property_name: String,
    /// Mapping from discriminator value to type name (e.g., "invalid_client" -> "InvalidClient")
    pub mapping: IndexMap<String, String>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Field {
    // Made public
    /// The name of the field, e.g. "name"
    pub name: String,
    /// The type of the field, e.g. "String", "Long", "Boolean"
    pub data_type: DataType,
    /// The description of the field, e.g. "Name of the disk controller"
    pub description: String,
    /// Schema that originally declared this field.
    pub origin_schema: String,
    /// Property name on the declaring schema.
    pub origin_field: String,
    /// True when the field or a nested leaf uses `format: password`.
    pub secret: bool,
}

/// Represents a single data type from the OpenAPI spec that translates to a Rust type.
#[derive(Debug, PartialEq, Clone, Hash, Eq)]
pub enum DataType {
    // Made public
    /// A primitive type like boolean, number, string, etc.
    Primitive(PrimitiveType),
    /// An array of another type in the OpenAPI spec.
    /// Example OpenAPI schema:
    /// ```json
    /// "families": {
    ///     "uniqueItems": true,
    ///     "type": "array",
    ///     "description": "Host's family name.\n\nThis property was added in __vSphere API 9.0.0.0__.\n\nIf missing or `null`, family name will not be used for image selection Maps to \"Family\" in SMBIOS: System Information (Type 1) and offset 1Ah",
    ///     "items": {
    ///         "type": "string"
    ///     }
    /// },
    /// ```
    Array(Box<DataType>),
    /// A set of another type in the OpenAPI spec.
    /// Example OpenAPI schema:
    /// ```json
    /// "schema": {
    ///   "uniqueItems": true,
    ///   "type": "array",
    ///   "items": {
    ///     "type": "string"
    ///   }
    /// },
    /// ```
    Set(Box<DataType>),
    /// A map of another type in the OpenAPI spec.
    /// Example OpenAPI schema:
    /// ```json
    /// "components": {
    ///  "type": "object",
    ///  "additionalProperties": {
    ///   "$ref": "#/components/schemas/Esx.Hosts.ComponentInfo"
    ///  },
    /// "description": "Components registered by the solution.\n\nThis property was added in __vSphere API 7.0.0.0__.\n\nWhen clients pass a value of this schema as a parameter, the key in the property map must be an identifier for the resource type: `com.vmware.esx.hosts.component`. When operations return a value of this schema as a response, the key in the property map will be an identifier for the resource type: `com.vmware.esx.hosts.component`."
    /// }
    /// ```
    Map(Box<DataType>),
    /// A reference to an enum in the OpenAPI spec.
    /// Example OpenAPI schema:
    /// ```json
    /// "disk_type": {
    ///  "type": "string",
    ///  "enum": [
    ///   "SSD",
    ///   "HDD"
    ///  ],
    Enum(String),
    /// A reference to a schema object in the OpenAPI spec.
    /// Example OpenAPI schema:
    /// ```json
    /// "message": {
    ///   "description": "The notification message.\n\nThis property was added in __vSphere API 7.0.2.0__.",
    ///   "allOf": [
    ///     {
    ///       "$ref": "#/components/schemas/Vapi.Std.LocalizableMessage"
    ///     }
    ///   ]
    /// },
    /// ```
    Object(String),
    /// An optional type that can wrap any other data type.
    /// This represents optional/nullable fields in the OpenAPI spec in the following cases:
    ///
    /// 1. **Schema fields not in the `required` array**: Fields in object schemas that are not listed
    ///    in the schema's `required` array are optional.
    ///    Example: A field "optional_field" in a schema without "optional_field" in required array.
    ///
    /// 2. **Parameters with `required: false`**: Operation parameters marked as not required.
    ///    Example: Query parameters that can be omitted from the request.
    ///
    /// 3. **Request bodies with `required: false`**: Request bodies that are not mandatory.
    ///    Example: POST operations where the body can be empty.
    ///
    /// 4. **Response schemas with `nullable: true`**: Response fields that can be null.
    ///    Example: `Esx.Settings.ComponentInfo` fields that may be null in responses.
    ///
    /// 5. **Fields with explicit `nullable: true`**: Schema fields explicitly marked as nullable.
    ///    Example: A field that can be either a value or null.
    ///
    /// ```
    Optional(Box<DataType>),
    /// A boxed type used to break circular references.
    /// This represents types that are wrapped in Box<T> to avoid Rust compiler sizing issues.
    /// Example: Box<SomeType> to break circular references between structs.
    Boxed(Box<DataType>),
}
