use crate::auto_model::loader::module_tree::safe_module_name;
use crate::auto_model::model::{
    ApiModel, DataType, Interface, Operation, ParameterLocation, PrimitiveType,
};
use crate::printer::{FilePrinter, IndentType, Printer};
use convert_case::{Case, Casing};
// use std::io::Write;

pub struct ProxyGenerator {
    printer: FilePrinter,
    helpers_emitted: bool,
}

impl Printer for ProxyGenerator {
    fn println(&mut self, s: &str) -> crate::printer::Result<()> {
        self.printer.println(s)
    }
    fn newline(&mut self) -> crate::printer::Result<()> {
        self.printer.newline()
    }
    fn print(&mut self, s: &str) -> crate::printer::Result<()> {
        self.printer.print(s)
    }
    fn print_indent(&mut self) -> crate::printer::Result<()> {
        self.printer.print_indent()
    }
    fn indent(&mut self) {
        self.printer.indent()
    }
    fn dedent(&mut self) {
        self.printer.dedent()
    }
}

impl ProxyGenerator {
    pub fn new(file: std::fs::File) -> Self {
        Self {
            printer: FilePrinter::new(file, Some(IndentType::Space), Some(4)),
            helpers_emitted: false,
        }
    }

    pub fn generate_interface(
        &mut self,
        interface: &Interface,
        api_model: &ApiModel,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Ensure helpers are available once per file
        self.emit_helpers_once()?;

        // Struct declaration generic over HttpClient
        let rust_struct_name = interface
            .name
            .split('.')
            .last()
            .unwrap()
            .to_case(Case::Pascal);
        self.generate_doc(&interface.description)?;
        self.println(&format!(
            "pub struct {}<C: crate::core::client::HttpClient> {{",
            rust_struct_name
        ))?;
        self.indent();
        self.println("client: C,")?;
        self.dedent();
        self.println("}")?;
        self.newline()?;

        // Impl block
        self.println(&format!(
            "impl<C: crate::core::client::HttpClient> {}<C> {{",
            rust_struct_name
        ))?;
        self.indent();
        self.println("pub fn new(client: C) -> Self {")?;
        self.indent();
        self.println("Self { client }")?;
        self.dedent();
        self.println("}")?;
        self.newline()?;

        // Methods in stable order
        let mut op_list: Vec<_> = interface.operations.values().cloned().collect();
        op_list.sort_by(|a, b| {
            self.method_name_for(interface, a)
                .cmp(&self.method_name_for(interface, b))
        });
        for op in op_list {
            self.generate_operation_method(interface, &op, api_model)?;
            self.newline()?;
        }

        self.dedent();
        self.println("}")?;
        self.newline()?;
        Ok(())
    }

    fn generate_operation_method(
        &mut self,
        interface: &Interface,
        op: &Operation,
        api_model: &ApiModel,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Determine method name
        let method_name = self.method_name_for(interface, op);

        // Determine return type and which HttpClientExt method to use
        let (return_ty, call_kind) = if let Some(success) = &op.success_response {
            let ty = self.convert_data_type_to_rust(&success.content, api_model)?;
            (ty, RequestCallKind::Json)
        } else {
            ("()".to_string(), RequestCallKind::Void)
        };

        // Determine error type E
        let error_ty = select_error_type(&op);

        // Build function signature
        let mut params_sig: Vec<String> = Vec::new();
        let mut path_params: Vec<(&str, String)> = Vec::new();
        let mut query_params: Vec<(&str, String, bool)> = Vec::new();
        let mut header_params: Vec<(&str, String, bool)> = Vec::new();

        for (name, param) in &op.parameters {
            let rust_ty = self.convert_data_type_to_rust(&param.data_type, api_model)?;
            match param.location {
                ParameterLocation::Path => {
                    params_sig.push(format!("{}: {}", name.to_case(Case::Snake), rust_ty));
                    path_params.push((name.as_str(), rust_ty));
                }
                ParameterLocation::Query => {
                    params_sig.push(format!("{}: {}", name.to_case(Case::Snake), rust_ty));
                    let is_optional = matches!(param.data_type, DataType::Optional(_));
                    query_params.push((name.as_str(), rust_ty, is_optional));
                }
                ParameterLocation::Header => {
                    params_sig.push(format!("{}: {}", name.to_case(Case::Snake), rust_ty));
                    let is_optional = matches!(param.data_type, DataType::Optional(_));
                    header_params.push((name.as_str(), rust_ty, is_optional));
                }
            }
        }

        // Request body
        if let Some(body) = &op.request_body {
            let body_ty = self.convert_data_type_to_rust(&body.data_type, api_model)?;
            params_sig.push(format!("body: {}", body_ty));
        }

        let sig = format!(
            "pub async fn {}(&self, {}) -> Result<{}, crate::core::errors::ApiError<{}>>",
            method_name,
            params_sig.join(", "),
            return_ty,
            error_ty
        );
        self.println(&sig)?;
        self.println("{")?;
        self.indent();

        // Build path string with replacements
        let path_template = op.path.clone();
        self.println(&format!(
            "let mut path = \"{}\".to_string();",
            path_template.replace("\\\"", "\\\\\"")
        ))?;
        for (name, _ty) in &path_params {
            let var = name.to_case(Case::Snake);
            self.println(&format!(
                "path = path.replace(\"{{{}}}\", &crate::core::helpers::encode_path_segment(&crate::core::helpers::to_string(&{})));",
                name,
                var
            ))?;
        }

        // Build query vector
        self.println("let mut query: Vec<(String, String)> = Vec::new();")?;
        for (name, _ty, _opt) in &query_params {
            let var = name.to_case(Case::Snake);
            self.generate_query_append(name, &var, &op, api_model)?;
        }

        // Build headers vector
        self.println("let mut headers: Vec<(String, String)> = Vec::new();")?;
        for (name, _ty, _opt) in &header_params {
            let var = name.to_case(Case::Snake);
            self.generate_header_append(name, &var, &op, api_model)?;
        }

        // Body
        match (&op.request_body, &call_kind) {
            (Some(_), RequestCallKind::Json) | (Some(_), RequestCallKind::Void) => {
                self.println("let body = crate::core::errors::HttpBody::Json(serde_json::to_value(&body).map_err(|e| crate::core::errors::ApiError::ClientError(crate::core::errors::ClientError::InvalidResponse(e.to_string())))?);")?;
            }
            (None, _) => {
                self.println("let body = crate::core::errors::HttpBody::Empty;")?;
            }
        }

        // Accept and content-type
        match &call_kind {
            RequestCallKind::Json => {
                self.println("let accept = Some(\"application/json\".to_string());")?;
            }
            RequestCallKind::Void => {
                self.println("let accept = None;")?;
            }
        }
        if op.request_body.is_some() {
            self.println("let content_type = Some(\"application/json\".to_string());")?;
        } else {
            self.println("let content_type = None;")?;
        }

        // HttpRequest
        let http_method = map_http_method(&op.method);
        self.println(&format!("let req = crate::core::errors::HttpRequest {{ method: {}, path, query, headers, body, accept, content_type, timeout_ms: None }};", http_method))?;

        // Call client
        match &call_kind {
            RequestCallKind::Json => {
                self.println(&format!(
                    "self.client.request_json::<{}, {}>(req).await",
                    return_ty, error_ty
                ))?;
            }
            RequestCallKind::Void => {
                self.println(&format!(
                    "self.client.request_void::<{}>(req).await",
                    error_ty
                ))?;
            }
        }

        self.dedent();
        self.println("}")?;
        Ok(())
    }

    fn method_name_for(&self, interface: &Interface, op: &Operation) -> String {
        let prefix = format!("{}_", interface.name);
        let raw = op
            .name
            .strip_prefix(&prefix)
            .unwrap_or(&op.name)
            .to_string();
        // replace $ with underscore e.g. deploy$task -> deploy_task
        let raw = raw.replace("$", "_");
        raw.to_case(Case::Snake)
    }

    fn generate_doc(&mut self, description: &str) -> Result<(), Box<dyn std::error::Error>> {
        for line in description.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                self.println("///")?;
            } else {
                self.println(&format!("/// {trimmed}"))?;
            }
        }
        Ok(())
    }

    fn convert_data_type_to_rust(
        &self,
        data_type: &DataType,
        api_model: &ApiModel,
    ) -> Result<String, Box<dyn std::error::Error>> {
        Ok(match data_type {
            DataType::Primitive(p) => self.convert_primitive_type_to_rust(p),
            DataType::Array(inner) => {
                format!("Vec<{}>", self.convert_data_type_to_rust(inner, api_model)?)
            }
            DataType::Set(inner) => {
                format!("Vec<{}>", self.convert_data_type_to_rust(inner, api_model)?)
            }
            DataType::Map(inner) => format!(
                "indexmap::IndexMap<String, {}>",
                self.convert_data_type_to_rust(inner, api_model)?
            ),
            DataType::Enum(name) => self.convert_full_type_to_rust_path(name),
            DataType::Object(name) => self.convert_full_type_to_rust_path(name),
            DataType::Optional(inner) => format!(
                "Option<{}>",
                self.convert_data_type_to_rust(inner, api_model)?
            ),
            DataType::Boxed(inner) => {
                format!("Box<{}>", self.convert_data_type_to_rust(inner, api_model)?)
            }
        })
    }

    fn convert_primitive_type_to_rust(&self, primitive_type: &PrimitiveType) -> String {
        match primitive_type {
            PrimitiveType::Boolean => "bool".to_string(),
            PrimitiveType::Long => "i64".to_string(),
            PrimitiveType::Double => "f64".to_string(),
            PrimitiveType::String => "String".to_string(),
            PrimitiveType::Binary => "Vec<u8>".to_string(),
            PrimitiveType::Secret => "String".to_string(),
            PrimitiveType::DateTime => "String".to_string(),
            PrimitiveType::Uri => "String".to_string(),
            PrimitiveType::Opaque => "serde_json::Value".to_string(),
            PrimitiveType::Object => "indexmap::IndexMap<String, serde_json::Value>".to_string(),
        }
    }

    fn convert_full_type_to_rust_path(&self, full_name: &str) -> String {
        let parts: Vec<&str> = full_name.split('.').collect();
        if parts.len() == 1 {
            return parts[0].to_case(Case::Pascal);
        }
        let mut path_parts = Vec::new();
        for part in &parts[..parts.len() - 1] {
            path_parts.push(safe_module_name(part));
        }
        path_parts.push(parts[parts.len() - 1].to_case(Case::Pascal));
        format!("crate::bindings::{}", path_parts.join("::"))
    }

    // reserved: older approach used a prefix helper name planner; keep no-op to avoid churn
    #[allow(dead_code)]
    fn value_to_string_helper_prefix(&self) -> &'static str {
        "__auto"
    }

    fn generate_query_append(
        &mut self,
        name: &str,
        var: &str,
        _op: &Operation,
        _api_model: &ApiModel,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Use serde_json::to_value to get proper wire representation for enums
        let key = name.to_string();
        self.println(&format!("{{ let key = \"{}\".to_string();", key))?;
        self.indent();
        self.println(&format!(
            "crate::core::helpers::push_query(&mut query, key, &{});",
            var
        ))?;
        self.dedent();
        self.println("}")?;
        Ok(())
    }

    fn generate_header_append(
        &mut self,
        name: &str,
        var: &str,
        _op: &Operation,
        _api_model: &ApiModel,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let key = name.to_string();
        self.println(&format!("{{ let key = \"{}\".to_string();", key))?;
        self.indent();
        self.println(&format!(
            "crate::core::helpers::push_header(&mut headers, key, &{});",
            var
        ))?;
        self.dedent();
        self.println("}")?;
        Ok(())
    }
}

enum RequestCallKind {
    Json,
    Void,
}

fn map_http_method(m: &str) -> &'static str {
    match m.to_ascii_uppercase().as_str() {
        "GET" => "crate::core::errors::HttpMethod::Get",
        "POST" => "crate::core::errors::HttpMethod::Post",
        "PUT" => "crate::core::errors::HttpMethod::Put",
        "DELETE" => "crate::core::errors::HttpMethod::Delete",
        "PATCH" => "crate::core::errors::HttpMethod::Patch",
        _ => "crate::core::errors::HttpMethod::Get",
    }
}

fn select_error_type(op: &Operation) -> String {
    // Prefer oauth2 errors if any error schema contains Oauth2.*
    let mut has_oauth2 = false;
    for dt in &op.error_schemas {
        if let DataType::Object(name) = dt {
            if name.to_ascii_lowercase().starts_with("oauth2.") {
                has_oauth2 = true;
                break;
            }
        }
    }
    if has_oauth2 {
        "crate::bindings::oauth_2::errors::Error".to_string()
    } else {
        "crate::bindings::vapi::std::errors::Error".to_string()
    }
}

// Helper functions emitted once per file for value→string and param pushing
impl ProxyGenerator {
    fn emit_helpers_once(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.helpers_emitted {
            return Ok(());
        }
        self.helpers_emitted = true;
        // Nothing needed here since helpers are defined as free fns below.
        Ok(())
    }
}

// Helper functions have been moved to crate::core::helpers

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auto_model::model::{
        ApiModel, DataType, Interface, MediaType, Module, Operation, Parameter, ParameterLocation,
        PrimitiveType, RequestBody, Response,
    };
    use indexmap::IndexMap;
    use tempfile::TempDir;

    fn build_api_model_with_tag_ops() -> ApiModel {
        // Build module tree with interface Cis.Tagging.Tag
        let mut root = Module {
            name: "root".to_string(),
            data_structures: IndexMap::new(),
            enums: IndexMap::new(),
            interfaces: IndexMap::new(),
            submodules: IndexMap::new(),
        };
        let mut cis = Module {
            name: "cis".to_string(),
            data_structures: IndexMap::new(),
            enums: IndexMap::new(),
            interfaces: IndexMap::new(),
            submodules: IndexMap::new(),
        };
        let mut tagging = Module {
            name: "tagging".to_string(),
            data_structures: IndexMap::new(),
            enums: IndexMap::new(),
            interfaces: IndexMap::new(),
            submodules: IndexMap::new(),
        };
        tagging
            .interfaces
            .insert("Cis.Tagging.Tag".to_string(), "Tag".to_string());
        cis.submodules.insert("tagging".to_string(), tagging);
        root.submodules.insert("cis".to_string(), cis);

        // Build operations
        let mut operations = IndexMap::new();
        // GET /cis/tagging/tag/{tag}
        operations.insert(
            "Cis.Tagging.Tag_get".to_string(),
            Operation {
                name: "Cis.Tagging.Tag_get".to_string(),
                method: "GET".to_string(),
                path: "/cis/tagging/tag/{tag}".to_string(),
                parameters: {
                    let mut p = IndexMap::new();
                    p.insert(
                        "tag".to_string(),
                        Parameter {
                            name: "tag".to_string(),
                            location: ParameterLocation::Path,
                            data_type: DataType::Primitive(PrimitiveType::String),
                            description: "Tag ID".to_string(),
                        },
                    );
                    p
                },
                request_body: None,
                success_response: Some(Response {
                    status_code: 200,
                    description: "ok".to_string(),
                    content: DataType::Primitive(PrimitiveType::String),
                }),
                error_schemas: Default::default(),
            },
        );
        // POST /cis/tagging/tag
        operations.insert(
            "Cis.Tagging.Tag_create".to_string(),
            Operation {
                name: "Cis.Tagging.Tag_create".to_string(),
                method: "POST".to_string(),
                path: "/cis/tagging/tag".to_string(),
                parameters: IndexMap::new(),
                request_body: Some(RequestBody {
                    description: "create body".to_string(),
                    data_type: DataType::Primitive(PrimitiveType::String),
                    media_type: MediaType::Json,
                }),
                success_response: Some(Response {
                    status_code: 200,
                    description: "ok".to_string(),
                    content: DataType::Primitive(PrimitiveType::String),
                }),
                error_schemas: Default::default(),
            },
        );
        // PATCH /cis/tagging/tag/{tag}
        operations.insert(
            "Cis.Tagging.Tag_update".to_string(),
            Operation {
                name: "Cis.Tagging.Tag_update".to_string(),
                method: "PATCH".to_string(),
                path: "/cis/tagging/tag/{tag}".to_string(),
                parameters: {
                    let mut p = IndexMap::new();
                    p.insert(
                        "tag".to_string(),
                        Parameter {
                            name: "tag".to_string(),
                            location: ParameterLocation::Path,
                            data_type: DataType::Primitive(PrimitiveType::String),
                            description: "Tag ID".to_string(),
                        },
                    );
                    p
                },
                request_body: Some(RequestBody {
                    description: "update body".to_string(),
                    data_type: DataType::Primitive(PrimitiveType::String),
                    media_type: MediaType::Json,
                }),
                success_response: None, // void
                error_schemas: Default::default(),
            },
        );

        let mut interfaces = IndexMap::new();
        interfaces.insert(
            "Cis.Tagging.Tag".to_string(),
            Interface {
                name: "Cis.Tagging.Tag".to_string(),
                description: "Tag operations".to_string(),
                operations,
            },
        );

        ApiModel {
            structs: IndexMap::new(),
            enums: IndexMap::new(),
            interfaces,
            module_tree: root,
            decisions: Vec::new(),
            enum_recoveries: Vec::new(),
        }
    }

    #[test]
    fn generates_get_post_patch_methods() {
        let api_model = build_api_model_with_tag_ops();
        let temp = TempDir::new().unwrap();
        let module_path = temp.path().join("src/bindings/cis/tagging");
        std::fs::create_dir_all(&module_path).unwrap();
        let proxies_path = module_path.join("proxies_.rs");
        let file = std::fs::File::create(&proxies_path).unwrap();
        let mut proxy_generator = crate::generator::ProxyGenerator::new(file);
        proxy_generator
            .generate_interface(
                api_model.interfaces.get("Cis.Tagging.Tag").unwrap(),
                &api_model,
            )
            .unwrap();

        // Locate generated proxies file
        let content = std::fs::read_to_string(&proxies_path).expect("proxies file missing");

        // Check method names exist
        assert!(
            content.contains("pub async fn get(&self"),
            "missing get method"
        );
        assert!(
            content.contains("pub async fn create(&self"),
            "missing create method"
        );
        assert!(
            content.contains("pub async fn update(&self"),
            "missing update method"
        );

        // Check HTTP method mapping and client calls
        assert!(
            content.contains("HttpMethod::Get"),
            "missing GET http method"
        );
        assert!(
            content.contains("HttpMethod::Post"),
            "missing POST http method"
        );
        assert!(
            content.contains("HttpMethod::Patch"),
            "missing PATCH http method"
        );
        assert!(
            content.contains("request_json::<"),
            "missing request_json call"
        );
        assert!(
            content.contains("request_void::<"),
            "missing request_void call for void response"
        );
    }
}
