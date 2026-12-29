use std::fmt;
use std::sync::Arc;

use crate::{BoxError, Response};

/// What a [`Connection`](crate::Connection) can fail with. New variants are not a breaking
/// change.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Error {
    /// An argument can't be used. Nothing was sent.
    #[non_exhaustive]
    Argument {
        /// What was wrong, for example `server`.
        name: &'static str,
        /// Why it can't be used.
        reason: &'static str,
    },
    /// No usable HTTP response.
    Transport(TransportError),
    /// The server's answer to a login, logout or `hello` request was not what we need. For a
    /// rejected login the status is 401.
    Http(HttpError),
    /// This API needs a login of its own: the server doesn't share the session of the other
    /// API, or there is none.
    LoginRequired,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Argument { name, reason } => write!(f, "invalid argument {name}: {reason}"),
            Self::Transport(error) => write!(f, "transport error: {error}"),
            Self::Http(error) => write!(f, "unexpected answer: {error}"),
            Self::LoginRequired => f.write_str("this API needs a login of its own"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Transport(error) => Some(error),
            Self::Http(error) => Some(error),
            _ => None,
        }
    }
}

impl From<TransportError> for Error {
    fn from(error: TransportError) -> Self {
        Self::Transport(error)
    }
}

/// A request without a usable HTTP response.
///
/// `source()` is the error of the HTTP library. Its type is not covered by our semver promise.
#[derive(Clone)]
pub struct TransportError {
    kind: TransportErrorKind,
    may_have_been_sent: bool,
    source: Arc<dyn std::error::Error + Send + Sync>,
}

/// What went wrong. New kinds are not a breaking change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TransportErrorKind {
    /// The host name can't be resolved.
    Dns,
    /// No connection. With reqwest also a failed TLS handshake, for example an untrusted
    /// certificate.
    Connect,
    /// TLS failed. Only ureq tells this apart from the rest.
    Tls,
    /// The time was up, for the whole exchange or a part of it.
    Timeout,
    /// The connection broke.
    Io,
    /// reqwest was used outside a tokio runtime.
    NoRuntime,
    /// Anything else. See the source of the [`TransportError`].
    Other,
}

impl TransportError {
    /// For your own transport. The text of `source` must not contain secrets.
    pub fn new(
        kind: TransportErrorKind,
        may_have_been_sent: bool,
        source: impl Into<BoxError>,
    ) -> Self {
        Self {
            kind,
            may_have_been_sent,
            source: Arc::from(source.into()),
        }
    }

    /// What went wrong.
    pub fn kind(&self) -> TransportErrorKind {
        self.kind
    }

    /// False only when the request certainly didn't reach the server. Then it is safe to
    /// repeat it.
    pub fn may_have_been_sent(&self) -> bool {
        self.may_have_been_sent
    }
}

impl fmt::Debug for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TransportError")
            .field("kind", &self.kind)
            .field("may_have_been_sent", &self.may_have_been_sent)
            .field("source", &self.source)
            .finish()
    }
}

/// Prints the causes too, because HTTP libraries hide the useful part in there.
impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut last = self.source.to_string();
        f.write_str(&last)?;
        let mut cause = self.source.source();
        while let Some(error) = cause {
            let text = error.to_string();
            if !last.contains(&text) {
                write!(f, ": {text}")?;
                last = text;
            }
            cause = error.source();
        }
        Ok(())
    }
}

impl std::error::Error for TransportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}

/// An HTTP answer that isn't what the API promises, such as a proxy's 503 page.
#[derive(Clone)]
pub struct HttpError {
    status: u16,
    body: Arc<[u8]>,
    truncated: bool,
}

impl HttpError {
    const MAX_BODY: usize = 64 * 1024;

    /// The HTTP status.
    pub fn status(&self) -> u16 {
        self.status
    }

    /// The first 64 KiB. Printing it is unsafe: it can contain secrets.
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// True when the server sent more than [`body`](Self::body) returns.
    pub fn is_truncated(&self) -> bool {
        self.truncated
    }
}

impl From<&Response> for HttpError {
    fn from(response: &Response) -> Self {
        let body = response.body();
        Self {
            status: response.status(),
            body: body[..body.len().min(Self::MAX_BODY)].into(),
            truncated: response.is_truncated() || body.len() > Self::MAX_BODY,
        }
    }
}

impl fmt::Display for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let more = if self.truncated { "more than " } else { "" };
        let (status, len) = (self.status, self.body.len());
        write!(f, "HTTP {status} with a body of {more}{len} bytes")
    }
}

impl fmt::Debug for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HttpError({self})")
    }
}

impl std::error::Error for HttpError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Limits;

    #[test]
    fn http_error_keeps_64_kib_and_prints_no_body() {
        let limits = Limits {
            error_body: 1 << 20,
            ..Limits::default()
        };
        let body = "secret".repeat(20_000).into_bytes();
        let error = HttpError::from(&Response::from_parts(503, vec![], body, limits));
        assert_eq!(error.status(), 503);
        assert_eq!(error.body().len(), 64 * 1024);
        assert!(error.is_truncated());
        let text = format!("{error} {error:?} {0} {0:?}", Error::Http(error.clone()));
        assert!(text.contains("503") && !text.contains("secret"), "{text}");
    }

    #[test]
    fn transport_error_prints_its_causes_once() {
        #[derive(Debug)]
        struct Outer(std::io::Error);
        impl fmt::Display for Outer {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("could not connect")
            }
        }
        impl std::error::Error for Outer {
            fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
                Some(&self.0)
            }
        }
        let outer = Outer(std::io::Error::other("refused"));
        let error = TransportError::new(TransportErrorKind::Connect, false, outer);
        assert_eq!(error.to_string(), "could not connect: refused");
        let error = TransportError::new(TransportErrorKind::Other, false, "plain");
        assert_eq!(error.to_string(), "plain");
    }
}
