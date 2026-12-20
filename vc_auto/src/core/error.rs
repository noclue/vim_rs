//! One error type for every operation.

use std::fmt;

use midiserde::Deserialize;

use crate::bindings::oauth_2::errors::Error as OauthError;
use crate::bindings::vapi::std::errors::{error::Type as VapiErrorType, Error as VapiError};

use super::{BoxError, Response};

/// Alias of the vAPI error discriminator.
pub type ErrorType = VapiErrorType;

/// One error type for every operation. New variants are not a breaking change.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// An argument cannot be sent safely. Nothing was sent.
    #[non_exhaustive]
    Argument {
        name: &'static str,
        reason: &'static str,
    },
    /// No usable HTTP response. The operation may or may not have run.
    Transport(BoxError),
    /// A success status with a body that does not match the model.
    #[non_exhaustive]
    Decode {
        expected: &'static str,
        response: Response,
    },
    /// A 2xx body longer than [`super::Limits::success_body`]. The operation did run.
    #[non_exhaustive]
    TooLarge { status: u16, limit: usize },
    /// The server answered with a non-2xx status.
    Api(Box<ApiError>),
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

    pub fn status(&self) -> u16 {
        self.response.status()
    }

    /// The decoded family. Printing this value can overflow the stack on deeply
    /// nested JSON and can include secrets; match on [`error_type`](Self::error_type)
    /// instead of formatting it.
    pub fn detail(&self) -> &ErrorDetail {
        &self.detail
    }

    /// Status, headers and the body, up to [`super::Limits::error_body`].
    ///
    /// Printing the body is unsafe: it can contain secrets, and deeply nested
    /// JSON can overflow the stack.
    pub fn response(&self) -> &Response {
        &self.response
    }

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
                let messages: Vec<&str> = error
                    .messages
                    .iter()
                    .map(|message| message.default_message.as_str())
                    .collect();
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
    pub fn api(&self) -> Option<&ApiError> {
        match self {
            Error::Api(error) => Some(error),
            _ => None,
        }
    }

    pub fn error_type(&self) -> Option<&ErrorType> {
        self.api()?.error_type()
    }

    pub fn status(&self) -> Option<u16> {
        match self {
            Error::Api(error) => Some(error.status()),
            Error::Decode { response, .. } => Some(response.status()),
            Error::TooLarge { status, .. } => Some(*status),
            Error::Argument { .. } | Error::Transport(_) => None,
        }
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
                            write!(f, ": {}", message.default_message)?;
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
            Error::Transport(error) => Some(error.as_ref()),
            _ => None,
        }
    }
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
