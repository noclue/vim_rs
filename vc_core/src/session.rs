//! One login on the server, and the requests that carry it.

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};
use std::time::Duration;

use crate::{Request, Response, TransportError};

/// The two APIs of a vCenter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Api {
    /// vSphere Automation API, `/api`.
    Automation,
    /// VIM API as JSON or SOAP, `/sdk`.
    Vim,
}

/// How requests carry the session ID.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionKind {
    /// `vmware-api-session-id`, for Automation and VI JSON.
    Header,
    /// `vmware_soap_session`, for SOAP.
    SoapCookie,
}

/// Sees the logout, which the connection sends itself.
#[doc(hidden)]
pub type LogoutObserver = Arc<dyn Fn(LogoutEvent<'_>) + Send + Sync>;

#[doc(hidden)]
#[derive(Debug)]
pub enum LogoutEvent<'a> {
    Request(&'a Request),
    Response(&'a Response, Duration),
    Failed(&'a TransportError, Duration),
}

/// The session and the ID that a request carried.
#[doc(hidden)]
pub struct SessionUse {
    pub(crate) session: Arc<Session>,
    id: Option<String>,
}

impl fmt::Debug for SessionUse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SessionUse")
    }
}

/// A logout that is ready to be sent.
pub(crate) struct Logout {
    pub request: Request,
    pub observer: Option<LogoutObserver>,
}

const HEADER: &str = "vmware-api-session-id";
const COOKIE: &str = "vmware_soap_session";

pub(crate) struct Session {
    pub kind: SessionKind,
    /// Never locked across an await.
    id: RwLock<Option<String>>,
    /// Present only if we logged in.
    logout: Mutex<Option<Logout>>,
}

impl Session {
    pub fn new(kind: SessionKind, id: Option<String>) -> Arc<Self> {
        Arc::new(Self {
            kind,
            id: RwLock::new(id),
            logout: Mutex::new(None),
        })
    }

    fn id(&self) -> Option<String> {
        let id = self.id.read().unwrap_or_else(PoisonError::into_inner);
        id.clone()
    }

    pub fn is_active(&self) -> bool {
        self.id().is_some()
    }

    /// Changes the ID, unless it is no longer the one that the caller saw. So a late answer
    /// can't revive a closed session or end a newer one.
    fn replace_id(&self, seen: &Option<String>, new: Option<String>) {
        let mut id = self.id.write().unwrap_or_else(PoisonError::into_inner);
        if *id == *seen {
            *id = new;
        }
    }

    /// Puts the session on a request.
    pub fn apply(self: &Arc<Self>, request: &mut Request) -> SessionUse {
        let used = SessionUse {
            session: self.clone(),
            id: self.id(),
        };
        used.apply(request);
        used
    }

    fn logout(&self) -> MutexGuard<'_, Option<Logout>> {
        self.logout.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn set_logout(&self, logout: Logout) {
        *self.logout() = Some(logout);
    }

    /// Returns the logout once, and forgets the session. `None` if there is nothing to log out.
    pub fn take_logout(self: &Arc<Self>) -> Option<Logout> {
        let mut logout = self.logout().take()?;
        let used = self.apply(&mut logout.request);
        used.id.as_ref()?;
        used.reject();
        Some(logout)
    }
}

impl SessionUse {
    /// Puts the same ID on another request. `false` if there was none.
    pub fn apply(&self, request: &mut Request) -> bool {
        let Some(id) = &self.id else {
            return false;
        };
        request.headers.push(match self.session.kind {
            SessionKind::Header => (HEADER, id.clone()),
            SessionKind::SoapCookie => ("cookie", format!("{COOKIE}={id}")),
        });
        true
    }

    /// The server says that this session isn't valid.
    pub fn reject(&self) {
        self.session.replace_id(&self.id, None);
    }

    pub fn set_id(&self, id: String) {
        self.session.replace_id(&self.id, Some(id));
    }

    /// Takes a new session ID from the answer, if there is one.
    pub fn learn(&self, response: &Response) {
        match self.session.kind {
            SessionKind::Header => {
                if let Some(id) = response.header(HEADER).filter(|id| !id.is_empty()) {
                    if response.is_success() {
                        self.set_id(id.to_string());
                    }
                }
            }
            SessionKind::SoapCookie => {
                if let Some(value) = soap_cookie(response.headers()) {
                    let id = (!value.is_empty()).then(|| value.to_string());
                    self.session.replace_id(&self.id, id);
                }
            }
        }
    }
}

/// The value of the last SOAP session cookie, with its quotes.
fn soap_cookie(headers: &[(String, String)]) -> Option<&str> {
    headers.iter().rev().find_map(|(name, value)| {
        if !name.eq_ignore_ascii_case("set-cookie") {
            return None;
        }
        let (name, value) = value.split(';').next()?.split_once('=')?;
        name.trim()
            .eq_ignore_ascii_case(COOKIE)
            .then_some(value.trim())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Limits, Method};

    fn answer(status: u16, headers: &[(&str, &str)]) -> Response {
        let headers = headers
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect();
        Response::new(status, headers, Limits::default())
    }

    fn request() -> Request {
        Request {
            method: Method::Post,
            target: "/sdk".into(),
            headers: vec![],
            body: None,
        }
    }

    #[test]
    fn soap_cookie_rules() {
        let session = Session::new(SessionKind::SoapCookie, None);
        let learn = |headers: &[(&str, &str)]| {
            session.apply(&mut request()).learn(&answer(500, headers));
            session.id()
        };
        assert_eq!(learn(&[("set-cookie", "other=1; Path=/")]), None);
        assert_eq!(
            learn(&[
                ("Set-Cookie", "vmware_soap_session=\"old\"; Path=/"),
                (
                    "set-cookie",
                    "VMware_SOAP_Session=\"ab-c=\"; Path=/; HttpOnly"
                ),
                ("set-cookie", "other=2"),
            ])
            .as_deref(),
            Some("\"ab-c=\"")
        );
        assert_eq!(learn(&[]).as_deref(), Some("\"ab-c=\""));
        let mut next = request();
        session.apply(&mut next);
        let cookie = ("cookie", "vmware_soap_session=\"ab-c=\"".to_string());
        assert_eq!(next.headers, [cookie]);
        assert_eq!(learn(&[("set-cookie", "vmware_soap_session=")]), None);
    }

    #[test]
    fn header_ids_come_from_successful_answers_only() {
        let session = Session::new(SessionKind::Header, None);
        let learn = |status, id| {
            let used = session.apply(&mut request());
            used.learn(&answer(status, &[("VMware-API-Session-ID", id)]));
            session.id()
        };
        assert_eq!(learn(500, "S1"), None);
        assert_eq!(learn(200, "S1").as_deref(), Some("S1"));
        assert_eq!(learn(200, "S2").as_deref(), Some("S2"));
        assert_eq!(learn(200, "").as_deref(), Some("S2"));
    }

    #[test]
    fn a_late_answer_cannot_revive_a_session() {
        let session = Session::new(SessionKind::Header, Some("S1".into()));
        let used = session.apply(&mut request());
        used.reject();
        used.learn(&answer(200, &[(HEADER, "S1")]));
        assert!(!session.is_active());
    }
}
