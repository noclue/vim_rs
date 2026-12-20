//! Async client using reqwest.

use super::origin::{basic_header, check_origin, login_allowed, session_header, Auth};
use super::{BoxError, BoxFuture, Error, Limits, Method, Request, Response, Transport};

/// Async transport. TLS, proxies and timeouts come from the builder.
#[derive(Clone)]
pub struct ReqwestTransport {
    origin: String,
    auth: Auth,
    client: reqwest::Client,
}

impl std::fmt::Debug for ReqwestTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReqwestTransport")
            .field("origin", &self.origin)
            .field("auth", &self.auth)
            .finish()
    }
}

impl ReqwestTransport {
    /// `origin` is `https://host[:port]`. Redirects are never followed.
    /// An `http` origin also disables proxies, so localhost credentials stay local.
    pub fn new(
        origin: &str,
        auth: Auth,
        mut builder: reqwest::ClientBuilder,
    ) -> Result<Self, Error> {
        let origin = check_origin(origin)?;
        builder = builder.redirect(reqwest::redirect::Policy::none());
        if origin.starts_with("http://") {
            builder = builder.no_proxy();
        }
        let client = builder.build().map_err(|e| Error::Transport(Box::new(e)))?;
        check_auth(&auth)?;
        Ok(Self {
            origin,
            auth,
            client,
        })
    }

    /// Same connections, different credentials.
    pub fn with_auth(&self, auth: Auth) -> Result<Self, Error> {
        check_auth(&auth)?;
        Ok(Self {
            origin: self.origin.clone(),
            auth,
            client: self.client.clone(),
        })
    }
}

impl Transport for ReqwestTransport {
    fn send(&self, request: Request, limits: Limits) -> BoxFuture<'_, Result<Response, BoxError>> {
        let origin = self.origin.clone();
        let auth = self.auth.clone();
        let client = self.client.clone();
        Box::pin(async move {
            send_reqwest(&client, &origin, &auth, request, limits)
                .await
                .map_err(box_error)
        })
    }
}

async fn send_reqwest(
    client: &reqwest::Client,
    origin: &str,
    auth: &Auth,
    request: Request,
    limits: Limits,
) -> Result<Response, Error> {
    let url = format!("{origin}{}", request.target);
    let mut builder = client.request(reqwest_method(request.method), url);
    for (name, value) in &request.headers {
        builder = builder.header(*name, value);
    }
    builder = apply_auth(builder, auth, request.method, &request.target)?;
    if let Some(body) = request.body {
        builder = builder.body(body);
    } else if matches!(request.method, Method::Post | Method::Put | Method::Patch) {
        builder = builder.body(Vec::<u8>::new());
    }
    let mut response = builder
        .send()
        .await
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
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|e| Error::Transport(Box::new(e)))?
    {
        if !out.push(&chunk) {
            break;
        }
    }
    Ok(out)
}

fn apply_auth(
    builder: reqwest::RequestBuilder,
    auth: &Auth,
    method: Method,
    target: &str,
) -> Result<reqwest::RequestBuilder, Error> {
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

fn reqwest_method(method: Method) -> reqwest::Method {
    match method {
        Method::Get => reqwest::Method::GET,
        Method::Post => reqwest::Method::POST,
        Method::Put => reqwest::Method::PUT,
        Method::Patch => reqwest::Method::PATCH,
        Method::Delete => reqwest::Method::DELETE,
    }
}

fn box_error(error: Error) -> BoxError {
    match error {
        Error::Transport(inner) => inner,
        other => Box::new(other),
    }
}
