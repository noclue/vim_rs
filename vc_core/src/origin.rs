//! Server names and basic authentication.

use base64::prelude::{Engine, BASE64_STANDARD};

use crate::http::header_ok;
use crate::Error;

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

/// `vc.example.com`, `vc.example.com:8443` or a whole origin.
pub(crate) fn origin_of(server: &str) -> Result<String, Error> {
    if server.contains("://") {
        check_origin(server)
    } else {
        check_origin(&format!("https://{server}"))
    }
}

pub(crate) fn basic_header(username: &str, password: &str) -> Result<String, Error> {
    if username.contains(':') {
        return Err(Error::Argument {
            name: "username",
            reason: "username must not contain ':'",
        });
    }
    if username.chars().any(char::is_control) || password.chars().any(char::is_control) {
        return Err(Error::Argument {
            name: "credentials",
            reason: "credentials must not contain control characters",
        });
    }
    let encoded = BASE64_STANDARD.encode(format!("{username}:{password}"));
    Ok(format!("Basic {encoded}"))
}

pub(crate) fn session_id(id: &str) -> Result<String, Error> {
    if id.is_empty() || !header_ok(id) {
        return Err(Error::Argument {
            name: "session",
            reason: "session ID must be visible ASCII and not empty",
        });
    }
    Ok(id.to_string())
}

fn argument(reason: &'static str) -> Error {
    Error::Argument {
        name: "origin",
        reason,
    }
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
                .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))
            && (port.is_empty() || port_ok(port))
    }
}

fn port_ok(port: &str) -> bool {
    !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_origins() {
        for origin in [
            "https://user:pass@vc.example.com",
            "https://vc.example.com/sdk",
            "https://vc.example.com?x=1",
            "https://vc.example.com#frag",
            "https://vc.example.com\\x",
            "https://vc.example.com ",
            "http://vc.example.com",
            "ftp://localhost",
            "vc.example.com",
        ] {
            let result = check_origin(origin);
            assert!(
                matches!(result, Err(Error::Argument { name: "origin", .. })),
                "{origin}"
            );
        }
        for (origin, expected) in [
            ("https://vc.example.com/", "https://vc.example.com"),
            ("https://my_vc.example.com", "https://my_vc.example.com"),
            ("http://localhost", "http://localhost"),
            ("http://127.0.0.1:8080", "http://127.0.0.1:8080"),
            ("http://[::1]", "http://[::1]"),
        ] {
            assert_eq!(check_origin(origin).unwrap(), expected);
        }
    }

    #[test]
    fn a_server_name_means_https() {
        for (server, expected) in [
            ("vc.example.com", "https://vc.example.com"),
            ("vc.example.com:8443", "https://vc.example.com:8443"),
            ("https://vc.example.com", "https://vc.example.com"),
            ("[::1]:443", "https://[::1]:443"),
        ] {
            assert_eq!(origin_of(server).unwrap(), expected);
        }
        for server in ["", "vc.example.com/sdk", "user@vc", "http://vc.example.com"] {
            assert!(origin_of(server).is_err(), "{server:?}");
        }
    }

    #[test]
    fn basic_authentication() {
        assert_eq!(
            basic_header("admin", "p\u{e4}ssw\u{f6}rd").unwrap(),
            "Basic YWRtaW46cMOkc3N3w7ZyZA=="
        );
        assert!(basic_header("ad:min", "x").is_err());
        assert!(basic_header("admin", "sec\nret").is_err());
    }
}
