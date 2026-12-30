//! The server, the HTTP stack and the sessions, shared by all clients of one server.

use std::fmt;
use std::sync::{Arc, OnceLock, PoisonError, RwLock};
use std::time::{Duration, Instant};

use crate::http::header_ok;
use crate::locale::Locale;
use crate::origin::{basic_header, origin_of, session_id};
use crate::session::{Logout, Session};
use crate::user_agent::user_agent;
use crate::{
    Api, Error, HttpError, Limits, LogoutEvent, LogoutObserver, Method, Request, Response,
    SessionKind, SessionUse, Transport, TransportError, RELEASES,
};

/// The first release where VI JSON and Automation share a session.
const FIRST_SHARED: &str = "8.0.3.0";
const DROP_TIMEOUT: Duration = Duration::from_secs(5);

/// A connection to one server, for the VIM API and the Automation API.
///
/// Clones share everything, including the sessions. [`close`](Self::close) logs out for all
/// of them. When the last clone goes away without it, the connection tries to log out. With
/// reqwest that only works on a multi-thread tokio runtime.
///
/// # Sessions
///
/// From vCenter 8.0 U3 one session serves both APIs, and any call keeps it alive. Before, each
/// API has a session of its own, and they time out independently: an application that only
/// waits for VIM updates can lose its Automation session.
///
/// A lost session is not renewed, because views, filters and collectors are lost with it. The
/// call that finds out gets the server's error, and then [`login`](Self::login) works again.
#[derive(Clone)]
pub struct Connection(Arc<Inner>);

struct Inner {
    transport: Box<dyn Transport>,
    origin: String,
    user_agent: String,
    locale: Locale,
    /// Both hold the same session if the server shares it.
    automation: RwLock<Arc<Session>>,
    vim: RwLock<Arc<Session>>,
    shares: OnceLock<bool>,
    speaks_json: OnceLock<()>,
}

/// How to log in.
pub struct Credentials {
    username: String,
    password: String,
}

impl Credentials {
    /// A user name such as `administrator@vsphere.local`, and its password.
    pub fn password(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            username: username.into(),
            password: password.into(),
        }
    }
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Credentials")
    }
}

impl fmt::Debug for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Connection")
            .field("origin", &self.0.origin)
            .finish_non_exhaustive()
    }
}

impl Connection {
    /// `vc.example.com`, `vc.example.com:8443` or `https://vc.example.com`. `http` is accepted
    /// only for localhost.
    pub fn builder(server: &str) -> ConnectionBuilder {
        ConnectionBuilder {
            server: server.to_string(),
            transport: None,
            insecure: None,
            app: None,
            locale: None,
            separate_sessions: false,
            sessions: Vec::new(),
        }
    }

    /// Logs in to the Automation API. Does nothing if this connection already has a session
    /// that the API accepts, for example from a VIM login on vCenter 8.0 U3.
    ///
    /// A rejected login is [`Error::Http`] with status 401. The password is not kept. Don't
    /// log in twice at the same time: that can leave a session open on the server.
    pub async fn login(&self, credentials: &Credentials) -> Result<(), Error> {
        let authorization = basic_header(&credentials.username, &credentials.password)?;
        match self.__attach(Api::Automation, SessionKind::Header).await {
            Err(Error::LoginRequired) => {}
            other => return other,
        }
        let session = self.new_session(Api::Automation, SessionKind::Header)?;
        let mut create = request(Method::Post, "/api/session");
        create.headers.push(("authorization", authorization));
        let (response, used) = self
            .send_with(session, Api::Automation, create, Limits::default())
            .await?;
        let id = response.is_success().then(|| parse::<String>(&response));
        let Some(id) = id.flatten().and_then(|id| session_id(&id).ok()) else {
            return Err(Error::Http(HttpError::from(&response)));
        };
        used.set_id(id);
        used.session.set_logout(Logout {
            request: request(Method::Delete, "/api/session"),
            observer: None,
        });
        Ok(())
    }

    /// Whether the server accepts one session for VI JSON and Automation, as vCenter does
    /// from 8.0 U3. Asks the server at most once. SOAP sessions are never shared.
    ///
    /// Always `false` with [`ConnectionBuilder::separate_sessions`].
    pub async fn shares_session(&self) -> Result<bool, Error> {
        if let Some(shares) = self.0.shares.get() {
            return Ok(*shares);
        }
        let offer = &RELEASES[..=position(FIRST_SHARED).unwrap_or(0)];
        // Only digits and dots, so nothing needs escaping.
        let body = format!(r#"{{"api_releases":["{}"]}}"#, offer.join(r#"",""#));
        let response = self.__hello(body).await?;
        let shares = match response.status() {
            200 => match parse::<Hello>(&response).map(|hello| hello.api_release) {
                Some(Some(release)) if offer.contains(&release.as_str()) => Some(true),
                Some(None) => Some(false),
                Some(Some(release)) if release.is_empty() => Some(false),
                _ => None,
            },
            // From a proxy or a busy server. They say nothing about the API.
            407 | 408 | 429 => None,
            400..=499 => Some(false),
            _ => None,
        };
        match shares {
            Some(shares) => Ok(*self.0.shares.get_or_init(|| shares)),
            None => Err(Error::Http(HttpError::from(&response))),
        }
    }

    /// Logs out of every session that was opened here, for all clients of this connection.
    /// Injected sessions stay open.
    ///
    /// Tries all sessions and returns the first error. A second call does nothing.
    pub async fn close(&self) -> Result<(), Error> {
        let mut result = Ok(());
        for api in [Api::Vim, Api::Automation] {
            let Some(mut logout) = self.0.session(api).take_logout() else {
                continue;
            };
            let opened_by = api_of(&logout.request);
            self.0.dress(&mut logout.request, opened_by);
            let observer = logout.observer;
            notify(&observer, LogoutEvent::Request(&logout.request));
            let start = Instant::now();
            let sent = self
                .0
                .transport
                .send(&self.0.origin, logout.request, Limits::default())
                .await;
            notify_result(&observer, &sent, start.elapsed());
            let ended = match sent {
                Ok(response) if response.is_success() => Ok(()),
                Ok(response) => Err(Error::Http(HttpError::from(&response))),
                Err(error) => Err(Error::Transport(error)),
            };
            result = result.and(ended);
        }
        result
    }

    fn new_session(&self, api: Api, kind: SessionKind) -> Result<Arc<Session>, Error> {
        let old = self.0.session(api);
        if old.is_active() && old.kind != kind {
            return Err(OTHER_PROTOCOL);
        }
        let new = Session::new(kind, None);
        let server_shares = self.0.shares.get() == Some(&true);
        for slot in [Api::Automation, Api::Vim] {
            let current = self.0.session(slot);
            // Also a client of the other API that has lost its session, or never had one.
            let joins = server_shares && current.kind == kind && !current.is_active();
            let shared = kind == SessionKind::Header && (joins || Arc::ptr_eq(&current, &old));
            if slot == api || shared {
                self.0.set_session(slot, new.clone());
            }
        }
        Ok(new)
    }

    async fn send_with(
        &self,
        session: Arc<Session>,
        api: Api,
        mut request: Request,
        limits: Limits,
    ) -> Result<(Response, SessionUse), TransportError> {
        let used = session.apply(&mut request);
        self.0.dress(&mut request, api);
        let response = self
            .0
            .transport
            .send(&self.0.origin, request, limits)
            .await?;
        used.learn(&response);
        if api == Api::Automation && response.status() == 401 && self.has_ended(&used, limits).await
        {
            used.reject();
        }
        Ok((response, used))
    }

    /// Asks the server about a session after a 401. That status alone doesn't tell: it can also
    /// mean a wrong password for a guest OS or for a new host.
    async fn has_ended(&self, used: &SessionUse, limits: Limits) -> bool {
        let mut get = request(Method::Get, "/api/session");
        if !used.apply(&mut get) {
            return false;
        }
        self.0.dress(&mut get, Api::Automation);
        let limits = Limits {
            timeout: limits.timeout,
            ..Limits::default()
        };
        let sent = self.0.transport.send(&self.0.origin, get, limits).await;
        sent.is_ok_and(|response| response.status() == 401)
    }
}

/// Not public API. For `vim_rs` and `vc_auto`, and can change in any release.
#[doc(hidden)]
impl Connection {
    /// Makes sure that `api` has a session. Never logs in: that is `LoginRequired`.
    pub async fn __attach(&self, api: Api, kind: SessionKind) -> Result<(), Error> {
        let current = self.0.session(api);
        if current.is_active() {
            return if current.kind == kind {
                Ok(())
            } else {
                Err(OTHER_PROTOCOL)
            };
        }
        let other = self.0.session(match api {
            Api::Automation => Api::Vim,
            Api::Vim => Api::Automation,
        });
        let candidate = kind == SessionKind::Header && other.kind == kind && other.is_active();
        if !candidate || !self.shares_session().await? {
            return Err(Error::LoginRequired);
        }
        self.0.set_session(api, other);
        if api == Api::Vim && self.0.locale.explicit {
            log::warn!(
                "The locale {} doesn't apply to the VIM API, because the session comes from an \
                 Automation login. Log in through the VIM API first to use it there.",
                self.0.locale.vim
            );
        }
        Ok(())
    }

    /// Asks which of the offered releases the server speaks. Without a session: an expired one
    /// could cause a 401, which looks like an old server.
    pub async fn __hello(&self, body: String) -> Result<Response, TransportError> {
        let mut hello = request(Method::Post, "/api/vcenter/system?action=hello");
        hello
            .headers
            .push(("content-type", "application/json".into()));
        hello.body = Some(body.into_bytes());
        self.0.dress(&mut hello, Api::Automation);
        let limits = Limits::default();
        self.0.transport.send(&self.0.origin, hello, limits).await
    }

    /// `https://vc.example.com`, for log lines.
    pub fn __origin(&self) -> &str {
        &self.0.origin
    }

    /// The locale as VIM writes it, and whether the application set it.
    pub fn __locale(&self) -> (&str, bool) {
        (&self.0.locale.vim, self.0.locale.explicit)
    }

    pub async fn __send(
        &self,
        api: Api,
        request: Request,
        limits: Limits,
    ) -> Result<(Response, SessionUse), TransportError> {
        self.send_with(self.0.session(api), api, request, limits)
            .await
    }

    /// Before a VIM login: a new, empty session, in every slot that shares the old one.
    pub fn __start_session(&self, api: Api, kind: SessionKind) -> Result<(), Error> {
        self.new_session(api, kind).map(|_| ())
    }

    /// After a successful VIM login.
    pub fn __set_logout(&self, api: Api, logout: Request, observer: Option<LogoutObserver>) {
        self.0.session(api).set_logout(Logout {
            request: logout,
            observer,
        });
    }

    /// The server has accepted this release.
    pub fn __note_release(&self, release: &str) {
        let _ = self.0.speaks_json.set(());
        // An older release proves nothing, because the application may have chosen it.
        if position(release).is_some_and(|at| Some(at) <= position(FIRST_SHARED)) {
            let _ = self.0.shares.set(true);
        }
    }

    /// Whether a VI JSON client has worked on this connection.
    pub fn __speaks_json(&self) -> bool {
        self.0.speaks_json.get().is_some()
    }

    /// The server said that this session isn't valid.
    pub fn __reject(&self, used: &SessionUse) {
        used.reject();
    }
}

const OTHER_PROTOCOL: Error = Error::Argument {
    name: "session",
    reason: "JSON and SOAP need a connection each",
};

impl Inner {
    fn slot(&self, api: Api) -> &RwLock<Arc<Session>> {
        match api {
            Api::Automation => &self.automation,
            Api::Vim => &self.vim,
        }
    }

    fn session(&self, api: Api) -> Arc<Session> {
        let slot = self.slot(api).read();
        slot.unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn set_session(&self, api: Api, session: Arc<Session>) {
        let slot = self.slot(api).write();
        *slot.unwrap_or_else(PoisonError::into_inner) = session;
    }

    /// Adds what every request carries, except the session.
    fn dress(&self, request: &mut Request, api: Api) {
        let agent = self.user_agent.clone();
        request.headers.push(("user-agent", agent));
        if api == Api::Automation && !request.has_header("accept-language") {
            let locale = self.locale.http.clone();
            request.headers.push(("accept-language", locale));
        }
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        for api in [Api::Vim, Api::Automation] {
            let Some(mut logout) = self.session(api).take_logout() else {
                continue;
            };
            let opened_by = api_of(&logout.request);
            self.dress(&mut logout.request, opened_by);
            let limits = Limits {
                timeout: Some(DROP_TIMEOUT),
                ..Limits::default()
            };
            // The observer hears of it only if it was sent, so it needs a copy.
            let copy = logout.observer.is_some().then(|| logout.request.clone());
            let start = Instant::now();
            let sent = self
                .transport
                .send_on_drop(&self.origin, logout.request, limits);
            match sent {
                Some(result) => {
                    if let Some(request) = &copy {
                        notify(&logout.observer, LogoutEvent::Request(request));
                    }
                    notify_result(&logout.observer, &result, start.elapsed());
                    match result {
                        Ok(response) if response.is_success() => {}
                        Ok(response) => log::warn!("Logout failed: HTTP {}", response.status()),
                        Err(error) => log::warn!("Logout failed: {error}"),
                    }
                }
                None => log::warn!(
                    "Connection dropped with an active session. Call close() to log out. With \
                     reqwest, the destructor can only do that on a multi-thread Tokio runtime."
                ),
            }
        }
    }
}

fn notify(observer: &Option<LogoutObserver>, event: LogoutEvent<'_>) {
    if let Some(observer) = observer {
        observer(event);
    }
}

fn notify_result(
    observer: &Option<LogoutObserver>,
    result: &Result<Response, TransportError>,
    took: Duration,
) {
    notify(
        observer,
        match result {
            Ok(response) => LogoutEvent::Response(response, took),
            Err(error) => LogoutEvent::Failed(error, took),
        },
    );
}

/// A shared session is logged out through the API that opened it.
fn api_of(request: &Request) -> Api {
    if request.target.starts_with("/api/") {
        Api::Automation
    } else {
        Api::Vim
    }
}

/// Newer releases come first. Version numbers are never parsed.
fn position(release: &str) -> Option<usize> {
    RELEASES.iter().position(|known| *known == release)
}

#[derive(miniserde::Deserialize)]
struct Hello {
    api_release: Option<String>,
}

fn parse<T: miniserde::Deserialize>(response: &Response) -> Option<T> {
    let text = std::str::from_utf8(response.body()).ok()?;
    miniserde::json::from_str(text).ok()
}

fn request(method: Method, target: &str) -> Request {
    Request {
        method,
        target: target.to_string(),
        headers: Vec::new(),
        body: None,
    }
}

pub(crate) type DefaultTransport = Result<Box<dyn Transport>, Error>;

/// Builds a [`Connection`].
#[must_use = "a builder does nothing until build()"]
pub struct ConnectionBuilder {
    server: String,
    transport: Option<Box<dyn Transport>>,
    insecure: Option<bool>,
    app: Option<(String, String)>,
    locale: Option<String>,
    separate_sessions: bool,
    sessions: Vec<(Api, String)>,
}

impl fmt::Debug for ConnectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConnectionBuilder")
    }
}

impl ConnectionBuilder {
    /// The HTTP stack. Without it the feature `default-client` provides one.
    pub fn transport(mut self, transport: impl Transport) -> Self {
        self.transport = Some(Box::new(transport));
        self
    }

    /// Accepts any certificate. For the default transport only: your own transport has its
    /// own TLS settings.
    #[cfg(feature = "default-client")]
    pub fn insecure(self, insecure: bool) -> Self {
        self.set_insecure(insecure)
    }

    #[cfg(any(feature = "default-client", feature = "ureq"))]
    pub(crate) fn set_insecure(mut self, insecure: bool) -> Self {
        self.insecure = Some(insecure);
        self
    }

    /// Name and version of your application. vCenter shows them in its list of sessions.
    /// Default: the name of the executable.
    pub fn app_details(mut self, name: &str, version: &str) -> Self {
        self.app = Some((name.to_string(), version.to_string()));
        self
    }

    /// `en`, `en_US` or `en-US`. Default: `en_US`. For both APIs.
    ///
    /// The VIM API takes it only with a VIM login. The Automation API translates only some
    /// answers, mostly those about lifecycle management.
    pub fn locale(mut self, locale: &str) -> Self {
        self.locale = Some(locale.to_string());
        self
    }

    /// Gives each API a session of its own, even if the server could share one. Default: `false`.
    ///
    /// vCenter before 8.0 U3 always works like this. Use it to test that case on a newer one:
    /// each API then needs its own login, and the sessions end independently.
    pub fn separate_sessions(mut self, separate: bool) -> Self {
        self.separate_sessions = separate;
        self
    }

    /// Uses a session that was opened elsewhere. It is never logged out here.
    pub fn session(mut self, api: Api, id: &str) -> Self {
        self.sessions.push((api, id.to_string()));
        self
    }

    /// Checks the arguments. Sends nothing.
    pub fn build(self) -> Result<Connection, Error> {
        self.build_with(default_transport)
    }

    /// `default` gets the origin and whether to accept any certificate.
    pub(crate) fn build_with(
        self,
        default: fn(&str, bool) -> DefaultTransport,
    ) -> Result<Connection, Error> {
        let origin = origin_of(&self.server)?;
        let locale = match &self.locale {
            Some(locale) => Locale::parse(locale)?,
            None => Locale::default(),
        };
        let app = self.app.as_ref();
        let user_agent = user_agent(app.map(|(name, version)| (&**name, &**version)));
        if !header_ok(&user_agent) {
            return Err(Error::Argument {
                name: "app_details",
                reason: "name and version must be visible ASCII",
            });
        }
        let [mut automation, mut vim] = [None, None];
        for (api, id) in &self.sessions {
            let id = Some(session_id(id)?);
            match api {
                Api::Automation => automation = id,
                Api::Vim => vim = id,
            }
        }
        let transport = match (self.transport, self.insecure) {
            (Some(_), Some(_)) => {
                return Err(Error::Argument {
                    name: "insecure",
                    reason: "set it on your own transport instead",
                });
            }
            (Some(transport), None) => transport,
            (None, insecure) => default(&origin, insecure.unwrap_or(false))?,
        };
        let shares = OnceLock::new();
        if self.separate_sessions {
            // As if the server had said so. It is never asked, and nothing changes this later.
            let _ = shares.set(false);
        }
        Ok(Connection(Arc::new(Inner {
            transport,
            origin,
            user_agent,
            locale,
            automation: RwLock::new(Session::new(SessionKind::Header, automation)),
            vim: RwLock::new(Session::new(SessionKind::Header, vim)),
            shares,
            speaks_json: OnceLock::new(),
        })))
    }
}

#[cfg(feature = "default-client")]
fn default_transport(origin: &str, insecure: bool) -> DefaultTransport {
    let mut builder = ::reqwest::Client::builder()
        .tls_danger_accept_invalid_certs(insecure)
        .tls_danger_accept_invalid_hostnames(insecure);
    if origin.starts_with("http://") {
        builder = builder.no_proxy();
    }
    Ok(Box::new(crate::ReqwestTransport::new(builder)?))
}

#[cfg(not(feature = "default-client"))]
fn default_transport(_: &str, _: bool) -> DefaultTransport {
    Err(Error::Argument {
        name: "transport",
        reason: "set a transport, or enable the feature default-client",
    })
}
