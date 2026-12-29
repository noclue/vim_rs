//! Async transport using reqwest.

use tokio::runtime::{Handle, RuntimeFlavor};

use crate::{
    BoxFuture, Error, Limits, Method, Request, Response, Transport, TransportError,
    TransportErrorKind,
};

/// Async transport. TLS, proxies and connection limits come from reqwest.
///
/// It needs a tokio runtime. Without one, every request fails with
/// [`TransportErrorKind::NoRuntime`].
///
/// reqwest resolves `.` and `..` segments in the path. `vim_rs` and `vc_auto` never send them.
///
/// reqwest can't switch off its proxy for a single request. For an `http://` origin call
/// `no_proxy()` on your builder, or the proxy sees the password.
#[derive(Clone, Debug)]
pub struct ReqwestTransport(reqwest::Client);

impl ReqwestTransport {
    /// Switches redirects off, because they could carry the session to another host.
    pub fn new(builder: reqwest::ClientBuilder) -> Result<Self, Error> {
        let builder = builder.redirect(reqwest::redirect::Policy::none());
        Ok(Self(builder.build().map_err(convert)?))
    }

    /// Shares an existing client. Its redirect policy must be `Policy::none()`: a redirect
    /// could carry the session to another host.
    pub fn from_client(client: reqwest::Client) -> Self {
        Self(client)
    }
}

impl Transport for ReqwestTransport {
    fn send(
        &self,
        origin: &str,
        request: Request,
        limits: Limits,
    ) -> BoxFuture<'_, Result<Response, TransportError>> {
        let url = format!("{origin}{}", request.target);
        Box::pin(async move {
            if Handle::try_current().is_err() {
                return Err(TransportError::new(
                    TransportErrorKind::NoRuntime,
                    false,
                    "reqwest needs a tokio runtime",
                ));
            }
            self.exchange(url, request, limits).await.map_err(convert)
        })
    }

    fn send_on_drop(
        &self,
        origin: &str,
        request: Request,
        limits: Limits,
    ) -> Option<Result<Response, TransportError>> {
        // `block_in_place` panics on any other runtime.
        let runtime = Handle::try_current()
            .ok()
            .filter(|handle| handle.runtime_flavor() == RuntimeFlavor::MultiThread)?;
        Some(tokio::task::block_in_place(|| {
            runtime.block_on(self.send(origin, request, limits))
        }))
    }
}

impl ReqwestTransport {
    async fn exchange(
        &self,
        url: String,
        request: Request,
        limits: Limits,
    ) -> reqwest::Result<Response> {
        let method = match request.method {
            Method::Get => reqwest::Method::GET,
            Method::Post => reqwest::Method::POST,
            Method::Put => reqwest::Method::PUT,
            Method::Patch => reqwest::Method::PATCH,
            Method::Delete => reqwest::Method::DELETE,
        };
        let mut builder = self.0.request(method, url);
        for (name, value) in &request.headers {
            builder = builder.header(*name, value);
        }
        if let Some(timeout) = limits.timeout {
            builder = builder.timeout(timeout);
        }
        if let Some(body) = request.body {
            builder = builder.body(body);
        } else if matches!(request.method, Method::Post | Method::Put | Method::Patch) {
            builder = builder.body(Vec::new());
        }
        let mut response = builder.send().await?;
        let headers = response
            .headers()
            .iter()
            .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_string())))
            .collect();
        let mut out = Response::new(response.status().as_u16(), headers, limits);
        while let Some(chunk) = response.chunk().await? {
            if !out.push(&chunk) {
                break;
            }
        }
        Ok(out)
    }
}

fn convert(error: reqwest::Error) -> TransportError {
    use TransportErrorKind::*;
    // The URL can contain secrets.
    let error = error.without_url();
    let (kind, may_have_been_sent) = if error.is_builder() {
        (Other, false)
    } else if error.is_timeout() && error.is_connect() {
        (Timeout, false)
    } else if error.is_dns() {
        (Dns, false)
    } else if error.is_connect() {
        (Connect, false)
    } else if error.is_timeout() {
        (Timeout, true)
    } else {
        (Io, true)
    };
    TransportError::new(kind, may_have_been_sent, error)
}
