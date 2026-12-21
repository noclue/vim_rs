//! Blocking client using ureq.

use std::io::Read;

use ureq::RequestExt;

use super::origin::{basic_header, check_origin, login_allowed, session_header, Auth};
use super::{ApiRelease, Call, Error, Execute, Limits, Method, Request, Response};

/// Blocking client. TLS, proxies and timeouts come from the agent.
#[derive(Clone)]
pub struct UreqClient {
    origin: String,
    auth: Auth,
    agent: ureq::Agent,
    limits: Limits,
    api_release: Option<ApiRelease>,
}

impl std::fmt::Debug for UreqClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UreqClient")
            .field("origin", &self.origin)
            .field("auth", &self.auth)
            .field("limits", &self.limits)
            .field("api_release", &self.api_release)
            .finish()
    }
}

impl UreqClient {
    /// `origin` is `https://host[:port]`. Redirects are never followed.
    ///
    /// ureq verifies Mozilla's bundled certificates, not the operating system's.
    /// For a private vCenter CA, set `root_certs` on the agent's TLS configuration.
    /// ureq's TRACE log is not redacted.
    pub fn new(origin: &str, auth: Auth, agent: ureq::Agent) -> Result<Self, Error> {
        let origin = check_origin(origin)?;
        check_auth(&auth)?;
        Ok(Self {
            origin,
            auth,
            agent,
            limits: Limits::default(),
            api_release: None,
        })
    }

    /// Same agent, different credentials.
    pub fn with_auth(&self, auth: Auth) -> Result<Self, Error> {
        check_auth(&auth)?;
        Ok(Self {
            origin: self.origin.clone(),
            auth,
            agent: self.agent.clone(),
            limits: self.limits,
            api_release: self.api_release.clone(),
        })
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

impl Execute for UreqClient {
    type Output<T: Send + 'static> = Result<T, Error>;

    fn execute<T: Send + 'static>(&self, call: Call<T>) -> Self::Output<T> {
        let (mut request, decoder) = call.into_parts()?;
        if let Some(release) = &self.api_release {
            request.add_api_release(release);
        }
        let response = send_ureq(&self.agent, &self.origin, &self.auth, request, self.limits)?;
        decoder.decode(response)
    }
}

fn send_ureq(
    agent: &ureq::Agent,
    origin: &str,
    auth: &Auth,
    request: Request,
    limits: Limits,
) -> Result<Response, Error> {
    let url = format!("{origin}{}", request.target);
    let mut builder = ureq::http::Request::builder()
        .method(ureq_method(request.method))
        .uri(&url);
    for (name, value) in &request.headers {
        builder = builder.header(*name, value);
    }
    builder = apply_auth(builder, auth, request.method, &request.target)?;
    match request.body {
        Some(body) => run_ureq(agent, origin, builder.body(body), limits),
        None if matches!(request.method, Method::Post | Method::Put | Method::Patch) => {
            run_ureq(agent, origin, builder.body(Vec::<u8>::new()), limits)
        }
        None => run_ureq(agent, origin, builder.body(()), limits),
    }
}

fn run_ureq<B: ureq::AsSendBody>(
    agent: &ureq::Agent,
    origin: &str,
    request: Result<ureq::http::Request<B>, ureq::http::Error>,
    limits: Limits,
) -> Result<Response, Error> {
    let request = request.map_err(|e| Error::Transport(Box::new(e)))?;
    let mut configured = request
        .with_agent(agent)
        .configure()
        .max_redirects(0)
        .http_status_as_error(false);
    if origin.starts_with("http://") {
        configured = configured.proxy(None);
    }
    let mut response = configured
        .run()
        .map_err(|e| Error::Transport(Box::new(e)))?;
    let status = response.status().as_u16();
    let headers = response
        .headers()
        .iter()
        .filter_map(|(name, value)| {
            value
                .to_str()
                .ok()
                .map(|value| (name.as_str().to_string(), value.to_string()))
        })
        .collect();
    let mut out = Response::new(status, headers, limits);
    let mut reader = response.body_mut().as_reader();
    let mut buf = [0u8; 8192];
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| Error::Transport(Box::new(e)))?;
        if n == 0 {
            break;
        }
        if !out.push(&buf[..n]) {
            break;
        }
    }
    Ok(out)
}

fn apply_auth(
    builder: ureq::http::request::Builder,
    auth: &Auth,
    method: Method,
    target: &str,
) -> Result<ureq::http::request::Builder, Error> {
    match auth {
        Auth::Login { username, password } if login_allowed(method, target) => {
            Ok(builder.header("authorization", basic_header(username, password)?))
        }
        Auth::Login { .. } => Ok(builder),
        Auth::Session(session) => {
            Ok(builder.header("vmware-api-session-id", session_header(session)?))
        }
    }
}

fn check_auth(auth: &Auth) -> Result<(), Error> {
    match auth {
        Auth::Login { username, password } => {
            basic_header(username, password)?;
        }
        Auth::Session(session) => {
            session_header(session)?;
        }
    }
    Ok(())
}

fn ureq_method(method: Method) -> ureq::http::Method {
    match method {
        Method::Get => ureq::http::Method::GET,
        Method::Post => ureq::http::Method::POST,
        Method::Put => ureq::http::Method::PUT,
        Method::Patch => ureq::http::Method::PATCH,
        Method::Delete => ureq::http::Method::DELETE,
    }
}
