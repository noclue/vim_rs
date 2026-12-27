//! The blocking [`Connection`], for ureq or your own [`BlockingTransport`].

use crate::__private::wait;
use crate::connection::{self, DefaultTransport};
use crate::{
    Api, BlockingTransport, BoxFuture, Credentials, Error, Limits, Request, Response, Transport,
    TransportError,
};

/// Like [`crate::Connection`], but its calls block the thread.
///
/// Don't use it inside an `async fn`.
#[derive(Clone, Debug)]
pub struct Connection(crate::Connection);

impl Connection {
    /// See [`crate::Connection::builder`].
    pub fn builder(server: &str) -> ConnectionBuilder {
        ConnectionBuilder(crate::Connection::builder(server))
    }

    /// See [`crate::Connection::login`].
    pub fn login(&self, credentials: &Credentials) -> Result<(), Error> {
        wait(self.0.login(credentials))
    }

    /// See [`crate::Connection::shares_session`].
    pub fn shares_session(&self) -> Result<bool, Error> {
        wait(self.0.shares_session())
    }

    /// See [`crate::Connection::close`].
    pub fn close(&self) -> Result<(), Error> {
        wait(self.0.close())
    }

    /// Not public API. For `vim_rs` and `vc_auto`, and can change in any release.
    #[doc(hidden)]
    pub fn __inner(&self) -> &crate::Connection {
        &self.0
    }
}

/// Builds a [`Connection`].
#[derive(Debug)]
#[must_use = "a builder does nothing until build()"]
pub struct ConnectionBuilder(connection::ConnectionBuilder);

impl ConnectionBuilder {
    /// The HTTP stack. Without it the feature `ureq` provides one.
    pub fn transport(self, transport: impl BlockingTransport) -> Self {
        Self(self.0.transport(Ready(transport)))
    }

    /// Accepts any certificate. For the default transport only: your own transport has its
    /// own TLS settings.
    #[cfg(feature = "ureq")]
    pub fn insecure(self, insecure: bool) -> Self {
        Self(self.0.set_insecure(insecure))
    }

    /// See [`crate::ConnectionBuilder::app_details`].
    pub fn app_details(self, name: &str, version: &str) -> Self {
        Self(self.0.app_details(name, version))
    }

    /// See [`crate::ConnectionBuilder::locale`].
    pub fn locale(self, locale: &str) -> Self {
        Self(self.0.locale(locale))
    }

    /// See [`crate::ConnectionBuilder::separate_sessions`].
    pub fn separate_sessions(self, separate: bool) -> Self {
        Self(self.0.separate_sessions(separate))
    }

    /// See [`crate::ConnectionBuilder::session`].
    pub fn session(self, api: Api, id: &str) -> Self {
        Self(self.0.session(api, id))
    }

    /// See [`crate::ConnectionBuilder::build`].
    pub fn build(self) -> Result<Connection, Error> {
        self.0.build_with(default_transport).map(Connection)
    }
}

/// Blocks when it is polled, so its futures are always ready.
struct Ready<T>(T);

impl<T: BlockingTransport> Transport for Ready<T> {
    fn send(
        &self,
        origin: &str,
        request: Request,
        limits: Limits,
    ) -> BoxFuture<'_, Result<Response, TransportError>> {
        let origin = origin.to_string();
        Box::pin(async move { self.0.send(&origin, request, limits) })
    }

    fn send_on_drop(
        &self,
        origin: &str,
        request: Request,
        limits: Limits,
    ) -> Option<Result<Response, TransportError>> {
        Some(self.0.send(origin, request, limits))
    }
}

#[cfg(feature = "ureq")]
fn default_transport(_: &str, insecure: bool) -> DefaultTransport {
    let tls = ::ureq::tls::TlsConfig::builder().disable_verification(insecure);
    let config = ::ureq::Agent::config_builder().tls_config(tls.build());
    let agent = config.build().new_agent();
    Ok(Box::new(Ready(crate::UreqTransport::new(agent))))
}

#[cfg(not(feature = "ureq"))]
fn default_transport(_: &str, _: bool) -> DefaultTransport {
    Err(Error::Argument {
        name: "transport",
        reason: "set a transport, or enable the feature ureq",
    })
}
