//! Origin and authentication shared by the feature clients.

use std::fmt;

use super::Error;

/// How a client authenticates.
#[non_exhaustive]
#[derive(Clone)]
pub enum Auth {
    /// Sent only with `POST /api/session`.
    Login { username: String, password: String },
    /// Sent with every request as `vmware-api-session-id`.
    Session(String),
}

impl fmt::Debug for Auth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Login { .. } => f.write_str("Login"),
            Self::Session(_) => f.write_str("Session"),
        }
    }
}

/// Check `https://host[:port]` and return it without a trailing slash.
pub fn check_origin(origin: &str) -> Result<String, Error> {
    if origin
        .bytes()
        .any(|b| b.is_ascii_whitespace() || b == b'\\')
    {
        return Err(argument("origin must not contain whitespace or '\\'"));
    }
    let Some((scheme, rest)) = origin.split_once("://") else {
        return Err(argument("origin must be https://host[:port]"));
    };
    if rest.contains('@') || rest.contains('?') || rest.contains('#') {
        return Err(argument(
            "origin must not contain user info, a query or a fragment",
        ));
    }
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    if rest.is_empty() || rest.contains('/') {
        return Err(argument("origin must not contain a path"));
    }
    match scheme {
        "https" => {}
        "http" => {
            let host = host_of(rest);
            if !matches!(host, "localhost" | "127.0.0.1" | "[::1]") {
                return Err(argument(
                    "http is accepted only for localhost, 127.0.0.1 and [::1]",
                ));
            }
        }
        _ => return Err(argument("origin must use https, or http on localhost")),
    }
    if !host_ok(rest) {
        return Err(argument("origin host is invalid"));
    }
    Ok(format!("{scheme}://{rest}"))
}

#[cfg_attr(not(any(feature = "reqwest", feature = "ureq")), allow(dead_code))]
pub(crate) fn login_allowed(method: super::Method, target: &str) -> bool {
    method == super::Method::Post && target.split('?').next() == Some("/api/session")
}

#[cfg_attr(not(any(feature = "reqwest", feature = "ureq")), allow(dead_code))]
pub(crate) fn basic_header(username: &str, password: &str) -> Result<String, Error> {
    if username.contains(':') {
        return Err(Error::Argument {
            name: "username",
            reason: "username must not contain ':'",
        });
    }
    if username.chars().any(char::is_control) || password.chars().any(char::is_control) {
        return Err(Error::Argument {
            name: "authorization",
            reason: "credentials must not contain control characters",
        });
    }
    let raw = format!("{username}:{password}");
    let encoded = match midiserde::with::base64::serialize(&raw.into_bytes()) {
        midiserde::protocol::ser::Fragment::Str(value) => value.into_owned(),
        _ => {
            return Err(Error::Argument {
                name: "authorization",
                reason: "credentials could not be encoded",
            });
        }
    };
    let value = format!("Basic {encoded}");
    if !header_ok(&value) {
        return Err(Error::Argument {
            name: "authorization",
            reason: "header value must be visible ASCII or spaces",
        });
    }
    Ok(value)
}

#[cfg_attr(not(any(feature = "reqwest", feature = "ureq")), allow(dead_code))]
pub(crate) fn session_header(session: &str) -> Result<String, Error> {
    if !header_ok(session) {
        return Err(Error::Argument {
            name: "vmware-api-session-id",
            reason: "header value must be visible ASCII or spaces",
        });
    }
    Ok(session.to_string())
}

fn argument(reason: &'static str) -> Error {
    Error::Argument {
        name: "origin",
        reason,
    }
}

#[cfg_attr(not(any(feature = "reqwest", feature = "ureq")), allow(dead_code))]
fn header_ok(value: &str) -> bool {
    value.bytes().all(|b| (0x20..=0x7e).contains(&b))
}

fn host_of(rest: &str) -> &str {
    if let Some(stripped) = rest.strip_prefix('[') {
        if let Some(end) = stripped.find(']') {
            return &rest[..end + 2];
        }
    }
    rest.split(':').next().unwrap_or(rest)
}

fn host_ok(rest: &str) -> bool {
    if rest.starts_with('[') {
        let Some(end) = rest.find(']') else {
            return false;
        };
        let host = &rest[1..end];
        let port = &rest[end + 1..];
        !host.is_empty()
            && host.bytes().all(|b| b.is_ascii_hexdigit() || b == b':')
            && (port.is_empty() || port.strip_prefix(':').is_some_and(port_ok))
    } else {
        let (host, port) = rest.split_once(':').unwrap_or((rest, ""));
        !host.is_empty()
            && host
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
            && (port.is_empty() || port_ok(port))
    }
}

fn port_ok(port: &str) -> bool {
    !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit())
}
