use std::sync::Arc;

use bytes::Bytes;
use miniserde::Serialize;
use vc_core::__private::wait;
use vc_core::BlockingTransport;

use super::{Connection, ConnectionBuilder};
#[cfg(feature = "xml")]
use crate::core::client::TransportMode;
use crate::core::client::{
    self, Error, PropertyValue, Result, Transport, VimClient, VimClientHandle, WireLoggingMode,
};
use crate::types::structs::{ManagedObjectReference, ServiceContent};

/// Like [`crate::core::Client`], but its calls block the thread.
///
/// Clones are cheap and share the session. When the last user of the connection is dropped
/// without [`Self::close`], it logs out.
#[derive(Clone)]
pub struct Client {
    inner: Arc<client::Client>,
    connection: Connection,
}

impl Client {
    /// See [`crate::core::Client::from_connection`].
    pub fn from_connection(connection: &Connection) -> Result<Self> {
        ClientBuilder::from_connection(connection).build()
    }

    /// See [`crate::core::Client::connection`].
    pub fn connection(&self) -> Connection {
        self.connection.clone()
    }

    /// See [`crate::core::Client::service_content`].
    pub fn service_content(&self) -> &ServiceContent {
        self.inner.service_content()
    }

    /// See [`crate::core::Client::api_release`].
    pub fn api_release(&self) -> String {
        self.inner.api_release()
    }

    /// Whether this client uses JSON or SOAP.
    pub fn transport(&self) -> Transport {
        self.inner.transport()
    }

    /// See [`crate::core::Client::fetch_property`].
    pub fn fetch_property<T>(&self, obj: ManagedObjectReference, property: &str) -> Result<T>
    where
        T: miniserde::Deserialize + 'static,
    {
        wait(self.inner.fetch_property(obj, property))
    }

    /// See [`crate::core::Client::close`].
    pub fn close(&self) -> Result<()> {
        wait(self.inner.close())
    }

    // The calls that the generated bindings make. This is where blocking starts: everything
    // above is plain code, everything below is shared with the async client.

    pub(crate) fn invoke(
        &self,
        svc: &str,
        mo_type: &str,
        mo_id: &str,
        method_name: &str,
        params: Option<&(dyn Serialize + Send + Sync)>,
    ) -> Result<Bytes> {
        wait(self.inner.invoke(svc, mo_type, mo_id, method_name, params))
    }

    pub(crate) fn invoke_optional(
        &self,
        svc: &str,
        mo_type: &str,
        mo_id: &str,
        method_name: &str,
        params: Option<&(dyn Serialize + Send + Sync)>,
    ) -> Result<Option<Bytes>> {
        let call = self
            .inner
            .invoke_optional(svc, mo_type, mo_id, method_name, params);
        wait(call)
    }

    pub(crate) fn invoke_void(
        &self,
        svc: &str,
        mo_type: &str,
        mo_id: &str,
        method_name: &str,
        params: Option<&(dyn Serialize + Send + Sync)>,
    ) -> Result<()> {
        wait(
            self.inner
                .invoke_void(svc, mo_type, mo_id, method_name, params),
        )
    }

    pub(crate) fn fetch_property_raw(
        &self,
        svc: &str,
        mo_type: &str,
        mo_id: &str,
        property: &str,
    ) -> Result<Option<PropertyValue>> {
        wait(self.inner.fetch_property_raw(svc, mo_type, mo_id, property))
    }

    /// Never public: the async bindings would accept it.
    pub(crate) fn handle(&self) -> VimClientHandle {
        self.inner.clone()
    }
}

type HttpSetting = Box<dyn FnOnce(ConnectionBuilder) -> ConnectionBuilder + Send + Sync>;

/// Like [`crate::core::ClientBuilder`], but creates a blocking [`Client`].
pub struct ClientBuilder {
    base: Base,
    http: Option<HttpSetting>,
    /// A setting that a given connection already has.
    misplaced: Option<&'static str>,
    /// Everything that isn't about the connection.
    settings: client::ClientBuilder,
}

enum Base {
    New(ConnectionBuilder),
    Existing(Connection),
}

impl ClientBuilder {
    /// See [`crate::core::ClientBuilder::new`].
    ///
    /// With the feature `ureq`, [`Self::build`] creates the HTTP client. Without it, set one
    /// with [`Self::http_transport`].
    pub fn new(server_address: &str) -> Self {
        Self {
            base: Base::New(Connection::builder(server_address)),
            http: None,
            misplaced: None,
            settings: client::ClientBuilder::new(server_address),
        }
    }

    /// See [`crate::core::ClientBuilder::from_connection`].
    pub fn from_connection(connection: &Connection) -> Self {
        Self {
            base: Base::Existing(connection.clone()),
            http: None,
            misplaced: None,
            settings: client::ClientBuilder::from_connection(connection.__inner()),
        }
    }

    fn connection(
        mut self,
        name: &'static str,
        set: impl FnOnce(ConnectionBuilder) -> ConnectionBuilder,
    ) -> Self {
        match self.base {
            Base::New(builder) => self.base = Base::New(set(builder)),
            Base::Existing(_) => self.misplaced = Some(name),
        }
        self
    }

    fn http(mut self, name: &'static str, http: HttpSetting) -> Self {
        self.http = Some(http);
        self.connection(name, |builder| builder)
    }

    fn settings(
        mut self,
        set: impl FnOnce(client::ClientBuilder) -> client::ClientBuilder,
    ) -> Self {
        self.settings = set(self.settings);
        self
    }

    /// Use your own agent, with its TLS and proxy settings. Replaces an earlier
    /// [`Self::insecure`] or [`Self::http_transport`].
    ///
    /// ureq trusts Mozilla's certificates, not those of the operating system. If your vCenter
    /// has a certificate of a private CA, set that CA with `root_certs` of ureq's `TlsConfig`.
    ///
    /// Use a separate agent for each connection if anything in your build enables ureq's feature
    /// `cookies`. The agent then also sends the cookies it has stored, and with them the session
    /// of another connection. By default, each client has its own agent.
    #[cfg(feature = "ureq")]
    pub fn agent(self, agent: ureq::Agent) -> Self {
        let transport = vc_core::UreqTransport::new(agent);
        self.http("agent", Box::new(|b| b.transport(transport)))
    }

    /// Use another HTTP stack. Replaces an earlier `agent` or `insecure`.
    pub fn http_transport(self, transport: impl BlockingTransport) -> Self {
        self.http("http_transport", Box::new(|b| b.transport(transport)))
    }

    /// Allow invalid TLS certificates and hostnames. Replaces an earlier [`Self::agent`] or
    /// [`Self::http_transport`].
    #[cfg(feature = "ureq")]
    pub fn insecure(self, insecure: bool) -> Self {
        if insecure {
            log::warn!("!!! WARNING !!! Insecure mode enabled. TLS certificate and hostname verification is disabled. !!! WARNING !!!");
        }
        self.http("insecure", Box::new(move |b| b.insecure(insecure)))
    }

    /// See [`crate::core::ClientBuilder::app_details`].
    pub fn app_details(self, app_name: &str, app_version: &str) -> Self {
        self.connection("app_details", |b| b.app_details(app_name, app_version))
    }

    /// See [`crate::core::ClientBuilder::locale`].
    pub fn locale(self, locale: &str) -> Self {
        self.connection("locale", |b| b.locale(locale))
    }

    /// See [`crate::core::ClientBuilder::basic_authn`].
    pub fn basic_authn(self, user_name: &str, password: &str) -> Self {
        self.settings(|s| s.basic_authn(user_name, password))
    }

    /// See [`crate::core::ClientBuilder::api_release`].
    pub fn api_release(self, api_release: &str) -> Self {
        self.settings(|s| s.api_release(api_release))
    }

    /// See [`crate::core::ClientBuilder::compatible_api_releases`].
    pub fn compatible_api_releases(self, releases: Vec<&str>) -> Self {
        self.settings(|s| s.compatible_api_releases(releases))
    }

    /// See [`crate::core::ClientBuilder::transport`].
    #[cfg(feature = "xml")]
    pub fn transport(self, mode: TransportMode) -> Self {
        self.settings(|s| s.transport(mode))
    }

    /// See [`crate::core::ClientBuilder::wire_logging`].
    pub fn wire_logging(self, mode: WireLoggingMode) -> Self {
        self.settings(|s| s.wire_logging(mode))
    }

    /// See [`crate::core::ClientBuilder::build`].
    pub fn build(self) -> Result<Client> {
        if let Some(name) = self.misplaced {
            return Err(Error::InvalidArgument(format!(
                "{name}: set it on the connection instead"
            )));
        }
        let (connection, is_new) = match self.base {
            Base::New(builder) => {
                let builder = match self.http {
                    Some(set) => set(builder),
                    None => builder,
                };
                (builder.build()?, true)
            }
            Base::Existing(connection) => (connection, false),
        };
        let settings = self.settings.on_connection(connection.__inner(), is_new);
        Ok(Client {
            inner: wait(settings.build())?,
            connection,
        })
    }
}
