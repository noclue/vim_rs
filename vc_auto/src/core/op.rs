//! Request builder used only by generated code.

use std::borrow::Cow;

use midiserde::protocol::ser::{Fragment, Map};
use midiserde::{Deserialize, Serialize};

use super::{ApiRelease, Call, Decoder, Error, Method, Request, Response};

/// Start an operation. `template` is the spec path without the `/api` prefix.
pub(crate) fn op<'a>(method: Method, template: &'static str) -> Op<'a> {
    Op {
        method,
        rest: template,
        target: String::from("/api"),
        query: Vec::new(),
        headers: Vec::new(),
        fields: None,
        body: None,
        form: false,
        error: None,
    }
}

/// Request builder used inside generated methods. Applications never see it.
pub(crate) struct Op<'a> {
    method: Method,
    rest: &'static str,
    target: String,
    query: Vec<(String, String)>,
    headers: Vec<(&'static str, String)>,
    fields: Option<Vec<(&'static str, &'a dyn Serialize)>>,
    body: Option<Vec<u8>>,
    form: bool,
    error: Option<Error>,
}

impl<'a> Op<'a> {
    /// Fill the next `{placeholder}` with one encoded path segment.
    pub(crate) fn path(mut self, value: &dyn Serialize) -> Self {
        if self.error.is_some() {
            return self;
        }
        match scalar_text(value) {
            Ok(text) => {
                if text.is_empty() || text == "." || text == ".." {
                    self.error = Some(Error::Argument {
                        name: "path",
                        reason: "path value is empty, '.' or '..'",
                    });
                    return self;
                }
                let Some(open) = self.rest.find('{') else {
                    self.error = Some(Error::Argument {
                        name: "path",
                        reason: "path template has no remaining placeholder",
                    });
                    return self;
                };
                let Some(close) = self.rest[open..].find('}').map(|i| open + i) else {
                    self.error = Some(Error::Argument {
                        name: "path",
                        reason: "path template has no remaining placeholder",
                    });
                    return self;
                };
                self.target.push_str(&self.rest[..open]);
                encode(&mut self.target, &text);
                self.rest = &self.rest[close + 1..];
            }
            Err(reason) => {
                self.error = Some(Error::Argument {
                    name: "path",
                    reason,
                });
            }
        }
        self
    }

    /// OpenAPI `style: form, explode: true`. `None` and empty lists add nothing,
    /// lists repeat the key, objects contribute their own member names.
    pub(crate) fn query(mut self, name: &str, value: &dyn Serialize) -> Self {
        if self.error.is_some() {
            return self;
        }
        push_query(&mut self.query, name, value);
        self
    }

    pub(crate) fn header(mut self, name: &'static str, value: &dyn Serialize) -> Self {
        if self.error.is_some() {
            return self;
        }
        match value.begin() {
            Fragment::Null => {}
            _ => match scalar_text(value) {
                Ok(text) => {
                    if !header_value_ok(&text) {
                        self.error = Some(Error::Argument {
                            name,
                            reason: "header value must be visible ASCII or spaces",
                        });
                    } else {
                        self.headers.push((name, text));
                    }
                }
                Err(reason) => {
                    self.error = Some(Error::Argument { name, reason });
                }
            },
        }
        self
    }

    /// Body described by a named schema. `None` sends no body.
    pub(crate) fn body(mut self, value: &dyn Serialize) -> Self {
        if self.error.is_some() {
            return self;
        }
        if !matches!(value.begin(), Fragment::Null) {
            self.body = Some(midiserde::json::to_string(value).into_bytes());
        }
        self
    }

    /// One member of an inline request object. `None` members are omitted.
    pub(crate) fn field(mut self, name: &'static str, value: &'a dyn Serialize) -> Self {
        if self.error.is_some() {
            return self;
        }
        self.fields.get_or_insert_with(Vec::new).push((name, value));
        self
    }

    /// Form-encoded body. Encoding matches a query string, including `%20`.
    pub(crate) fn form(mut self, value: &dyn Serialize) -> Self {
        if self.error.is_some() {
            return self;
        }
        let mut pairs = Vec::new();
        push_query(&mut pairs, "", value);
        // `push_query` on a map uses member names; a leading empty name is unused.
        let mut encoded = String::new();
        for (i, (name, val)) in pairs.iter().enumerate() {
            if i > 0 {
                encoded.push('&');
            }
            encode(&mut encoded, name);
            encoded.push('=');
            encode(&mut encoded, val);
        }
        self.body = Some(encoded.into_bytes());
        self.form = true;
        self
    }

    /// Finish an operation that returns JSON.
    pub(crate) fn json<T: Deserialize>(self) -> Call<T> {
        self.finish(|response| {
            super::error::decode_json_success(&response).ok_or(Error::Decode {
                expected: std::any::type_name::<T>(),
                response: response.for_error(),
            })
        })
    }

    /// Finish an operation without a response body.
    pub(crate) fn empty(self) -> Call<()> {
        self.finish(|_| Ok(()))
    }

    fn finish<T>(mut self, decode: fn(Response) -> Result<T, Error>) -> Call<T> {
        if let Some(error) = self.error {
            return Call {
                request: Err(error),
                decoder: Decoder(decode),
            };
        }
        self.target.push_str(self.rest);
        let mut separator = if self.target.contains('?') { '&' } else { '?' };
        for (name, value) in &self.query {
            self.target.push(separator);
            encode(&mut self.target, name);
            self.target.push('=');
            encode(&mut self.target, value);
            separator = '&';
        }
        let body = match &self.fields {
            Some(fields) => {
                let encoded = midiserde::json::to_string(&Fields(fields));
                if encoded == "{}" {
                    None
                } else {
                    Some(encoded.into_bytes())
                }
            }
            None => self.body,
        };
        if body.is_some() {
            let content_type = if self.form {
                "application/x-www-form-urlencoded"
            } else {
                "application/json"
            };
            self.headers.push(("content-type", content_type.into()));
        }
        Call {
            request: Ok(Request {
                method: self.method,
                target: self.target,
                headers: self.headers,
                body,
            }),
            decoder: Decoder(decode),
        }
    }
}

struct Fields<'a>(&'a [(&'static str, &'a dyn Serialize)]);

impl Serialize for Fields<'_> {
    fn begin(&self) -> Fragment<'_> {
        struct Iter<'a>(std::slice::Iter<'a, (&'static str, &'a dyn Serialize)>);
        impl Map for Iter<'_> {
            fn next(&mut self) -> Option<(Cow<'_, str>, &dyn Serialize)> {
                loop {
                    let (name, value) = self.0.next()?;
                    if !matches!(value.begin(), Fragment::Null) {
                        return Some((Cow::Borrowed(name), *value));
                    }
                }
            }
        }
        Fragment::Map(Box::new(Iter(self.0.iter())))
    }
}

fn push_query(out: &mut Vec<(String, String)>, name: &str, value: &dyn Serialize) {
    match value.begin() {
        Fragment::Null => {}
        Fragment::Bool(v) => out.push((name.to_owned(), v.to_string())),
        Fragment::Str(v) => out.push((name.to_owned(), v.into_owned())),
        Fragment::U64(v) => out.push((name.to_owned(), v.to_string())),
        Fragment::I64(v) => out.push((name.to_owned(), v.to_string())),
        Fragment::F64(v) => out.push((name.to_owned(), v.to_string())),
        Fragment::Seq(mut items) => {
            while let Some(item) = items.next() {
                push_query(out, name, item);
            }
        }
        Fragment::Map(mut members) => {
            while let Some((key, member)) = members.next() {
                push_query(out, &key, member);
            }
        }
    }
}

fn scalar_text(value: &dyn Serialize) -> Result<String, &'static str> {
    match value.begin() {
        Fragment::Bool(v) => Ok(v.to_string()),
        Fragment::Str(v) => Ok(v.into_owned()),
        Fragment::U64(v) => Ok(v.to_string()),
        Fragment::I64(v) => Ok(v.to_string()),
        Fragment::Null => Err("value is null"),
        Fragment::F64(_) => Err("floating-point values are not allowed"),
        Fragment::Seq(_) => Err("list values are not allowed"),
        Fragment::Map(_) => Err("object values are not allowed"),
    }
}

fn header_value_ok(value: &str) -> bool {
    value.bytes().all(|b| (0x20..=0x7e).contains(&b))
}

impl Request {
    /// Appends `api_release=<release>` to the query, unless the target already has an
    /// `api_release` parameter. vCenter reserves this name on every operation.
    pub fn add_api_release(&mut self, release: &ApiRelease) {
        if query_has_api_release(&self.target) {
            return;
        }
        self.target
            .push(if self.target.contains('?') { '&' } else { '?' });
        self.target.push_str("api_release=");
        encode(&mut self.target, release.as_str());
    }
}

/// The name of a query segment is the text before `=`, or the whole segment when
/// it has no `=`. Generated targets have no fragment.
fn query_has_api_release(target: &str) -> bool {
    let Some((_, query)) = target.split_once('?') else {
        return false;
    };
    query.split('&').any(|segment| {
        let name = match segment.split_once('=') {
            Some((name, _)) => name,
            None => segment,
        };
        name == "api_release"
    })
}

pub(crate) fn encode(out: &mut String, text: &str) {
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{ApiRelease, Method, Request};

    fn request(target: &str) -> Request {
        Request {
            method: Method::Get,
            target: target.to_string(),
            headers: Vec::new(),
            body: None,
        }
    }

    #[test]
    fn add_api_release_appends_unless_the_name_is_already_present() {
        let release = ApiRelease::new("8.0.3.0").unwrap();

        let mut plain = request("/api/cis/tagging/category");
        plain.add_api_release(&release);
        assert_eq!(
            plain.target,
            "/api/cis/tagging/category?api_release=8.0.3.0"
        );

        let mut action = request("/api/vcenter/system?action=hello");
        action.add_api_release(&release);
        assert_eq!(
            action.target,
            "/api/vcenter/system?action=hello&api_release=8.0.3.0"
        );

        let mut existing = request("/api/x?foo=1&api_release=9.0");
        existing.add_api_release(&release);
        assert_eq!(existing.target, "/api/x?foo=1&api_release=9.0");

        let mut bare = request("/api/x?api_release");
        bare.add_api_release(&release);
        assert_eq!(bare.target, "/api/x?api_release");

        let mut prefixed = request("/api/x?xapi_release=1");
        prefixed.add_api_release(&release);
        assert_eq!(prefixed.target, "/api/x?xapi_release=1&api_release=8.0.3.0");

        let mut value = request("/api/x?foo=api_release");
        value.add_api_release(&release);
        assert_eq!(value.target, "/api/x?foo=api_release&api_release=8.0.3.0");
    }
}
