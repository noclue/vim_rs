//! Blocking transport using ureq.

use std::io::{ErrorKind, Read};

use ureq::RequestExt;

use crate::{
    BlockingTransport, Limits, Method, Request, Response, TransportError, TransportErrorKind,
};

/// Blocking transport. TLS, proxies and timeouts come from the agent.
///
/// Redirects are never followed, and an `http://` origin never uses a proxy.
///
/// ureq verifies Mozilla's bundled certificates, not the operating system's.
/// For a private vCenter CA, set `root_certs` on the agent's TLS configuration.
/// ureq's TRACE log is not redacted.
///
/// Use a separate agent for each connection if anything in your build enables ureq's feature
/// `cookies`: the agent then sends the session cookies of one connection on the other as well.
#[derive(Clone, Debug)]
pub struct UreqTransport(ureq::Agent);

impl UreqTransport {
    /// Uses this agent with its settings for TLS, proxy and timeouts.
    pub fn new(agent: ureq::Agent) -> Self {
        Self(agent)
    }
}

impl BlockingTransport for UreqTransport {
    fn send(
        &self,
        origin: &str,
        request: Request,
        limits: Limits,
    ) -> Result<Response, TransportError> {
        let method = match request.method {
            Method::Get => ureq::http::Method::GET,
            Method::Post => ureq::http::Method::POST,
            Method::Put => ureq::http::Method::PUT,
            Method::Patch => ureq::http::Method::PATCH,
            Method::Delete => ureq::http::Method::DELETE,
        };
        let mut builder = ureq::http::Request::builder()
            .method(method)
            .uri(format!("{origin}{}", request.target));
        for (name, value) in &request.headers {
            builder = builder.header(*name, value);
        }
        let local = origin.starts_with("http://");
        let needs_body = matches!(request.method, Method::Post | Method::Put | Method::Patch);
        match request.body {
            Some(body) => self.exchange(builder.body(body), local, limits),
            None if needs_body => self.exchange(builder.body(Vec::<u8>::new()), local, limits),
            None => self.exchange(builder.body(()), local, limits),
        }
        .map_err(convert)
    }
}

impl UreqTransport {
    fn exchange<B: ureq::AsSendBody>(
        &self,
        request: Result<ureq::http::Request<B>, ureq::http::Error>,
        local: bool,
        limits: Limits,
    ) -> Result<Response, ureq::Error> {
        let mut request = request?
            .with_agent(&self.0)
            .configure()
            .max_redirects(0)
            .http_status_as_error(false);
        if local {
            request = request.proxy(None);
        }
        if limits.timeout.is_some() {
            request = request.timeout_global(limits.timeout);
        }
        let mut response = request.run()?;
        let headers = response
            .headers()
            .iter()
            .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_string())))
            .collect();
        let mut out = Response::new(response.status().as_u16(), headers, limits);
        let mut reader = response.body_mut().as_reader();
        let mut buf = [0u8; 8192];
        loop {
            // Unwraps the error, so that a timeout doesn't look like broken I/O.
            let n = reader.read(&mut buf).map_err(ureq::Error::from)?;
            if n == 0 || !out.push(&buf[..n]) {
                return Ok(out);
            }
        }
    }
}

fn convert(error: ureq::Error) -> TransportError {
    use ureq::Error as E;
    use TransportErrorKind::*;
    let (kind, may_have_been_sent) = match &error {
        E::HostNotFound => (Dns, false),
        E::ConnectionFailed | E::ConnectProxyFailed(_) => (Connect, false),
        E::Io(e) if e.kind() == ErrorKind::ConnectionRefused => (Connect, false),
        // This is how ureq reports a failed handshake, such as an untrusted certificate.
        E::Io(e) if e.get_ref().is_some_and(|e| e.is::<rustls::Error>()) => (Tls, true),
        E::Timeout(ureq::Timeout::Resolve | ureq::Timeout::Connect) => (Timeout, false),
        E::Timeout(_) => (Timeout, true),
        E::BadUri(_)
        | E::Http(_)
        | E::InvalidProxyUrl
        | E::RequireHttpsOnly(_)
        | E::TlsRequired
        | E::Pem(_) => (Other, false),
        E::Tls(_) | E::Rustls(_) => (Tls, true),
        _ => (Io, true),
    };
    // These can contain a URL with credentials.
    let text = match &error {
        E::BadUri(_) => "invalid URL",
        E::InvalidProxyUrl => "invalid proxy URL",
        E::RequireHttpsOnly(_) => "the agent accepts only https",
        E::ConnectProxyFailed(_) => "could not connect through the proxy",
        _ => return TransportError::new(kind, may_have_been_sent, error),
    };
    TransportError::new(kind, may_have_been_sent, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_errors_and_hides_urls() {
        use TransportErrorKind::*;
        let secret = || "https://user:secret@vc".to_string();
        let refused = std::io::Error::from(ErrorKind::ConnectionRefused);
        for (error, kind, sent) in [
            (ureq::Error::HostNotFound, Dns, false),
            (ureq::Error::ConnectionFailed, Connect, false),
            (ureq::Error::Io(refused), Connect, false),
            (ureq::Error::ConnectProxyFailed(secret()), Connect, false),
            (ureq::Error::Timeout(ureq::Timeout::Resolve), Timeout, false),
            (ureq::Error::Timeout(ureq::Timeout::Connect), Timeout, false),
            (ureq::Error::Timeout(ureq::Timeout::Global), Timeout, true),
            (ureq::Error::BadUri(secret()), Other, false),
            (ureq::Error::InvalidProxyUrl, Other, false),
            (ureq::Error::RequireHttpsOnly(secret()), Other, false),
            (ureq::Error::TlsRequired, Other, false),
            (ureq::Error::Tls("x"), Tls, true),
            (ureq::Error::BodyStalled, Io, true),
        ] {
            let error = convert(error);
            let text = format!("{error} {error:?}");
            assert_eq!((error.kind(), error.may_have_been_sent()), (kind, sent));
            assert!(!text.contains("secret"), "{text}");
        }
    }
}
