use std::sync::Arc;
use std::time::{Duration, Instant};

use super::super::types::structs;
use super::wire_log;
use log::{debug, trace, warn};
use vc_core::{
    Api, Connection, HttpError, Limits, Method, Request, Response, SessionKind, TransportError,
};

use crate::mo;
use crate::types::struct_enum::StructType;
use crate::types::structs::{ManagedObjectReference, ServiceContent};
use bytes::Bytes;
use std::future::Future;
use std::pin::Pin;

/// The releases that can be negotiated with a server, newest first. VI JSON begins with 8.0.1.0.
pub const COMPATIBLE_API_RELEASES: &[&str] = json_releases();

/// The default API version found in the OpenAPI specification
pub const API_RELEASE: &str = vc_core::RELEASES[0];

const fn json_releases() -> &'static [&'static str] {
    const FIRST: &[u8] = b"8.0.1.0";
    let mut end = 0;
    loop {
        // Fails the build if the list doesn't have it.
        let release = vc_core::RELEASES[end].as_bytes();
        end += 1;
        let mut same = 0;
        while same < FIRST.len() && same < release.len() && release[same] == FIRST[same] {
            same += 1;
        }
        if same == FIRST.len() && same == release.len() {
            return vc_core::RELEASES.split_at(end).0;
        }
    }
}

const SERVICE_INSTANCE_MOID: &str = "ServiceInstance";

/// New variants are not a breaking change.
#[derive(Debug, Clone, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// A typed vSphere API fault returned by the server.
    ///
    /// For SOAP transport this is produced *only* when the server's
    /// `<soapenv:Fault>` carries a typed element inside `<detail>`
    /// (e.g. `RequestCanceled`, `InvalidLogin`, `VAppPropertyFault`). For
    /// JSON transport this is produced when the error body deserializes as
    /// a `MethodFault`. Envelope-level SOAP errors that are *not* part of
    /// the vSphere type hierarchy are surfaced as [`Error::ParseError`].
    ///
    /// The fault is reference-counted, so tasks that share one error keep the
    /// original fault instead of copying the body. The payload is an [`Arc`],
    /// which is incompatible with `^0.6.1` callers that take a
    /// [`structs::MethodFault`] by value. Field access such as `fault.type_`
    /// is unchanged.
    #[error("MethodFault: {0:?}")]
    MethodFault(Arc<structs::MethodFault>),
    /// No usable HTTP answer.
    ///
    /// [`TransportError::kind`] tells what went wrong, and
    /// [`TransportError::may_have_been_sent`] whether the call may have run on the server. The
    /// error of the HTTP library is available through `source()` of the [`TransportError`].
    /// Its type can change in any release.
    #[error("Transport error: {0}")]
    Transport(#[source] TransportError),
    /// An HTTP error without a fault in it, such as the 503 page of a proxy.
    #[error("{0}")]
    Http(#[source] HttpError),
    /// The connection has no session for the VIM API. Add
    /// [`ClientBuilder::basic_authn`] to log in.
    #[error("The VIM API needs a login of its own")]
    LoginRequired,
    /// Rejected here. Nothing was sent.
    #[error("Invalid argument: {0}")]
    InvalidArgument(String),
    /// A parse error returned by the server.
    ///
    /// This is produced when the server's response is not valid XML or JSON.
    /// This is also produced when the server's response is a SOAP envelope fault.
    #[error("Parse error: {0}")]
    ParseError(String),
    /// The server didn't send a usable session ID after the login.
    #[error("Missing or Invalid session key")]
    MissingOrInvalidSessionKey,
    /// A reference has another type than the managed object: the actual and the expected one.
    #[error("Invalid object type {0} expected: {1}")]
    InvalidObjectType(String, String),
    /// The server accepts none of these releases.
    #[error("Cannot negotiate compatible API release. Attempted with: {0:?}")]
    CannotNegotiateAPIRelease(Vec<String>),
}

/// Convenience alias used in generated MO stubs for error construction.
pub type VimError = Error;

/// The result of a call to the server.
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// The session has ended, or there is none.
    #[must_use]
    pub fn is_not_authenticated(&self) -> bool {
        self.is_fault(StructType::NotAuthenticated)
    }

    /// Whether the server returned this fault or a subtype of it.
    pub(crate) fn is_fault(&self, base: StructType) -> bool {
        matches!(self, Error::MethodFault(fault) if fault_is(fault, base))
    }
}

/// Whether a fault is `base` or a subtype of it. Don't compare `type_` with `==`: that misses
/// subtypes, also those that a later API release adds.
pub(crate) fn fault_is(fault: &structs::MethodFault, base: StructType) -> bool {
    fault.type_.is_some_and(|actual| actual.child_of(base))
}

impl From<TransportError> for Error {
    fn from(err: TransportError) -> Self {
        Error::Transport(err)
    }
}

/// Of calls that `vc_core` makes itself, such as the logout.
impl From<vc_core::Error> for Error {
    fn from(err: vc_core::Error) -> Self {
        match err {
            vc_core::Error::Transport(err) => Error::Transport(err),
            vc_core::Error::Http(err) => {
                let body = String::from_utf8_lossy(err.body());
                let fault = json_fault(&body);
                #[cfg(feature = "xml")]
                let fault = fault.or_else(|| crate::xml::client::extract_soap_method_fault(&body));
                match fault {
                    Some(fault) => Error::MethodFault(Arc::new(fault)),
                    None => Error::Http(err),
                }
            }
            vc_core::Error::LoginRequired => Error::LoginRequired,
            vc_core::Error::Argument { name, reason, .. } => {
                Error::InvalidArgument(format!("{name}: {reason}"))
            }
            other => Error::InvalidArgument(other.to_string()),
        }
    }
}

/// Errors of other services are JSON objects too, but have no `_typeName`.
fn json_fault(body: &str) -> Option<structs::MethodFault> {
    if !body.contains("\"_typeName\"") {
        return None;
    }
    miniserde::json::from_str(body).ok()
}

/// The start of a text, for logs.
pub(crate) fn head(text: &str, mut max: usize) -> &str {
    if max >= text.len() {
        return text;
    }
    while !text.is_char_boundary(max) {
        max -= 1;
    }
    &text[..max]
}

/// Faults can be large, and answers have no limit.
pub(crate) fn limits(timeout: Option<Duration>) -> Limits {
    let mut limits = Limits::default();
    limits.timeout = timeout;
    limits.error_body = 1024 * 1024;
    limits.success_body = usize::MAX;
    limits
}

/// Returns `true` if `err` is a `RequestCanceled` SOAP fault (for example after
/// [`crate::mo::PropertyCollector::cancel_wait_for_updates`]).
#[must_use]
pub fn is_request_canceled_error(err: &Error) -> bool {
    err.is_fault(StructType::RequestCanceled)
}

#[cfg(test)]
mod is_request_canceled_tests {
    use super::{is_request_canceled_error, Error};
    use crate::types::struct_enum::StructType;
    use crate::types::structs::MethodFault;
    use std::sync::Arc;

    #[test]
    fn detects_request_canceled_fault() {
        let err = Error::MethodFault(Arc::new(MethodFault {
            fault_cause: None,
            fault_message: None,
            type_: Some(StructType::RequestCanceled),
            extra_fields_: Default::default(),
        }));
        assert!(is_request_canceled_error(&err));
        let cloned = err.clone();
        match (err, cloned) {
            (Error::MethodFault(original), Error::MethodFault(shared)) => {
                assert!(Arc::ptr_eq(&original, &shared));
            }
            _ => panic!("expected MethodFault"),
        }
    }

    #[test]
    fn a_subtype_counts_as_its_base() {
        let error = |type_| {
            Error::MethodFault(Arc::new(MethodFault {
                fault_cause: None,
                fault_message: None,
                type_,
                extra_fields_: Default::default(),
            }))
        };
        let expired = error(Some(StructType::PasswordExpired));
        assert!(expired.is_fault(StructType::PasswordExpired));
        assert!(expired.is_fault(StructType::InvalidLogin));
        assert!(!expired.is_fault(StructType::NoPermission));

        // The other direction doesn't hold, and siblings differ.
        assert!(error(Some(StructType::NotAuthenticated)).is_not_authenticated());
        assert!(!error(Some(StructType::NoPermission)).is_not_authenticated());
        assert!(!error(Some(StructType::InvalidSession)).is_not_authenticated());
        assert!(!error(None).is_not_authenticated());
    }

    #[test]
    fn rejects_non_fault_errors() {
        assert!(!is_request_canceled_error(&Error::ParseError("x".into())));
    }
}

/// A boxed future used by the object-safe `VimClient` trait.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Transport protocol used by a `VimClient` instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    /// VI JSON.
    Json,
    /// SOAP/XML.
    #[cfg(feature = "xml")]
    Soap,
}

/// Wire representation of a managed-object property value before it is narrowed to a concrete type.
///
/// JSON transport returns raw bytes from the VI JSON API. SOAP transport returns the value already
/// parsed as [`crate::types::vim_any::VimAny`] from `RetrievePropertiesEx` (no re-serialization).
#[derive(Debug)]
pub enum PropertyValue {
    /// The JSON text of the value.
    Json(Bytes),
    #[cfg(feature = "xml")]
    Parsed(crate::types::vim_any::VimAny),
}

/// Narrow a [`PropertyValue`] to `T`: JSON deserializes once; SOAP downcasts the in-memory `VimAny`.
pub fn extract_property<T: miniserde::Deserialize + 'static>(pv: PropertyValue) -> Result<T> {
    match pv {
        PropertyValue::Json(bytes) => {
            let text = std::str::from_utf8(&bytes).map_err(|e| Error::ParseError(e.to_string()))?;
            miniserde::json::from_str(text).map_err(|_| {
                Error::ParseError(format!(
                    "JSON property decode failed for {}",
                    std::any::type_name::<T>()
                ))
            })
        }
        #[cfg(feature = "xml")]
        PropertyValue::Parsed(any) => any.into_any().downcast::<T>().map(|b| *b).map_err(|_| {
            Error::ParseError(format!(
                "SOAP property type mismatch for {}",
                std::any::type_name::<T>()
            ))
        }),
    }
}

/// Object-safe client abstraction for generated managed-object stubs (`crate::mo::*`).
///
/// The trait exposes high-level operations that are transport-agnostic.
/// Generated MO proxies use [`extract_property`] for GET properties and the free [`unmarshal`] /
/// [`unmarshal_array`] functions for POST method bodies, keyed on [`Self::transport`].
pub trait VimClient: Send + Sync {
    /// Access vSphere `ServiceContent` (root managed object references).
    fn service_content(&self) -> &ServiceContent;

    /// The transport protocol this client uses.
    fn transport(&self) -> Transport;

    /// API version string (negotiated release for JSON, about.api_version for SOAP).
    fn api_release(&self) -> String;

    /// Invoke a method and return the response body bytes.
    fn invoke<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        method_name: &'a str,
        params: Option<&'a (dyn miniserde::Serialize + Send + Sync)>,
    ) -> BoxFuture<'a, Result<Bytes>>;

    /// Invoke a method that may return an empty body (`None`).
    fn invoke_optional<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        method_name: &'a str,
        params: Option<&'a (dyn miniserde::Serialize + Send + Sync)>,
    ) -> BoxFuture<'a, Result<Option<Bytes>>>;

    /// Invoke a void method (no response body expected).
    fn invoke_void<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        method_name: &'a str,
        params: Option<&'a (dyn miniserde::Serialize + Send + Sync)>,
    ) -> BoxFuture<'a, Result<()>>;

    /// Fetch a single property by name (or `None` if empty).
    ///
    /// Managed-object stubs call [`extract_property`] on the result. Application code typically uses
    /// [`Client::fetch_property`] on the public facade instead.
    fn fetch_property_raw<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        property: &'a str,
    ) -> BoxFuture<'a, Result<Option<PropertyValue>>>;

    /// The same client, with a time limit for each request, or `None` if it can't have one.
    ///
    /// The [hub](crate::core::hub) uses this, so that a connection that goes silent doesn't hang
    /// it. The default is `None`.
    fn with_timeout(&self, timeout: Duration) -> Option<VimClientHandle> {
        let _ = timeout;
        None
    }

    /// End the vSphere session if one is active.
    ///
    /// Non-consuming and **idempotent**: other clones of the handle may still exist. A second
    /// `close` is `Ok` and does not send another Logout. Prefer this over destructor logout.
    ///
    /// This logs out all clients of the same [`Connection`], also those for the Automation API.
    ///
    /// When the last user of the connection is dropped and `close` was never called, the
    /// destructor logs out. With reqwest that needs a **multi-thread** Tokio runtime. On a
    /// `current_thread` runtime it only emits a warning.
    ///
    /// Built-in JSON and SOAP clients override this. The default is a no-op so mocks compile
    /// without a `close` method.
    fn close(&self) -> BoxFuture<'_, Result<()>> {
        Box::pin(async { Ok(()) })
    }
}

/// Deserialize response bytes according to the transport format.
///
/// This is a free function (not a trait method) so that it can be generic on `T`
/// without breaking object-safety of `VimClient`.
#[cfg(not(feature = "xml"))]
pub fn unmarshal<T: miniserde::Deserialize>(transport: Transport, bytes: &[u8]) -> Result<T> {
    let text = std::str::from_utf8(bytes).map_err(|e| Error::ParseError(e.to_string()))?;
    match transport {
        Transport::Json => miniserde::json::from_str(text).map_err(|_| {
            Error::ParseError(format!(
                "JSON deserialization failed for {}",
                std::any::type_name::<T>()
            ))
        }),
    }
}

/// Deserialize response bytes according to the transport format.
///
/// With the `xml` feature, SOAP/XML unmarshalling requires [`crate::types::data_type_aware::DataTypeAware`]
/// at the root type (same contract as [`crate::xml::de::from_xml`]).
#[cfg(feature = "xml")]
pub fn unmarshal<T>(transport: Transport, bytes: &[u8]) -> Result<T>
where
    T: miniserde::Deserialize + crate::types::data_type_aware::DataTypeAware,
{
    let text = std::str::from_utf8(bytes).map_err(|e| Error::ParseError(e.to_string()))?;
    match transport {
        Transport::Json => miniserde::json::from_str(text).map_err(|_| {
            Error::ParseError(format!(
                "JSON deserialization failed for {}",
                std::any::type_name::<T>()
            ))
        }),
        Transport::Soap => crate::xml::soap::vim_response_internal(text)
            .or_else(|_| crate::xml::de::from_xml_internal(text))
            .map_err(|_| {
                Error::ParseError(format!(
                    "XML deserialization failed for {}",
                    std::any::type_name::<T>()
                ))
            }),
    }
}

/// Deserialize results encoded as a **list of sibling** `<returnval>` elements per item (SOAP) or
/// the equivalent JSON array (JSON).
///
/// vSphere uses this shape for paginated reads such as *ReadNextEvents*, *ReadPreviousEvents*,
/// *QueryEvents*, *ReadNextTasks*, *ReadPreviousTasks*, and *ReadNextTasksByViewSpec*. For those
/// APIs, do **not** use [`unmarshal`] with `Vec<…>` on SOAP: [`unmarshal`] only drives the first
/// `<returnval>` via `crate::xml::soap::vim_response`.
#[cfg(not(feature = "xml"))]
pub fn unmarshal_array<U: miniserde::Deserialize>(
    transport: Transport,
    bytes: &[u8],
) -> Result<Vec<U>> {
    let text = std::str::from_utf8(bytes).map_err(|e| Error::ParseError(e.to_string()))?;
    match transport {
        Transport::Json => miniserde::json::from_str(text).map_err(|_| {
            Error::ParseError(format!(
                "JSON deserialization failed for Vec<{}>",
                std::any::type_name::<U>()
            ))
        }),
    }
}

#[cfg(feature = "xml")]
pub fn unmarshal_array<U>(transport: Transport, bytes: &[u8]) -> Result<Vec<U>>
where
    U: miniserde::Deserialize + crate::types::data_type_aware::DataTypeAware,
{
    let text = std::str::from_utf8(bytes).map_err(|e| Error::ParseError(e.to_string()))?;
    match transport {
        Transport::Json => miniserde::json::from_str(text).map_err(|_| {
            Error::ParseError(format!(
                "JSON deserialization failed for Vec<{}>",
                std::any::type_name::<U>()
            ))
        }),
        Transport::Soap => crate::xml::soap::vim_response_list_internal(text).map_err(|_| {
            Error::ParseError(format!(
                "XML deserialization failed for Vec<{}>",
                std::any::type_name::<U>()
            ))
        }),
    }
}

/// Convenience handle type used by generated bindings.
pub type VimClientHandle = Arc<dyn VimClient>;

/// Transport selection for [`ClientBuilder::build`].
///
/// Requires the `xml` feature for `Soap` and `Auto` variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TransportMode {
    /// Use the VI JSON API (vCenter only). This is the default.
    #[default]
    Json,
    /// Use SOAP/XML transport (works on both ESXi and vCenter).
    #[cfg(feature = "xml")]
    Soap,
    /// Auto-detect: try the Hello System API (JSON). If it fails, fall back to SOAP.
    ///
    /// On a connection where JSON has worked before, a failure is returned instead.
    #[cfg(feature = "xml")]
    Auto,
}

/// Explicit wire capture mode for VI JSON / SOAP traffic.
///
/// Emits on log targets `vim_rs::wire::json` and `vim_rs::wire::soap`. Summary metadata uses
/// [`log::Level::Debug`]; full request/response bodies use [`log::Level::Trace`] when
/// [`WireLoggingMode::Detailed`] applies and the managed object type is not denylisted.
///
/// **Denylist:** traffic for managed object type `SessionManager` (login, logout, session APIs)
/// never logs bodies, even in detailed mode; emitted lines use summary-style fields and may include
/// `body_logging=denylisted`.
///
/// When any wire mode other than [`WireLoggingMode::Off`] is active, legacy transport `trace!` lines
/// that duplicate full request/response dumps are suppressed for those paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WireLoggingMode {
    /// Default: no dedicated wire log lines; existing library `debug!` / `trace!` behavior unchanged.
    #[default]
    Off,
    /// Request/response metadata only (sizes, paths, status, duration) at [`log::Level::Debug`].
    Summary,
    /// Adds full bodies at [`log::Level::Trace`] where allowed (`SessionManager` remains summary-only).
    Detailed,
}

impl WireLoggingMode {
    /// `true` when dedicated wire logs may be emitted (Summary or Detailed).
    pub const fn is_enabled(self) -> bool {
        !matches!(self, Self::Off)
    }
    /// `true` when full bodies may be logged at [`log::Level::Trace`] (subject to denylist).
    pub const fn is_detailed(self) -> bool {
        matches!(self, Self::Detailed)
    }
}

/// Where the HTTP stack comes from. The last setting wins.
type HttpSetting =
    Box<dyn FnOnce(vc_core::ConnectionBuilder) -> vc_core::ConnectionBuilder + Send + Sync>;

/// Creates a [`Client`]: with [`new`](Self::new) on a connection of its own, or with
/// [`from_connection`](Self::from_connection) on one that other clients use too.
pub struct ClientBuilder {
    base: Base,
    http: Option<HttpSetting>,
    /// A setting that a given connection already has.
    misplaced: Option<&'static str>,
    compatible_api_releases: Option<Vec<String>>,
    api_release: Option<String>,
    credentials: Option<(String, String)>,
    transport_mode: TransportMode,
    wire_logging: WireLoggingMode,
}

enum Base {
    New(vc_core::ConnectionBuilder),
    Existing { conn: Connection, is_new: bool },
}

impl ClientBuilder {
    /// Create a client builder for the server with this FQDN or IP address. A port is allowed:
    /// `vc.example.com:8443`.
    ///
    /// With the feature `default-client` (default), [`Self::build`] creates the HTTP client.
    /// Without it, set one with `http_client` or [`Self::http_transport`].
    pub fn new(server_address: &str) -> Self {
        Self::on(Base::New(Connection::builder(server_address)))
    }

    /// Create a client on a connection that already exists, for example after a login to the
    /// Automation API.
    ///
    /// From vCenter 8.0 U3 the client uses the connection's session. Older servers need a
    /// second one: set [`Self::basic_authn`], which logs in only if needed. Without it
    /// [`Self::build`] fails with [`Error::LoginRequired`] there.
    ///
    /// HTTP client, TLS, [`Self::app_details`] and [`Self::locale`] belong to the connection.
    /// Setting them here fails with [`Error::InvalidArgument`].
    pub fn from_connection(connection: &Connection) -> Self {
        Self::on(Base::Existing {
            conn: connection.clone(),
            is_new: false,
        })
    }

    /// For the blocking builder, which creates the connection itself.
    #[cfg(feature = "blocking")]
    pub(crate) fn on_connection(mut self, conn: &Connection, is_new: bool) -> Self {
        let conn = conn.clone();
        self.base = Base::Existing { conn, is_new };
        self
    }

    fn on(base: Base) -> Self {
        Self {
            base,
            http: None,
            misplaced: None,
            compatible_api_releases: None,
            api_release: None,
            credentials: None,
            transport_mode: TransportMode::default(),
            wire_logging: WireLoggingMode::default(),
        }
    }

    /// Changes a setting of the connection.
    fn connection(
        mut self,
        name: &'static str,
        set: impl FnOnce(vc_core::ConnectionBuilder) -> vc_core::ConnectionBuilder,
    ) -> Self {
        match self.base {
            Base::New(builder) => self.base = Base::New(set(builder)),
            Base::Existing { .. } => self.misplaced = Some(name),
        }
        self
    }

    fn http(mut self, name: &'static str, http: HttpSetting) -> Self {
        self.http = Some(http);
        self.connection(name, |builder| builder)
    }

    /// Use your own `reqwest::Client`, with its TLS and proxy settings.
    ///
    /// Replaces an earlier `insecure` or [`Self::http_transport`]. SOAP doesn't need a cookie
    /// store.
    #[cfg(feature = "reqwest")]
    pub fn http_client(self, http_client: reqwest::Client) -> Self {
        let transport = vc_core::ReqwestTransport::from_client(http_client);
        self.http("http_client", Box::new(|b| b.transport(transport)))
    }

    /// Use another HTTP stack. Replaces an earlier `http_client` or `insecure`.
    pub fn http_transport(self, transport: impl vc_core::Transport) -> Self {
        self.http("http_transport", Box::new(|b| b.transport(transport)))
    }

    /// Allow invalid TLS certificates and hostnames on an auto-created client.
    ///
    /// Replaces an earlier [`Self::http_client`] or [`Self::http_transport`].
    #[cfg(feature = "default-client")]
    pub fn insecure(self, insecure: bool) -> Self {
        if insecure {
            warn!("!!! WARNING !!! Insecure mode enabled. TLS certificate and hostname verification is disabled. !!! WARNING !!!");
        }
        self.http("insecure", Box::new(move |b| b.insecure(insecure)))
    }

    /// Opt-in transport logging on dedicated log targets (`vim_rs::wire::json`, `vim_rs::wire::soap`).
    ///
    /// Defaults to [`WireLoggingMode::Off`]. Summary records use [`log::Level::Debug`]; full bodies in
    /// [`WireLoggingMode::Detailed`] use [`log::Level::Trace`] except for `SessionManager` traffic,
    /// which stays summary-only. Prefer filtering by target (e.g. `RUST_LOG=vim_rs::wire::json=debug`)
    /// instead of raising global trace for the entire crate.
    pub fn wire_logging(mut self, mode: WireLoggingMode) -> Self {
        self.wire_logging = mode;
        self
    }

    /// Set the transport mode. Requires the `xml` feature for `Soap` and `Auto`.
    pub fn transport(mut self, mode: TransportMode) -> Self {
        self.transport_mode = mode;
        self
    }

    /// Set the compatible API releases. The default is set from the openapi spec. If `api_release`
    /// is not explicitly set then this value or `COMPATIBLE_API_RELEASES` will be used to call the
    /// vCenter [Hello System](https://developer.broadcom.com/xapis/vsphere-automation-api/latest/vcenter/api/vcenter/system__action=hello/post/index)
    /// API to negotiate an API release.
    /// * `compatible_api_releases` - List of compatible API releases
    pub fn compatible_api_releases(mut self, releases: Vec<&str>) -> Self {
        self.compatible_api_releases = Some(releases.iter().map(|s| s.to_string()).collect());
        self
    }

    /// Set the vCenter API release version. The default value from the OpenAPI spec can be used
    /// by setting here the `API_RELEASE` constant. If this is set then the Hello System API will
    /// not be called to negotiate the API release.
    /// * `api_release` - API release version
    pub fn api_release(mut self, api_release: &str) -> Self {
        self.api_release = Some(api_release.to_string());
        self
    }

    /// Set app name and version. This will be used to compose the User-Agent header. User Agent
    /// value is seen in the vSphere UI under Monitoring for the vCenter system for troubleshooting.
    /// The easiest is to use cargo environment variables during build time.
    /// ```rust
    /// const APP_NAME: &str = env!("CARGO_PKG_NAME");
    /// const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
    /// ```
    /// * `app_name` - Name of the application
    /// * `app_version` - Version of the application
    pub fn app_details(self, app_name: &str, app_version: &str) -> Self {
        self.connection("app_details", |b| b.app_details(app_name, app_version))
    }

    /// Set the username and password for basic login.
    /// * `user_name` - Username for login
    /// * `password` - Password for login
    pub fn basic_authn(mut self, user_name: &str, password: &str) -> Self {
        self.credentials = Some((user_name.to_string(), password.to_string()));
        self
    }

    /// Set the language of the server's messages: `de`, `de_DE` or `de-DE`. The default is
    /// `en_US`. A locale that the server doesn't accept fails the login with `InvalidLocale`.
    pub fn locale(self, locale: &str) -> Self {
        self.connection("locale", |b| b.locale(locale))
    }

    /// Build a connected [`Client`] facade for the configured [`TransportMode`].
    ///
    /// - **Json** (default): VI JSON API via Hello System negotiation (unless `api_release` is set).
    /// - **Soap** (`xml` feature): SOAP/XML to `/sdk`.
    /// - **Auto** (`xml` feature): Hello System first; falls back to SOAP if unavailable.
    pub async fn build(self) -> Result<Arc<Client>> {
        if let Some(name) = self.misplaced {
            return Err(Error::InvalidArgument(format!(
                "{name}: set it on the connection instead"
            )));
        }
        let (conn, is_new) = match self.base {
            Base::New(builder) => {
                let builder = match self.http {
                    Some(set) => set(builder),
                    None => builder,
                };
                (builder.build()?, true)
            }
            Base::Existing { conn, is_new } => (conn, is_new),
        };
        let setup = Setup {
            conn,
            is_new,
            credentials: self.credentials,
            wire: self.wire_logging,
        };
        let releases = self.compatible_api_releases.unwrap_or_else(|| {
            let releases = COMPATIBLE_API_RELEASES.iter();
            releases.map(|s| s.to_string()).collect()
        });
        let inner = match self.transport_mode {
            TransportMode::Json => {
                let release = match self.api_release {
                    Some(release) => release,
                    None => setup.negotiate("negotiate", releases).await?,
                };
                setup.json(release).await?
            }
            #[cfg(feature = "xml")]
            TransportMode::Soap => setup.soap(self.api_release).await?,
            #[cfg(feature = "xml")]
            TransportMode::Auto => match setup.negotiate("probe", releases).await {
                Ok(release) => {
                    debug!("Auto mode: Hello API succeeded, using JSON transport");
                    setup.json(self.api_release.unwrap_or(release)).await?
                }
                // SOAP would take the session away from the JSON clients of this connection.
                Err(err) if setup.conn.__speaks_json() => return Err(err),
                Err(err) => {
                    debug!("Auto mode: Hello API unavailable, falling back to SOAP: {err}");
                    setup.soap(self.api_release).await?
                }
            },
        };
        Ok(Arc::new(Client {
            inner,
            connection: setup.conn,
        }))
    }
}

/// What the client is built from.
struct Setup {
    conn: Connection,
    /// Created for this client, so it has no session yet.
    is_new: bool,
    credentials: Option<(String, String)>,
    wire: WireLoggingMode,
}

impl Setup {
    /// Asks the server for a release that both sides know. `kind` is for the wire log.
    async fn negotiate(&self, kind: &str, releases: Vec<String>) -> Result<String> {
        let wire = self.wire;
        let mode = wire_log::wire_mode_label(wire, "");
        let path = format!("{}/api/vcenter/system?action=hello", self.conn.__origin());
        let log = |phase: &str, detailed: bool, rest: String| {
            if wire.is_enabled() {
                let msg =
                    format!("wire=json mode={mode} phase={phase} kind={kind} path={path} {rest}");
                wire_log::log_json_line(wire, "", detailed, &msg);
            }
        };
        let body = miniserde::json::to_string(&HelloSpec {
            api_releases: &releases,
        });
        log("request", false, format!("body_bytes={}", body.len()));
        let started = Instant::now();
        let response = match self.conn.__hello(body).await {
            Ok(response) => response,
            Err(err) => {
                let took = started.elapsed().as_millis();
                let rest = format!("error=transport body_bytes=0 duration_ms={took} detail={err}");
                log("response", false, rest);
                return Err(err.into());
            }
        };
        let body = String::from_utf8_lossy(response.body());
        let mut rest = format!(
            "status={} body_bytes={} duration_ms={}",
            response.status(),
            body.len(),
            started.elapsed().as_millis()
        );
        if wire.is_detailed() {
            rest.push_str(&format!(" body={body}"));
        }
        log("response", wire.is_detailed(), rest);
        if !response.is_success() {
            return Err(Error::Http(HttpError::from(&response)));
        }
        let result: HelloResult = miniserde::json::from_str(&body)
            .map_err(|_| Error::ParseError("Failed to parse HelloResult".to_string()))?;
        // An empty release means that there is none in common.
        if result.api_release.is_empty() {
            return Err(Error::CannotNegotiateAPIRelease(releases));
        }
        debug!("Negotiated API release: {}", result.api_release);
        Ok(result.api_release)
    }

    async fn json(&self, release: String) -> Result<Arc<dyn VimClient>> {
        let bootstrap = Arc::new(JsonClient::new(&self.conn, &release, None, self.wire));
        let service_instance = mo::ServiceInstance::new(bootstrap, SERVICE_INSTANCE_MOID);
        let content = service_instance.content().await?;
        debug!(
            "ServiceInstance content obtained from: {}",
            content.about.full_name
        );
        trace!("ServiceInstance content: {:?}", content);
        self.conn.__note_release(&release);

        let sm = content.session_manager.clone();
        let json = JsonClient::new(&self.conn, &release, Some(content), self.wire);
        if !self.needs_session(SessionKind::Header).await? {
            return Ok(Arc::new(json));
        }
        self.conn.__start_session(Api::Vim, SessionKind::Header)?;
        let logout = sm.map(|sm| {
            let path = json_method_path("", "SessionManager", &sm.value, "Logout");
            let request = json.request(Method::Post, &path, None);
            (sm.value, request)
        });
        let json: Arc<dyn VimClient> = Arc::new(json);
        if let Some((sm_id, request)) = logout {
            let place = format!("path={}{}", self.conn.__origin(), request.target);
            self.login(&json, &sm_id).await?;
            let observer =
                wire_log::logout_observer(self.wire, wire_log::TARGET_JSON, &sm_id, place);
            self.conn.__set_logout(Api::Vim, request, observer);
        }
        Ok(json)
    }

    #[cfg(feature = "xml")]
    async fn soap(&self, release: Option<String>) -> Result<Arc<dyn VimClient>> {
        // First, because the server can hand out a cookie before the login.
        let needs_session = self.needs_session(SessionKind::SoapCookie).await?;
        if needs_session {
            self.conn
                .__start_session(Api::Vim, SessionKind::SoapCookie)?;
        }
        let result = self.soap_session(release, needs_session).await;
        if result.is_err() && needs_session {
            // Without the login its cookie is no session.
            let _ = self.conn.__start_session(Api::Vim, SessionKind::SoapCookie);
        }
        result
    }

    #[cfg(feature = "xml")]
    async fn soap_session(
        &self,
        release: Option<String>,
        needs_session: bool,
    ) -> Result<Arc<dyn VimClient>> {
        let release = release.unwrap_or_else(|| API_RELEASE.to_string());
        let mut soap = crate::xml::client::SoapClient::new(&self.conn, &release, self.wire);
        soap.bootstrap().await?;
        let sm = soap.service_content().session_manager.clone();
        let logout = sm.map(|sm| (soap.logout_request(&sm.value), sm.value));
        let soap: Arc<dyn VimClient> = Arc::new(soap);
        if let (true, Some((request, sm_id))) = (needs_session, logout) {
            let place = format!("endpoint={}{}", self.conn.__origin(), request.target);
            self.login(&soap, &sm_id).await?;
            let observer =
                wire_log::logout_observer(self.wire, wire_log::TARGET_SOAP, &sm_id, place);
            self.conn.__set_logout(Api::Vim, request, observer);
        }
        Ok(soap)
    }

    /// `false` if the connection already has a session for this client.
    async fn needs_session(&self, kind: SessionKind) -> Result<bool> {
        if self.is_new {
            return Ok(true);
        }
        match self.conn.__attach(Api::Vim, kind).await {
            Ok(()) => Ok(false),
            Err(vc_core::Error::LoginRequired) if self.credentials.is_some() => Ok(true),
            Err(err) => Err(err.into()),
        }
    }

    /// Without credentials the client stays logged out, and the application can log in itself.
    async fn login(&self, client: &Arc<dyn VimClient>, sm_id: &str) -> Result<()> {
        let Some((user, password)) = &self.credentials else {
            return Ok(());
        };
        let sm = mo::SessionManager::new(client.clone(), sm_id);
        let (locale, explicit) = self.conn.__locale();
        let session = match sm.login(user, password, Some(locale)).await {
            // Our default must never prevent a login.
            Err(err) if !explicit && err.is_fault(StructType::InvalidLocale) => {
                sm.login(user, password, None).await?
            }
            other => other?,
        };
        debug!("Session created for: {:?}", session.user_name);
        Ok(())
    }
}

/// Handle to the VIM API of one server. Create it with [`ClientBuilder`], or with
/// [`Client::from_connection`] on a connection that you already have.
///
/// Call [`Client::close`] to end the session. If `close` is never called, dropping the last
/// user of the connection still logs out. With reqwest that needs a **multi-thread** Tokio
/// runtime. On `current_thread` that path warns and does not log out.
pub struct Client {
    inner: Arc<dyn VimClient>,
    connection: Connection,
}

impl Client {
    /// Uses the session of this connection, for example of a login to the Automation API.
    ///
    /// Fails with [`Error::LoginRequired`] if the server doesn't share sessions between the two
    /// APIs, which vCenter does from 8.0 U3. [`ClientBuilder::from_connection`] can log in then.
    pub async fn from_connection(connection: &Connection) -> Result<Arc<Self>> {
        ClientBuilder::from_connection(connection).build().await
    }

    /// The connection, to attach a client for the Automation API. While you keep it, dropping
    /// this client doesn't log out.
    pub fn connection(&self) -> Connection {
        self.connection.clone()
    }

    /// Get the VIM service instance content. This is the main part of the VI JSON API that contains
    /// the core virtualization objects and services. There are additional storage APIs under VSAN,
    /// PBM, VSLM and SMS. There is also ESX Agent Manager API for managing agent virtual machines.
    pub fn service_content(&self) -> &ServiceContent {
        self.inner.service_content()
    }

    /// Get the currently used API release. This may be lower than `API_RELEASE` and should be used
    /// to downgrade client expectations. For example if client is using library 8.0.3.0 with
    /// vCenter 8.0.1.0 the negotiated release will be 8.0.1.0 and the client should not call APIs
    /// or set parameters that are only available in 8.0.3.0.
    pub fn api_release(&self) -> String {
        self.inner.api_release()
    }

    /// Fetch a managed object property by name into the requested type.
    ///
    /// Works for both JSON and SOAP transports via [`extract_property`].
    pub async fn fetch_property<T>(&self, obj: ManagedObjectReference, property: &str) -> Result<T>
    where
        T: miniserde::Deserialize + 'static,
    {
        let type_name: &str = obj.r#type.as_str();
        let id = &obj.value;
        let pv_opt = self
            .inner
            .fetch_property_raw("", type_name, id, property)
            .await?;
        let pv =
            pv_opt.ok_or_else(|| Error::ParseError(format!("property {property} was empty")))?;
        extract_property(pv)
    }

    /// End the vSphere session, for all clients of the same connection. Non-consuming and
    /// idempotent; see [`VimClient::close`].
    pub async fn close(&self) -> Result<()> {
        self.inner.close().await
    }
}

impl VimClient for Client {
    fn service_content(&self) -> &ServiceContent {
        self.inner.service_content()
    }

    fn with_timeout(&self, timeout: Duration) -> Option<VimClientHandle> {
        self.inner.with_timeout(timeout)
    }

    fn transport(&self) -> Transport {
        self.inner.transport()
    }

    fn api_release(&self) -> String {
        self.inner.api_release()
    }

    fn invoke<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        method_name: &'a str,
        params: Option<&'a (dyn miniserde::Serialize + Send + Sync)>,
    ) -> BoxFuture<'a, Result<Bytes>> {
        self.inner.invoke(svc, mo_type, mo_id, method_name, params)
    }

    fn invoke_optional<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        method_name: &'a str,
        params: Option<&'a (dyn miniserde::Serialize + Send + Sync)>,
    ) -> BoxFuture<'a, Result<Option<Bytes>>> {
        self.inner
            .invoke_optional(svc, mo_type, mo_id, method_name, params)
    }

    fn invoke_void<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        method_name: &'a str,
        params: Option<&'a (dyn miniserde::Serialize + Send + Sync)>,
    ) -> BoxFuture<'a, Result<()>> {
        self.inner
            .invoke_void(svc, mo_type, mo_id, method_name, params)
    }

    fn fetch_property_raw<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        property: &'a str,
    ) -> BoxFuture<'a, Result<Option<PropertyValue>>> {
        self.inner.fetch_property_raw(svc, mo_type, mo_id, property)
    }

    fn close(&self) -> BoxFuture<'_, Result<()>> {
        self.inner.close()
    }
}

pub(crate) struct JsonWireCtx<'a> {
    pub svc: &'a str,
    pub mo_type: &'a str,
    pub mo_id: &'a str,
    pub name: &'a str,
    pub path: &'a str,
    pub is_property_get: bool,
}

fn json_method_path(svc: &str, mo_type: &str, mo_id: &str, method_name: &str) -> String {
    if svc.is_empty() {
        format!("/{mo_type}/{mo_id}/{method_name}")
    } else {
        format!("/{svc}/{mo_type}/{mo_id}/{method_name}")
    }
}

/// VI JSON API implementation (`/sdk/vim25/{release}`). Crate-private; users hold [`Client`].
/// The session belongs to the connection.
#[derive(Clone)]
pub(crate) struct JsonClient {
    connection: Connection,
    api_release: String,
    service_content: Option<Arc<ServiceContent>>,
    wire_logging: WireLoggingMode,
    timeout: Option<Duration>,
}

impl JsonClient {
    fn new(
        connection: &Connection,
        api_release: &str,
        service_content: Option<ServiceContent>,
        wire_logging: WireLoggingMode,
    ) -> Self {
        Self {
            connection: connection.clone(),
            api_release: api_release.to_string(),
            service_content: service_content.map(Arc::new),
            wire_logging,
            timeout: None,
        }
    }

    fn request(&self, method: Method, path: &str, json: Option<String>) -> Request {
        let mut headers = Vec::new();
        if json.is_some() {
            headers.push(("content-type", "application/json".to_string()));
        }
        Request {
            method,
            target: format!("/sdk/vim25/{}{path}", self.api_release),
            headers,
            body: json.map(String::into_bytes),
        }
    }

    async fn post(
        &self,
        svc: &str,
        mo_type: &str,
        mo_id: &str,
        method_name: &str,
        params: Option<&(dyn miniserde::Serialize + Send + Sync)>,
    ) -> Result<Vec<u8>> {
        let path = json_method_path(svc, mo_type, mo_id, method_name);
        debug!("POST request: {path}");
        let ctx = JsonWireCtx {
            svc,
            mo_type,
            mo_id,
            name: method_name,
            path: &path,
            is_property_get: false,
        };
        let json = params.map(miniserde::json::to_string);
        self.exchange(Method::Post, ctx, json).await
    }

    /// Sends one request and returns the body of a successful answer.
    async fn exchange(
        &self,
        method: Method,
        c: JsonWireCtx<'_>,
        json: Option<String>,
    ) -> Result<Vec<u8>> {
        let wire = self.wire_logging;
        self.log_body(
            &c,
            "request",
            String::new(),
            json.as_deref().unwrap_or(""),
            "",
        );
        let started = Instant::now();
        let request = self.request(method, c.path, json);
        let limits = limits(self.timeout);
        let sent = self.connection.__send(Api::Vim, request, limits).await;
        let (response, used) = match sent {
            Ok(answer) => answer,
            Err(err) => {
                wire_log::log_json_transport_failure(
                    wire,
                    c.svc,
                    c.mo_type,
                    c.mo_id,
                    c.name,
                    c.path,
                    c.is_property_get,
                    started.elapsed(),
                    &err,
                );
                return Err(err.into());
            }
        };
        if !response.is_success() {
            let body = String::from_utf8_lossy(response.body());
            warn!("HTTP error: {}", response.status());
            wire_log::log_json_http_error(
                wire,
                c.svc,
                c.mo_type,
                c.mo_id,
                c.name,
                c.path,
                c.is_property_get,
                response.status(),
                &body,
                started.elapsed(),
            );
            let err = match json_fault(&body) {
                Some(fault) => Error::MethodFault(Arc::new(fault)),
                None => Error::Http(HttpError::from(&response)),
            };
            if err.is_not_authenticated() {
                self.connection.__reject(&used);
            }
            return Err(err);
        }
        self.log_response(&c, response, started)
    }

    fn log_response(
        &self,
        c: &JsonWireCtx<'_>,
        response: Response,
        started: Instant,
    ) -> Result<Vec<u8>> {
        let status = format!(" status={}", response.status());
        let took = format!(" duration_ms={}", started.elapsed().as_millis());
        let body = response.into_body();
        if self.wire_logging.is_enabled() || log::log_enabled!(log::Level::Trace) {
            let text = wire_log::sanitize_utf8(&body);
            self.log_body(c, "response", status, &text, &took);
        }
        Ok(body)
    }

    fn log_body(&self, c: &JsonWireCtx<'_>, phase: &str, status: String, body: &str, took: &str) {
        let wire = self.wire_logging;
        if !wire.is_enabled() {
            // Bodies of SessionManager contain passwords and session keys.
            if !body.is_empty() && c.mo_type != "SessionManager" {
                trace!(
                    "JSON {phase} {}/{}: {}",
                    c.mo_type,
                    c.name,
                    head(body, 2000)
                );
            }
            return;
        }
        let bodies = !body.is_empty() && wire_log::bodies_allowed(wire, c.mo_type);
        let mut msg = format!(
            "wire=json mode={} phase={phase} svc=\"{}\" mo={} id={} {}={} path={}{status} body_bytes={}{took}",
            wire_log::wire_mode_label(wire, c.mo_type),
            c.svc,
            c.mo_type,
            c.mo_id,
            if c.is_property_get { "property" } else { "method" },
            c.name,
            c.path,
            body.len(),
        );
        if let Some(note) = wire_log::body_logging_note(wire, c.mo_type) {
            msg.push(' ');
            msg.push_str(note);
        }
        if bodies {
            msg.push_str(&format!(" body={body}"));
        }
        wire_log::log_json_line(wire, c.mo_type, bodies, &msg);
    }
}

impl VimClient for JsonClient {
    fn service_content(&self) -> &ServiceContent {
        self.service_content
            .as_ref()
            .expect("JsonClient missing ServiceContent")
    }

    fn with_timeout(&self, timeout: Duration) -> Option<VimClientHandle> {
        Some(Arc::new(Self {
            timeout: Some(timeout),
            ..self.clone()
        }))
    }

    fn transport(&self) -> Transport {
        Transport::Json
    }

    fn api_release(&self) -> String {
        self.api_release.clone()
    }

    fn invoke<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        method_name: &'a str,
        params: Option<&'a (dyn miniserde::Serialize + Send + Sync)>,
    ) -> BoxFuture<'a, Result<Bytes>> {
        Box::pin(async move {
            let body = self.post(svc, mo_type, mo_id, method_name, params).await?;
            Ok(Bytes::from(body))
        })
    }

    fn invoke_optional<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        method_name: &'a str,
        params: Option<&'a (dyn miniserde::Serialize + Send + Sync)>,
    ) -> BoxFuture<'a, Result<Option<Bytes>>> {
        Box::pin(async move {
            let body = self.post(svc, mo_type, mo_id, method_name, params).await?;
            Ok((!body.is_empty()).then(|| Bytes::from(body)))
        })
    }

    fn invoke_void<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        method_name: &'a str,
        params: Option<&'a (dyn miniserde::Serialize + Send + Sync)>,
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            self.post(svc, mo_type, mo_id, method_name, params).await?;
            Ok(())
        })
    }

    fn fetch_property_raw<'a>(
        &'a self,
        svc: &'a str,
        mo_type: &'a str,
        mo_id: &'a str,
        property: &'a str,
    ) -> BoxFuture<'a, Result<Option<PropertyValue>>> {
        Box::pin(async move {
            let path = json_method_path(svc, mo_type, mo_id, property);
            debug!("GET request: {path}");
            let ctx = JsonWireCtx {
                svc,
                mo_type,
                mo_id,
                name: property,
                path: &path,
                is_property_get: true,
            };
            let body = self.exchange(Method::Get, ctx, None).await?;
            Ok((!body.is_empty()).then(|| PropertyValue::Json(Bytes::from(body))))
        })
    }

    fn close(&self) -> BoxFuture<'_, Result<()>> {
        Box::pin(async { Ok(self.connection.close().await?) })
    }
}

/// The Hello System API request. This is not full-fledged binding but a simple request to
/// negotiate the API release version.
/// See [Hello System](https://developer.broadcom.com/xapis/vsphere-automation-api/latest/vcenter/api/vcenter/system__action=hello/post/index)
struct HelloSpec<'a> {
    /// List of API release IDs that the client can work with in order of preference. The server will select the first mutually supported release ID.
    api_releases: &'a Vec<String>,
}

impl miniserde::Serialize for HelloSpec<'_> {
    fn begin(&self) -> miniserde::ser::Fragment<'_> {
        use miniserde::ser::Fragment;
        Fragment::Map(Box::new(HelloSpecSerializer { data: self, seq: 0 }))
    }
}

struct HelloSpecSerializer<'a> {
    data: &'a HelloSpec<'a>,
    seq: usize,
}

impl miniserde::ser::Map for HelloSpecSerializer<'_> {
    fn next(&mut self) -> Option<(std::borrow::Cow<'_, str>, &dyn miniserde::Serialize)> {
        let result = match self.seq {
            0 => Some((
                std::borrow::Cow::Borrowed("api_releases"),
                &self.data.api_releases as &dyn miniserde::Serialize,
            )),
            _ => None,
        };
        self.seq += 1;
        result
    }
}

impl std::fmt::Debug for HelloSpec<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HelloSpec")
            .field("api_releases", &self.api_releases)
            .finish()
    }
}

/// The Hello System API response. This is not full-fledged binding but a simple response to
/// negotiate the API release version.
struct HelloResult {
    /// The ID of a mutually-supported API release. This ID should be used in subsequent API calls
    /// to the current vCenter system. If there is no mutually-supported API release, the value will
    /// be an empty string, e.g. "". Typically, this is a case where one of the parties is much
    /// older than the other party.
    api_release: String,
}

miniserde::make_place!(Place);

impl miniserde::Deserialize for HelloResult {
    fn begin(out: &mut Option<Self>) -> &mut dyn miniserde::de::Visitor {
        Place::new(out)
    }
}

impl miniserde::de::Visitor for Place<HelloResult> {
    fn map(&mut self) -> miniserde::Result<Box<dyn miniserde::de::Map + '_>> {
        Ok(Box::new(HelloResultFields {
            api_release: None,
            __out: &mut self.out,
        }))
    }
}

struct HelloResultFields<'a> {
    api_release: Option<String>,
    __out: &'a mut Option<HelloResult>,
}

impl miniserde::de::Map for HelloResultFields<'_> {
    fn key(&mut self, k: &str) -> miniserde::Result<&mut dyn miniserde::de::Visitor> {
        match k {
            "api_release" => Ok(miniserde::Deserialize::begin(&mut self.api_release)),
            _ => Ok(<dyn miniserde::de::Visitor>::ignore()),
        }
    }

    fn finish(&mut self) -> miniserde::Result<()> {
        let api_release = self.api_release.take().ok_or(miniserde::Error)?;
        *self.__out = Some(HelloResult { api_release });
        Ok(())
    }
}

impl std::fmt::Debug for HelloResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HelloResult")
            .field("api_release", &self.api_release)
            .finish()
    }
}

#[cfg(all(test, feature = "reqwest"))]
pub(crate) fn test_dead_port_http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_millis(500))
        .timeout(std::time::Duration::from_secs(3))
        .build()
        .expect("reqwest test client")
}

/// A connection to `origin`, with a VIM session if `session` is set.
#[cfg(all(test, feature = "reqwest"))]
pub(crate) fn test_connection(origin: &str, session: Option<&str>) -> Connection {
    let transport = vc_core::ReqwestTransport::from_client(test_dead_port_http_client());
    let builder = Connection::builder(origin).transport(transport);
    match session {
        Some(id) => builder.session(Api::Vim, id),
        None => builder,
    }
    .build()
    .expect("test connection")
}

/// Unbound TCP address used to force `send()` transport failures quickly.
#[cfg(all(test, feature = "reqwest"))]
pub(crate) const TEST_WIRE_DEAD_ADDR: &str = "127.0.0.1:65433";

#[cfg(all(test, feature = "reqwest"))]
pub(crate) fn test_minimal_service_content_for_tests() -> ServiceContent {
    let json = r#"{
        "_typeName": "ServiceContent",
        "rootFolder": {"_typeName":"ManagedObjectReference","type":"Folder","value":"root-1"},
        "propertyCollector": {"_typeName":"ManagedObjectReference","type":"PropertyCollector","value":"pc-1"},
        "viewManager": {"_typeName":"ManagedObjectReference","type":"ViewManager","value":"vmgr-1"},
        "about": {
            "_typeName":"AboutInfo",
            "name":"n",
            "fullName":"f",
            "vendor":"v",
            "version":"1",
            "build":"b",
            "osType":"o",
            "productLineId":"p",
            "apiType":"VirtualCenter",
            "apiVersion":"1"
        }
    }"#;
    miniserde::json::from_str(json).expect("fixture ServiceContent")
}

#[cfg(all(test, feature = "reqwest"))]
pub(crate) fn test_json_client_wire_transport() -> Arc<JsonClient> {
    Arc::new(JsonClient::new(
        &test_connection(TEST_WIRE_DEAD_ADDR, None),
        API_RELEASE,
        Some(test_minimal_service_content_for_tests()),
        WireLoggingMode::Summary,
    ))
}

/// [`ServiceContent`] with `sessionManager` set (for JSON logout-on-`Drop` tests).
#[cfg(all(test, feature = "reqwest"))]
pub(crate) fn test_service_content_with_session_manager_for_tests() -> ServiceContent {
    let json = r#"{
        "_typeName": "ServiceContent",
        "rootFolder": {"_typeName":"ManagedObjectReference","type":"Folder","value":"root-1"},
        "propertyCollector": {"_typeName":"ManagedObjectReference","type":"PropertyCollector","value":"pc-1"},
        "viewManager": {"_typeName":"ManagedObjectReference","type":"ViewManager","value":"vmgr-1"},
        "sessionManager": {"_typeName":"ManagedObjectReference","type":"SessionManager","value":"sm-wire-test"},
        "about": {
            "_typeName":"AboutInfo",
            "name":"n",
            "fullName":"f",
            "vendor":"v",
            "version":"1",
            "build":"b",
            "osType":"o",
            "productLineId":"p",
            "apiType":"VirtualCenter",
            "apiVersion":"1"
        }
    }"#;
    miniserde::json::from_str(json).expect("fixture ServiceContent with session manager")
}

/// JSON VI client pointing at `http_origin` (e.g. `http://127.0.0.1:PORT`) for local stub servers.
#[cfg(all(test, feature = "reqwest"))]
pub(crate) fn test_json_client_http_origin(
    http_origin: &str,
    session_key: Option<String>,
) -> Arc<JsonClient> {
    let conn = test_connection(http_origin, session_key.as_deref());
    let content = test_service_content_with_session_manager_for_tests();
    let wire = WireLoggingMode::Summary;
    let json = JsonClient::new(&conn, API_RELEASE, Some(content), wire);
    let logout = json.request(Method::Post, "/SessionManager/sm-wire-test/Logout", None);
    let place = format!("path={}", logout.target);
    let observer = wire_log::logout_observer(wire, wire_log::TARGET_JSON, "sm-wire-test", place);
    conn.__set_logout(Api::Vim, logout, observer);
    Arc::new(json)
}

/// Wire logging integration tests: transport failures, HTTP error responses (`log_json_http_error`),
/// logout-on-`Drop` (multi-thread), and explicit [`VimClient::close`] (JSON + SOAP). Multi-thread
/// tests use `block_in_place` in Drop; `current_thread` tests assert Drop does not panic. Serializes
/// tests that share the global `log` sink and a localhost HTTP stub on a background OS thread.
#[cfg(all(test, feature = "reqwest"))]
mod wire_logging_transport_tests {
    use std::sync::{Mutex, Once};

    use super::super::wire_log;
    use super::{
        test_dead_port_http_client, test_json_client_wire_transport, ClientBuilder, Error,
        VimClient, WireLoggingMode, TEST_WIRE_DEAD_ADDR,
    };
    use miniserde::Serialize;

    /// Matches [`crate::core::wire_log::TARGET_SOAP`] without importing the `xml`-gated symbol.
    const SOAP_WIRE_TARGET: &str = "vim_rs::wire::soap";

    static LOG_INIT: Once = Once::new();
    static SERIAL: Mutex<()> = Mutex::new(());
    static WIRE_LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

    struct CaptureWireLogger;

    impl log::Log for CaptureWireLogger {
        fn enabled(&self, _: &log::Metadata<'_>) -> bool {
            true
        }

        fn log(&self, record: &log::Record<'_>) {
            let t = record.target();
            if t == wire_log::TARGET_JSON || t == SOAP_WIRE_TARGET {
                WIRE_LINES
                    .lock()
                    .expect("wire log capture")
                    .push(record.args().to_string());
            }
        }

        fn flush(&self) {}
    }

    fn init_wire_capture() {
        LOG_INIT.call_once(|| {
            let _ = log::set_logger(&CaptureWireLogger);
            log::set_max_level(log::LevelFilter::Trace);
        });
    }

    fn clear_wire_lines() {
        WIRE_LINES.lock().expect("wire lines").clear();
    }

    fn joined_wire_output() -> String {
        WIRE_LINES.lock().expect("wire lines").join("\n")
    }

    /// Empty JSON object `{}` for `invoke` paths that use a POST body.
    struct EmptyJsonObject;
    struct EmptyJsonMap;

    impl Serialize for EmptyJsonObject {
        fn begin(&self) -> miniserde::ser::Fragment<'_> {
            miniserde::ser::Fragment::Map(Box::new(EmptyJsonMap))
        }
    }

    impl miniserde::ser::Map for EmptyJsonMap {
        fn next(&mut self) -> Option<(std::borrow::Cow<'_, str>, &dyn Serialize)> {
            None
        }
    }

    fn client_builder_for_wire_dead_addr() -> ClientBuilder {
        ClientBuilder::new(TEST_WIRE_DEAD_ADDR).http_client(test_dead_port_http_client())
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn json_hello_negotiate_and_invoke_paths_log_transport_failure() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        // Hello System negotiation (no fixed api_release → must POST hello).
        let hello_err = client_builder_for_wire_dead_addr()
            .wire_logging(WireLoggingMode::Summary)
            .build()
            .await;
        let hello_err = match hello_err.as_ref() {
            Err(err) => err,
            Ok(_) => panic!("expected transport error from hello"),
        };
        let cloned = hello_err.clone();
        match (hello_err, &cloned) {
            (Error::Transport(original), Error::Transport(shared)) => {
                assert_eq!(original.kind(), shared.kind());
                assert!(!original.may_have_been_sent());
            }
            _ => panic!("expected Transport, got {hello_err:?}"),
        }
        assert!(
            std::error::Error::source(hello_err).is_some(),
            "transport error must expose the reqwest error as its source"
        );
        let out = joined_wire_output();
        assert!(
            out.contains("phase=request kind=negotiate"),
            "hello request line missing: {out}"
        );
        assert!(
            out.contains("phase=response kind=negotiate") && out.contains("error=transport"),
            "hello transport response line missing: {out}"
        );

        clear_wire_lines();
        let jc = test_json_client_wire_transport();
        let empty = EmptyJsonObject;

        let invoke_err = jc
            .invoke(
                "",
                "VirtualMachine",
                "vm-1",
                "RefreshStorageInfo",
                Some(&empty as &(dyn Serialize + Send + Sync)),
            )
            .await;
        assert!(matches!(invoke_err, Err(Error::Transport(_))));
        let out = joined_wire_output();
        assert!(
            out.contains("phase=request") && out.contains("method=RefreshStorageInfo"),
            "invoke request missing: {out}"
        );
        assert!(
            out.contains("phase=response") && out.contains("error=transport"),
            "invoke transport response missing: {out}"
        );

        clear_wire_lines();
        let opt_err = jc
            .invoke_optional(
                "",
                "VirtualMachine",
                "vm-1",
                "SomeMethod",
                Some(&empty as &(dyn Serialize + Send + Sync)),
            )
            .await;
        assert!(matches!(opt_err, Err(Error::Transport(_))));
        let out = joined_wire_output();
        assert!(out.contains("error=transport"), "invoke_optional: {out}");

        clear_wire_lines();
        let void_err = jc
            .invoke_void("", "VirtualMachine", "vm-1", "Destroy", None)
            .await;
        assert!(matches!(void_err, Err(Error::Transport(_))));
        let out = joined_wire_output();
        assert!(
            out.contains("phase=request") && out.contains("body_bytes=0"),
            "void request: {out}"
        );
        assert!(out.contains("error=transport"), "void transport: {out}");

        clear_wire_lines();
        let fetch_err = jc
            .fetch_property_raw("", "VirtualMachine", "vm-1", "name")
            .await;
        assert!(matches!(fetch_err, Err(Error::Transport(_))));
        let out = joined_wire_output();
        assert!(
            out.contains("property=name") && out.contains("error=transport"),
            "fetch_property_raw: {out}"
        );
    }

    #[cfg(feature = "xml")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn json_auto_probe_logs_transport_on_hello_send_failure() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let err = client_builder_for_wire_dead_addr()
            .wire_logging(WireLoggingMode::Summary)
            .transport(super::TransportMode::Auto)
            .build()
            .await;
        assert!(err.is_err(), "expected auto build to fail");
        let out = joined_wire_output();
        assert!(
            out.contains("kind=probe") && out.contains("error=transport"),
            "auto probe transport line missing: {out}"
        );
    }

    /// One-shot HTTP/1.1 stub on a background thread (avoids deadlocks with `Drop` + `block_on`).
    fn spawn_http_stub_once(status: u16, body: &[u8]) -> (String, std::thread::JoinHandle<()>) {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::thread;
        use std::time::Duration;

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind http stub");
        let port = listener.local_addr().expect("stub addr").port();
        let body = body.to_vec();
        let h = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("stub accept");
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            let mut buf = vec![0u8; 32768];
            let _ = stream.read(&mut buf);
            let status_text = match status {
                200 => "OK",
                403 => "Forbidden",
                500 => "Internal Server Error",
                503 => "Service Unavailable",
                _ => "Error",
            };
            let head = format!(
                "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                status,
                status_text,
                body.len()
            );
            let mut out = head.into_bytes();
            out.extend_from_slice(&body);
            let _ = stream.write_all(&out);
        });
        (format!("http://127.0.0.1:{port}"), h)
    }

    /// Minimal [`MethodFault`] JSON (parses via `process_response`).
    const SAMPLE_FAULT_JSON: &str = r#"{"_typeName":"VAppPropertyFault","id":"x","category":"string","label":"l","type":"string","value":"v"}"#;

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn json_invoke_non_success_emits_wire_http_error_line() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(500, SAMPLE_FAULT_JSON.as_bytes());
        let jc = super::test_json_client_http_origin(&origin, Some("sess".into()));
        let empty = EmptyJsonObject;
        let err = jc
            .invoke(
                "",
                "VirtualMachine",
                "vm-1",
                "SomeMethod",
                Some(&empty as &(dyn Serialize + Send + Sync)),
            )
            .await;
        assert!(matches!(err, Err(Error::MethodFault(_))));
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert!(
            out.contains("phase=request") && out.contains("method=SomeMethod"),
            "{out}"
        );
        assert!(
            out.contains("status=500") && out.contains("phase=response"),
            "expected log_json_http_error-style line: {out}"
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn json_fetch_property_non_success_emits_wire_http_error_line() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(403, SAMPLE_FAULT_JSON.as_bytes());
        let jc = super::test_json_client_http_origin(&origin, Some("sess".into()));
        let err = jc
            .fetch_property_raw("", "HostSystem", "host-9", "name")
            .await;
        assert!(matches!(err, Err(Error::MethodFault(_))));
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert!(
            out.contains("property=name") && out.contains("status=403"),
            "{out}"
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn json_drop_logout_emits_wire_lines_on_http_success() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(200, b"");
        let jc = super::test_json_client_http_origin(&origin, Some("sk-drop-ok".into()));
        drop(jc);
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert!(
            out.contains("kind=logout") && out.contains("phase=request"),
            "{out}"
        );
        assert!(
            out.contains("status=200") && !out.contains("error=http_failure"),
            "{out}"
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn json_drop_logout_emits_wire_lines_on_http_non_success() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(503, b"x");
        let jc = super::test_json_client_http_origin(&origin, Some("sk-drop-bad".into()));
        drop(jc);
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert!(
            out.contains("kind=logout") && out.contains("error=http_failure"),
            "{out}"
        );
        assert!(out.contains("status=503"), "{out}");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn json_drop_logout_emits_wire_transport_line() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let origin = format!("http://{}", super::TEST_WIRE_DEAD_ADDR);
        let jc = super::test_json_client_http_origin(&origin, Some("sk-drop-tr".into()));
        drop(jc);
        let out = joined_wire_output();
        assert!(
            out.contains("kind=logout") && out.contains("error=transport"),
            "{out}"
        );
    }

    #[cfg(feature = "xml")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn soap_bootstrap_logs_transport_failure() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        use crate::xml::client::SoapClient;

        let conn = super::test_connection(TEST_WIRE_DEAD_ADDR, None);
        let mut soap = SoapClient::new(&conn, super::API_RELEASE, WireLoggingMode::Summary);
        let err = soap.bootstrap().await;
        assert!(matches!(err, Err(Error::Transport(_))));
        let out = joined_wire_output();
        assert!(
            out.contains("RetrieveServiceContent")
                && out.contains("phase=request")
                && out.contains("error=transport"),
            "SOAP bootstrap wire: {out}"
        );
    }

    #[cfg(feature = "xml")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn soap_invoke_logs_transport_failure() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        use crate::xml::client::soap_test_client_with_service_content;

        let soap = soap_test_client_with_service_content();
        let err = VimClient::invoke(
            &soap,
            "",
            "VirtualMachine",
            "vm-wire",
            "RefreshStorageInfo",
            None,
        )
        .await;
        assert!(matches!(err, Err(Error::Transport(_))));
        let out = joined_wire_output();
        assert!(
            out.contains("RefreshStorageInfo") && out.contains("error=transport"),
            "SOAP invoke wire: {out}"
        );
    }

    #[cfg(feature = "xml")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn soap_drop_logout_emits_wire_on_http_success() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(200, b"");
        let soap = crate::xml::client::soap_test_client_for_logout_drop(&origin);
        drop(soap);
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert!(
            out.contains("wire=soap")
                && out.contains("kind=logout")
                && out.contains("status=200")
                && !out.contains("error=http_failure"),
            "{out}"
        );
    }

    #[cfg(feature = "xml")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn soap_drop_logout_emits_wire_on_http_non_success() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(502, b"err");
        let soap = crate::xml::client::soap_test_client_for_logout_drop(&origin);
        drop(soap);
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert!(
            out.contains("error=http_failure") && out.contains("status=502"),
            "{out}"
        );
    }

    #[cfg(feature = "xml")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn soap_drop_logout_emits_wire_transport_line() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let origin = format!("http://{}", super::TEST_WIRE_DEAD_ADDR);
        let soap = crate::xml::client::soap_test_client_for_logout_drop(&origin);
        drop(soap);
        let out = joined_wire_output();
        assert!(
            out.contains("kind=logout") && out.contains("error=transport"),
            "{out}"
        );
    }

    fn logout_request_count(out: &str) -> usize {
        out.lines()
            .filter(|l| l.contains("kind=logout") && l.contains("phase=request"))
            .count()
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn json_close_emits_wire_lines_on_http_success() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(200, b"");
        let jc = super::test_json_client_http_origin(&origin, Some("sk-close-ok".into()));
        jc.close().await.expect("close success");
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert!(
            out.contains("kind=logout") && out.contains("phase=request"),
            "{out}"
        );
        assert!(
            out.contains("status=200") && !out.contains("error=http_failure"),
            "{out}"
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn json_close_emits_wire_lines_on_http_non_success() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(503, b"x");
        let jc = super::test_json_client_http_origin(&origin, Some("sk-close-bad".into()));
        let err = jc.close().await;
        assert!(err.is_err(), "expected logout HTTP error, got {err:?}");
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert!(
            out.contains("kind=logout") && out.contains("error=http_failure"),
            "{out}"
        );
        assert!(out.contains("status=503"), "{out}");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn json_close_emits_wire_transport_line() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let origin = format!("http://{}", super::TEST_WIRE_DEAD_ADDR);
        let jc = super::test_json_client_http_origin(&origin, Some("sk-close-tr".into()));
        let err = jc.close().await;
        assert!(err.is_err(), "expected logout transport error, got {err:?}");
        let out = joined_wire_output();
        assert!(
            out.contains("kind=logout") && out.contains("error=transport"),
            "{out}"
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn json_close_twice_sends_one_logout() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(200, b"");
        let jc = super::test_json_client_http_origin(&origin, Some("sk-close-2".into()));
        jc.close().await.expect("first close");
        jc.close().await.expect("second close");
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert_eq!(logout_request_count(&out), 1, "{out}");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn json_close_with_live_clone_sends_one_logout() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(200, b"");
        let jc = super::test_json_client_http_origin(&origin, Some("sk-close-arc".into()));
        let extra = jc.clone();
        jc.close().await.expect("close with clone");
        drop(jc);
        drop(extra);
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert_eq!(logout_request_count(&out), 1, "{out}");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn json_close_then_drop_sends_one_logout() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(200, b"");
        let jc = super::test_json_client_http_origin(&origin, Some("sk-close-drop".into()));
        jc.close().await.expect("close");
        drop(jc);
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert_eq!(logout_request_count(&out), 1, "{out}");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn json_drop_on_current_thread_does_not_panic() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let origin = format!("http://{}", super::TEST_WIRE_DEAD_ADDR);
        let jc = super::test_json_client_http_origin(&origin, Some("sk-ct-drop".into()));
        drop(jc);
        let out = joined_wire_output();
        assert!(
            !out.contains("kind=logout"),
            "current_thread Drop must not Logout: {out}"
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn json_close_then_drop_on_current_thread_is_silent() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(200, b"");
        let jc = super::test_json_client_http_origin(&origin, Some("sk-ct-close".into()));
        jc.close().await.expect("close");
        drop(jc);
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert_eq!(logout_request_count(&out), 1, "{out}");
    }

    #[cfg(feature = "xml")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn soap_close_emits_wire_on_http_success() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(200, b"");
        let soap = crate::xml::client::soap_test_client_for_logout_drop(&origin);
        soap.close().await.expect("soap close");
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert!(
            out.contains("wire=soap")
                && out.contains("kind=logout")
                && out.contains("status=200")
                && !out.contains("error=http_failure"),
            "{out}"
        );
    }

    #[cfg(feature = "xml")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn soap_close_emits_wire_on_http_non_success() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(502, b"err");
        let soap = crate::xml::client::soap_test_client_for_logout_drop(&origin);
        let err = soap.close().await;
        assert!(err.is_err(), "expected soap logout HTTP error, got {err:?}");
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert!(
            out.contains("error=http_failure") && out.contains("status=502"),
            "{out}"
        );
    }

    #[cfg(feature = "xml")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn soap_close_emits_wire_transport_line() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let origin = format!("http://{}", super::TEST_WIRE_DEAD_ADDR);
        let soap = crate::xml::client::soap_test_client_for_logout_drop(&origin);
        let err = soap.close().await;
        assert!(
            err.is_err(),
            "expected soap logout transport error, got {err:?}"
        );
        let out = joined_wire_output();
        assert!(
            out.contains("kind=logout") && out.contains("error=transport"),
            "{out}"
        );
    }

    #[cfg(feature = "xml")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn soap_close_twice_sends_one_logout() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(200, b"");
        let soap = std::sync::Arc::new(crate::xml::client::soap_test_client_for_logout_drop(
            &origin,
        ));
        soap.close().await.expect("first soap close");
        soap.close().await.expect("second soap close");
        drop(soap);
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert_eq!(logout_request_count(&out), 1, "{out}");
    }

    #[cfg(feature = "xml")]
    #[tokio::test(flavor = "current_thread")]
    async fn soap_drop_on_current_thread_does_not_panic() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let origin = format!("http://{}", super::TEST_WIRE_DEAD_ADDR);
        let soap = crate::xml::client::soap_test_client_for_logout_drop(&origin);
        drop(soap);
        let out = joined_wire_output();
        assert!(
            !out.contains("kind=logout"),
            "current_thread SOAP Drop must not Logout: {out}"
        );
    }

    #[cfg(feature = "xml")]
    #[tokio::test(flavor = "current_thread")]
    async fn soap_close_then_drop_on_current_thread_is_silent() {
        let _serial = SERIAL.lock().expect("serial");
        init_wire_capture();
        clear_wire_lines();

        let (origin, stub) = spawn_http_stub_once(200, b"");
        let soap = crate::xml::client::soap_test_client_for_logout_drop(&origin);
        soap.close().await.expect("soap close");
        drop(soap);
        stub.join().expect("stub thread");
        let out = joined_wire_output();
        assert_eq!(logout_request_count(&out), 1, "{out}");
    }
}
