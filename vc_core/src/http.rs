//! Requests, responses and the traits that move them.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use crate::{Error, TransportError};

/// A boxed future that can move between threads.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
/// Any error that can move between threads.
pub type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// The HTTP methods that the APIs use.
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

/// A fully encoded HTTP request, ready for any transport.
#[derive(Clone, PartialEq, Eq)]
pub struct Request {
    /// The HTTP method.
    pub method: Method,
    /// Encoded path and query, starting with `/`: `/api/…`, `/sdk/vim25/…` or `/sdk`.
    pub target: String,
    /// Names and values. They can contain secrets.
    pub headers: Vec<(&'static str, String)>,
    /// The body, if there is one. It can contain secrets.
    pub body: Option<Vec<u8>>,
}

impl Request {
    /// Appends `api_release=<release>` to the query, unless the target already has an
    /// `api_release` parameter. vCenter reserves this name on every Automation operation.
    pub fn add_api_release(&mut self, release: &ApiRelease) {
        if query_has_api_release(&self.target) {
            return;
        }
        self.target
            .push(if self.target.contains('?') { '&' } else { '?' });
        self.target.push_str("api_release=");
        encode(&mut self.target, release.as_str());
    }

    pub(crate) fn has_header(&self, name: &str) -> bool {
        self.headers.iter().any(|h| h.0.eq_ignore_ascii_case(name))
    }
}

/// Leaves out headers and body, which can contain secrets.
impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Request")
            .field("method", &self.method)
            .field("target", &self.target)
            .field("body_len", &self.body.as_ref().map(Vec::len))
            .finish()
    }
}

/// The name of a query segment is the text before `=`, or the whole segment when
/// it has no `=`. Generated targets have no fragment.
fn query_has_api_release(target: &str) -> bool {
    let Some((_, query)) = target.split_once('?') else {
        return false;
    };
    query
        .split('&')
        .any(|segment| segment.split('=').next() == Some("api_release"))
}

/// Percent-encodes everything but unreserved characters.
pub fn encode(out: &mut String, text: &str) {
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
}

/// Whether a header can carry this value: visible ASCII and spaces.
pub fn header_ok(value: &str) -> bool {
    value.bytes().all(|b| (0x20..=0x7e).contains(&b))
}

/// An API release such as `8.0.3.0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiRelease(String);

impl ApiRelease {
    /// Rejects an empty release, one longer than 64 bytes, or any character other
    /// than ASCII letters, digits, `.`, `-` and `_`.
    pub fn new(release: &str) -> Result<Self, Error> {
        let argument = |reason| Error::Argument {
            name: "api_release",
            reason,
        };
        if release.is_empty() {
            return Err(argument("release is empty"));
        }
        if release.len() > 64 {
            return Err(argument("release is longer than 64 bytes"));
        }
        if !release
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
        {
            return Err(argument(
                "release must contain only ASCII letters, digits, '.', '-' and '_'",
            ));
        }
        Ok(Self(release.to_string()))
    }

    /// The release as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// How much of a response is kept in memory, and how long to wait for it.
///
/// Start from `Limits::default()` and set fields.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Limits {
    /// Non-2xx bodies are cut here. Default: 64 KiB.
    pub error_body: usize,
    /// 2xx bodies are cut here. Default: 64 MiB. `usize::MAX` means no limit.
    pub success_body: usize,
    /// For the whole exchange. `None`, the default, leaves it to the HTTP client.
    pub timeout: Option<Duration>,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            error_body: 64 * 1024,
            success_body: 64 * 1024 * 1024,
            timeout: None,
        }
    }
}

/// A response whose body never grows past its [`Limits`].
#[derive(Clone)]
pub struct Response {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    truncated: bool,
    limits: Limits,
}

impl Response {
    /// A response without a body yet. Add it with [`push`](Self::push).
    pub fn new(status: u16, headers: Vec<(String, String)>, limits: Limits) -> Self {
        Self {
            status,
            headers,
            body: Vec::new(),
            truncated: false,
            limits,
        }
    }

    /// A complete response. Cuts the body to the limits.
    pub fn from_parts(
        status: u16,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
        limits: Limits,
    ) -> Self {
        let mut response = Self::new(status, headers, limits);
        let limit = response.body_limit();
        response.truncated = body.len() > limit;
        response.body = body;
        response.body.truncate(limit);
        response
    }

    /// Add decompressed body bytes. `false` means stop reading: the limit is reached.
    #[must_use = "stop reading the body when this returns false"]
    pub fn push(&mut self, chunk: &[u8]) -> bool {
        let room = self.body_limit().saturating_sub(self.body.len());
        self.body.extend_from_slice(&chunk[..chunk.len().min(room)]);
        self.truncated |= chunk.len() > room;
        !self.truncated
    }

    fn body_limit(&self) -> usize {
        if self.is_success() {
            self.limits.success_body
        } else {
            self.limits.error_body
        }
    }

    /// The HTTP status.
    pub fn status(&self) -> u16 {
        self.status
    }

    /// True for 2xx.
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// All headers, in the order of the server.
    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }

    /// The first header of this name, ignoring case.
    pub fn header(&self, name: &str) -> Option<&str> {
        let mut headers = self.headers.iter();
        headers
            .find(|h| h.0.eq_ignore_ascii_case(name))
            .map(|h| h.1.as_str())
    }

    /// The kept body bytes. Printing them is unsafe: they can contain secrets,
    /// and deeply nested JSON can overflow the stack.
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// [`body`](Self::body) without a copy.
    pub fn into_body(self) -> Vec<u8> {
        self.body
    }

    /// True when the server sent more than the limit allows.
    pub fn is_truncated(&self) -> bool {
        self.truncated
    }

    /// The limits that this response was read with.
    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// Errors never keep more than `error_body`, even for a 2xx response.
    #[doc(hidden)]
    pub fn __for_error(mut self) -> Self {
        if self.body.len() > self.limits.error_body {
            self.body.truncate(self.limits.error_body);
            self.body.shrink_to_fit();
            self.truncated = true;
        }
        self
    }
}

/// Leaves out headers and body, which can contain secrets.
impl fmt::Debug for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Response")
            .field("status", &self.status)
            .field("body_len", &self.body.len())
            .field("truncated", &self.truncated)
            .finish()
    }
}

/// An async HTTP stack. It only moves bytes: the [`Connection`](crate::Connection) has
/// already put session, credentials and user agent on the request.
///
/// A transport must:
/// - Send to `origin` followed by `target`. Don't decode or normalize `target`.
/// - Use HTTPS and verify certificates by default.
/// - Not follow redirects. A redirect could carry the session to another host.
/// - Use no proxy for an `http://` origin. Those are only accepted for localhost.
/// - Not retry.
/// - Apply [`Limits::timeout`], if set, to the whole exchange.
/// - Send the body whatever the method is, and an empty body for POST, PUT and PATCH
///   without one.
/// - Return non-2xx answers as [`Response`], not as an error.
/// - Read the body into [`Response::push`] and stop when it returns `false`. If the HTTP
///   client asks for compression, pass decompressed bytes.
pub trait Transport: Send + Sync + 'static {
    /// Sends one request and reads the answer.
    fn send(
        &self,
        origin: &str,
        request: Request,
        limits: Limits,
    ) -> BoxFuture<'_, Result<Response, TransportError>>;

    /// Last chance to log out, from a destructor. `None`, the default, means that the
    /// request could not be sent.
    fn send_on_drop(
        &self,
        origin: &str,
        request: Request,
        limits: Limits,
    ) -> Option<Result<Response, TransportError>> {
        let _ = (origin, request, limits);
        None
    }
}

/// A blocking HTTP stack. See [`Transport`] for what it must do.
#[cfg(feature = "blocking")]
pub trait BlockingTransport: Send + Sync + 'static {
    /// Sends one request and reads the answer.
    fn send(
        &self,
        origin: &str,
        request: Request,
        limits: Limits,
    ) -> Result<Response, TransportError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_api_release_appends_unless_the_name_is_already_present() {
        let release = ApiRelease::new("8.0.3.0").unwrap();
        for (target, expected) in [
            ("/api/x", "/api/x?api_release=8.0.3.0"),
            ("/api/x?a=hello", "/api/x?a=hello&api_release=8.0.3.0"),
            ("/api/x?a=1&api_release=9.0", "/api/x?a=1&api_release=9.0"),
            ("/api/x?api_release", "/api/x?api_release"),
            (
                "/api/x?xapi_release=1",
                "/api/x?xapi_release=1&api_release=8.0.3.0",
            ),
            (
                "/api/x?foo=api_release",
                "/api/x?foo=api_release&api_release=8.0.3.0",
            ),
        ] {
            let mut request = Request {
                method: Method::Get,
                target: target.to_string(),
                headers: Vec::new(),
                body: None,
            };
            request.add_api_release(&release);
            assert_eq!(request.target, expected);
        }
    }

    #[test]
    fn api_release_accepts_a_hello_id_and_rejects_the_rest() {
        assert_eq!(ApiRelease::new("8.0.3.0").unwrap().as_str(), "8.0.3.0");
        assert_eq!(ApiRelease::new("A-b_1").unwrap().as_str(), "A-b_1");
        assert!(ApiRelease::new(&"a".repeat(64)).is_ok());

        let too_long = "a".repeat(65);
        for release in ["", too_long.as_str(), "8.0.3.0 ", "a&b", "a/b", "8.0.é"] {
            let err = ApiRelease::new(release).unwrap_err();
            assert!(
                matches!(
                    err,
                    Error::Argument {
                        name: "api_release",
                        ..
                    }
                ),
                "{release:?} -> {err:?}"
            );
        }
    }

    #[test]
    fn bodies_are_cut_to_the_limit_of_their_status() {
        let limits = Limits {
            error_body: 2,
            success_body: 4,
            timeout: None,
        };
        for (status, body, kept, truncated) in [
            (200, "1234", "1234", false),
            (200, "12345", "1234", true),
            (500, "12", "12", false),
            (500, "123", "12", true),
        ] {
            let whole = Response::from_parts(status, vec![], body.into(), limits);
            let mut pushed = Response::new(status, vec![], limits);
            let more = body.bytes().all(|byte| pushed.push(&[byte]));
            assert_eq!(more, !truncated);
            for response in [whole, pushed] {
                assert_eq!(response.body(), kept.as_bytes());
                assert_eq!(response.is_truncated(), truncated);
            }
        }
        let cut = Response::from_parts(200, vec![], b"1234".to_vec(), limits).__for_error();
        assert_eq!((cut.body(), cut.is_truncated()), (&b"12"[..], true));
    }
}
