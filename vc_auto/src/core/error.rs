//! One error type for every operation.

use std::fmt;
use std::sync::Arc;

use midiserde::Deserialize;

use crate::api::oauth_2::errors::Error as OauthError;
use crate::api::vapi::std::errors::{error::Type as VapiErrorType, Error as VapiError};
use crate::api::vapi::std::LocalizableMessage;

use vc_core::{HttpError, Response, TransportError};

/// Alias of the vAPI error discriminator.
pub type ErrorType = VapiErrorType;

/// One error type for every operation. New variants are not a breaking change.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Error {
    /// An argument cannot be sent safely. Nothing was sent.
    #[non_exhaustive]
    Argument {
        /// The name of the argument.
        name: &'static str,
        /// Why it can't be sent.
        reason: &'static str,
    },
    /// No usable HTTP response. [`TransportError::may_have_been_sent`] tells whether the
    /// operation may have run.
    Transport(TransportError),
    /// An unexpected answer while the client was created or closed, not from an operation.
    Http(HttpError),
    /// The connection has no session for the Automation API. Call
    /// [`Connection::login`](vc_core::Connection::login) first.
    LoginRequired,
    /// A success status with a body that does not match the model.
    #[non_exhaustive]
    Decode {
        /// The Rust type that the body should have.
        expected: &'static str,
        /// What the server sent.
        response: Response,
    },
    /// A 2xx body longer than [`vc_core::Limits::success_body`]. The operation did run.
    #[non_exhaustive]
    TooLarge {
        /// The HTTP status.
        status: u16,
        /// The limit in bytes.
        limit: usize,
    },
    /// The server answered with a non-2xx status.
    Api(Arc<ApiError>),
}

/// A non-2xx response. Fields are private so it can grow.
pub struct ApiError {
    detail: ErrorDetail,
    response: Response,
}

/// The documented error families. New variants are not a breaking change.
#[non_exhaustive]
pub enum ErrorDetail {
    /// Almost every operation.
    Vapi(VapiError),
    /// Token exchange.
    Oauth(OauthError),
    /// Anything else, such as a proxy's HTML page. See [`ApiError::response`].
    Other,
}

impl ApiError {
    pub(crate) fn new(response: Response) -> Self {
        // The families cannot be confused: vAPI requires `messages`, OAuth `error`.
        let detail = decode_json(&response)
            .map(ErrorDetail::Vapi)
            .or_else(|| decode_json(&response).map(ErrorDetail::Oauth))
            .unwrap_or(ErrorDetail::Other);
        Self { detail, response }
    }

    /// The HTTP status.
    pub fn status(&self) -> u16 {
        self.response.status()
    }

    /// The decoded family. Printing this value can overflow the stack on deeply
    /// nested JSON and can include secrets; match on [`error_type`](Self::error_type)
    /// instead of formatting it.
    pub fn detail(&self) -> &ErrorDetail {
        &self.detail
    }

    /// Status, headers and the body, up to [`vc_core::Limits::error_body`].
    ///
    /// Printing the body is unsafe: it can contain secrets, and deeply nested
    /// JSON can overflow the stack.
    pub fn response(&self) -> &Response {
        &self.response
    }

    /// The kind of error, for example `NotFound`, if the server named one.
    pub fn error_type(&self) -> Option<&ErrorType> {
        match &self.detail {
            ErrorDetail::Vapi(error) => error.error_type.as_ref(),
            _ => None,
        }
    }

    /// Read the body as a specific error model, for example `InvalidArgument`.
    /// Check [`error_type`](Self::error_type) first: many vAPI errors have the
    /// same fields, so a successful decode does not identify the error.
    pub fn decode<T: Deserialize>(&self) -> Option<T> {
        decode_json(&self.response)
    }
}

impl fmt::Debug for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = f.debug_struct("ApiError");
        debug.field("status", &self.status());
        debug.field("error_type", &self.error_type());
        match &self.detail {
            ErrorDetail::Vapi(error) => {
                let messages: Vec<&str> = error.messages.iter().map(text).collect();
                debug.field("messages", &messages);
            }
            ErrorDetail::Oauth(error) => {
                debug.field("error", &error.error);
            }
            ErrorDetail::Other => {}
        }
        debug.field("response", &self.response);
        debug.finish()
    }
}

impl fmt::Debug for ErrorDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorDetail::Vapi(error) => f
                .debug_struct("Vapi")
                .field("error_type", &error.error_type)
                .finish(),
            ErrorDetail::Oauth(error) => f
                .debug_struct("Oauth")
                .field("error_type", &error.error)
                .finish(),
            ErrorDetail::Other => f.write_str("Other"),
        }
    }
}

impl Error {
    /// The error that the server sent, if it is one.
    pub fn api(&self) -> Option<&ApiError> {
        match self {
            Error::Api(error) => Some(error),
            _ => None,
        }
    }

    /// See [`ApiError::error_type`].
    pub fn error_type(&self) -> Option<&ErrorType> {
        self.api()?.error_type()
    }

    /// The HTTP status, if there was an answer.
    pub fn status(&self) -> Option<u16> {
        match self {
            Error::Api(error) => Some(error.status()),
            Error::Decode { response, .. } => Some(response.status()),
            Error::TooLarge { status, .. } => Some(*status),
            Error::Http(error) => Some(error.status()),
            Error::Argument { .. } | Error::Transport(_) | Error::LoginRequired => None,
        }
    }

    /// Status 401: the session has ended, or there is none. Operations that take credentials of
    /// their own, for example for a guest OS or a new host, also answer this when those are wrong.
    pub fn is_not_authenticated(&self) -> bool {
        self.status() == Some(401)
    }

    /// Read an API error body as a specific model. Forwards to [`ApiError::decode`].
    pub fn decode<T: Deserialize>(&self) -> Option<T> {
        self.api()?.decode()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Argument { name, reason } => {
                write!(f, "invalid argument {name}: {reason}")
            }
            Error::Transport(error) => write!(f, "transport error: {error}"),
            Error::Http(error) => write!(f, "unexpected answer: {error}"),
            Error::LoginRequired => f.write_str("the Automation API needs a login of its own"),
            Error::Decode { expected, response } => {
                write!(
                    f,
                    "HTTP {}: body is not a valid {expected}",
                    response.status()
                )
            }
            Error::TooLarge { status, limit } => {
                write!(f, "HTTP {status}: body is longer than {limit} bytes")
            }
            Error::Api(api) => {
                write!(f, "HTTP {}", api.status())?;
                match &api.detail {
                    ErrorDetail::Vapi(error) => {
                        if let Some(kind) = &error.error_type {
                            write!(f, " {kind:?}")?;
                        }
                        for message in &error.messages {
                            write!(f, ": {}", text(message))?;
                        }
                    }
                    ErrorDetail::Oauth(error) => write!(f, " {:?}", error.error)?,
                    ErrorDetail::Other => {}
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Transport(error) => Some(error),
            Error::Http(error) => Some(error),
            _ => None,
        }
    }
}

impl From<TransportError> for Error {
    fn from(error: TransportError) -> Self {
        Self::Transport(error)
    }
}

impl From<vc_core::Error> for Error {
    fn from(error: vc_core::Error) -> Self {
        match error {
            vc_core::Error::Argument { name, reason, .. } => Self::Argument { name, reason },
            vc_core::Error::Transport(error) => Self::Transport(error),
            vc_core::Error::Http(error) => Self::Http(error),
            vc_core::Error::LoginRequired => Self::LoginRequired,
            _ => Self::Argument {
                name: "connection",
                reason: "unknown error of vc_core",
            },
        }
    }
}

/// The server translates into `localized`. `default_message` is always English.
fn text(message: &LocalizableMessage) -> &str {
    message
        .localized
        .as_deref()
        .unwrap_or(&message.default_message)
}

pub(crate) fn decode_json<T: Deserialize>(response: &Response) -> Option<T> {
    midiserde::json::from_str(std::str::from_utf8(response.body()).ok()?).ok()
}

pub(crate) fn decode_json_success<T: Deserialize>(response: &Response) -> Option<T> {
    let text = if response.body().is_empty() {
        "null"
    } else {
        std::str::from_utf8(response.body()).ok()?
    };
    midiserde::json::from_str(text).ok()
}
