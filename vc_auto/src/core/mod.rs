//! Handwritten runtime. No I/O here: clients are injected through [`Execute`].

mod error;
mod op;
mod origin;
#[cfg(feature = "reqwest")]
mod reqwest;
#[cfg(feature = "ureq")]
mod ureq;

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

pub use error::{ApiError, Error, ErrorDetail, ErrorType};
pub(crate) use op::op;
pub use origin::{check_origin, Auth};
#[cfg(feature = "reqwest")]
pub use reqwest::ReqwestTransport;
#[cfg(feature = "ureq")]
pub use ureq::UreqClient;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
pub type BoxError = Box<dyn std::error::Error + Send + Sync>;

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
    pub method: Method,
    /// Encoded path and query, starting with `/api/`.
    pub target: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: Option<Vec<u8>>,
}

impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Request")
            .field("method", &self.method)
            .field("target", &self.target)
            .field("body_len", &self.body.as_ref().map(Vec::len))
            .finish()
    }
}

/// An API release such as `8.0.3.0`, as `Vcenter.System_hello` negotiates it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiRelease(String);

impl ApiRelease {
    /// Rejects an empty release, one longer than 64 bytes, or any character other
    /// than ASCII letters, digits, `.`, `-` and `_`.
    pub fn new(release: &str) -> Result<Self, Error> {
        if release.is_empty() {
            return Err(Error::Argument {
                name: "api_release",
                reason: "release is empty",
            });
        }
        if release.len() > 64 {
            return Err(Error::Argument {
                name: "api_release",
                reason: "release is longer than 64 bytes",
            });
        }
        if !release
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
        {
            return Err(Error::Argument {
                name: "api_release",
                reason: "release must contain only ASCII letters, digits, '.', '-' and '_'",
            });
        }
        Ok(Self(release.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// How much of a response body is kept in memory.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Non-2xx bodies are cut here, and the error says so.
    pub error_body: usize,
    /// Longer 2xx bodies fail with [`Error::TooLarge`].
    pub success_body: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            error_body: 64 * 1024,
            success_body: 64 * 1024 * 1024,
        }
    }
}

/// A response whose body never grows past its [`Limits`].
///
/// Clients feed it decompressed chunks as they arrive, so an endless body is
/// never buffered. [`body`](Self::body) returns the kept bytes, which can
/// contain secrets and deeply nested JSON; printing them is unsafe.
#[derive(Clone)]
pub struct Response {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    truncated: bool,
    limits: Limits,
}

impl Response {
    pub fn new(status: u16, headers: Vec<(String, String)>, limits: Limits) -> Self {
        Self {
            status,
            headers,
            body: Vec::new(),
            truncated: false,
            limits,
        }
    }

    /// Add decompressed body bytes. `false` means stop reading: the limit is reached.
    #[must_use = "stop reading the body when this returns false"]
    pub fn push(&mut self, chunk: &[u8]) -> bool {
        let limit = if self.is_success() {
            self.limits.success_body
        } else {
            self.limits.error_body
        };
        let room = limit.saturating_sub(self.body.len());
        self.body.extend_from_slice(&chunk[..chunk.len().min(room)]);
        self.truncated |= chunk.len() > room;
        !self.truncated
    }

    pub fn status(&self) -> u16 {
        self.status
    }

    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }

    /// The kept body bytes. Printing them is unsafe: they can contain secrets,
    /// and deeply nested JSON can overflow the stack.
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// True when the server sent more than the limit allows.
    pub fn is_truncated(&self) -> bool {
        self.truncated
    }

    fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// Errors never keep more than `error_body`, even for a 2xx response.
    pub(crate) fn for_error(mut self) -> Self {
        if self.body.len() > self.limits.error_body {
            self.body.truncate(self.limits.error_body);
            self.body.shrink_to_fit();
            self.truncated = true;
        }
        self
    }
}

impl fmt::Debug for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Response")
            .field("status", &self.status)
            .field("body_len", &self.body.len())
            .field("truncated", &self.truncated)
            .finish()
    }
}

/// What a client does with a [`Call`], and what its caller gets back.
///
/// The output is the client's choice: a future, a plain `Result`, or the call itself.
///
/// A transport or client must:
/// - Send `target` unchanged after the server's origin. Don't decode or normalize it.
/// - Use HTTPS and verify certificates by default.
/// - Add authentication. Only `POST /api/session` uses basic authentication.
///   `GET` and `DELETE /api/session` and all other operations use the
///   `vmware-api-session-id` header. `POST /api/vcenter/authentication/token`
///   also accepts a bearer token.
/// - Not follow redirects. A redirect could send the session header to another host.
/// - Not retry a request that may have reached the server, unless repeating it is harmless.
/// - Send the body whatever the method is. Four GET and four DELETE operations have one.
/// - Return non-2xx responses as [`Response`], not as an error.
/// - Feed decompressed chunks to [`Response::push`] and stop when it returns `false`.
pub trait Execute: Clone {
    type Output<T: Send + 'static>;
    fn execute<T: Send + 'static>(&self, call: Call<T>) -> Self::Output<T>;
}

/// An async HTTP stack for [`Client`].
///
/// See [`Execute`] for the obligations of a transport.
pub trait Transport: Send + Sync + 'static {
    fn send(&self, request: Request, limits: Limits) -> BoxFuture<'_, Result<Response, BoxError>>;
}

/// The default, async client. The HTTP library does not show in its type.
#[derive(Clone)]
pub struct Client {
    transport: Arc<dyn Transport>,
    limits: Limits,
    api_release: Option<ApiRelease>,
}

impl Client {
    pub fn new(transport: impl Transport) -> Self {
        Self {
            transport: Arc::new(transport),
            limits: Limits::default(),
            api_release: None,
        }
    }

    pub fn with_limits(mut self, limits: Limits) -> Self {
        self.limits = limits;
        self
    }

    /// Sends this release on every request as the query parameter `api_release`.
    ///
    /// Set it to the release whose types the application can parse. A server may
    /// hide newer types and fields from older releases, so it does not have to be
    /// the server's release. It is typically the result of `System::hello`.
    /// `EnvironmentBrowser.ConfigTargets_get` and `ConfigOptions_get` fail without it.
    ///
    /// Unset by default, so no release is sent.
    pub fn with_api_release(mut self, release: ApiRelease) -> Self {
        self.api_release = Some(release);
        self
    }
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("limits", &self.limits)
            .field("api_release", &self.api_release)
            .finish_non_exhaustive()
    }
}

impl Execute for Client {
    type Output<T: Send + 'static> = BoxFuture<'static, Result<T, Error>>;

    /// Nothing is sent until the future is first polled.
    /// Dropping the future after that doesn't undo the operation on the server.
    fn execute<T: Send + 'static>(&self, call: Call<T>) -> Self::Output<T> {
        let Self {
            transport,
            limits,
            api_release,
        } = self.clone();
        Box::pin(async move {
            let (mut request, decoder) = call.into_parts()?;
            if let Some(release) = &api_release {
                request.add_api_release(release);
            }
            let response = transport.send(request, limits).await;
            decoder.decode(response.map_err(Error::Transport)?)
        })
    }
}

/// No client at all: every operation returns its [`Call`].
#[derive(Clone, Copy, Debug, Default)]
pub struct SansIo;

impl Execute for SansIo {
    type Output<T: Send + 'static> = Call<T>;

    fn execute<T: Send + 'static>(&self, call: Call<T>) -> Call<T> {
        call
    }
}

/// One API operation as plain data: an encoded request and its decoder.
#[must_use = "a call does nothing until a client executes it"]
pub struct Call<T> {
    request: Result<Request, Error>,
    decoder: Decoder<T>,
}

impl<T> Call<T> {
    pub fn request(&self) -> Result<&Request, &Error> {
        self.request.as_ref()
    }

    pub fn into_parts(self) -> Result<(Request, Decoder<T>), Error> {
        Ok((self.request?, self.decoder))
    }
}

/// Turns the response to one [`Call`] into its result.
pub struct Decoder<T>(fn(Response) -> Result<T, Error>);

impl<T> Decoder<T> {
    pub fn decode(self, response: Response) -> Result<T, Error> {
        if !response.is_success() {
            Err(Error::Api(Box::new(ApiError::new(response))))
        } else if response.truncated {
            Err(Error::TooLarge {
                status: response.status,
                limit: response.limits.success_body,
            })
        } else {
            (self.0)(response)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ApiRelease, Error};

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
}
