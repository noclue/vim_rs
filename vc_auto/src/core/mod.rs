//! Handwritten runtime. No I/O here: clients are injected through [`Execute`].

mod error;
mod op;

use std::fmt;

use vc_core::{Api, ApiRelease, BoxFuture, Connection, Limits, Request, Response, SessionKind};

pub use error::{ApiError, Error, ErrorDetail, ErrorType};
pub(crate) use op::op;
pub use vc_core::Method;

/// What a client does with a [`Call`], and what its caller gets back.
///
/// The output is the client's choice: a future, a plain `Result`, or the call itself.
///
/// If you send calls yourself, also see [`vc_core::Transport`] for what sending must observe.
/// In addition, you add the session: the header `vmware-api-session-id` on every request but
/// `POST /api/session`, which uses basic authentication.
pub trait Execute: Clone {
    /// What the caller of an operation gets.
    type Output<T: Send + 'static>;
    /// Runs one operation.
    fn execute<T: Send + 'static>(&self, call: Call<T>) -> Self::Output<T>;
}

/// The default, async client. The HTTP library does not show in its type.
///
/// Clones and other clients of the same connection share its session.
#[derive(Clone)]
pub struct Client {
    connection: Connection,
    options: Options,
}

/// The settings that the async and the blocking client share.
#[derive(Clone, Default)]
pub(crate) struct Options {
    pub limits: Limits,
    pub api_release: Option<ApiRelease>,
}

impl Client {
    /// Uses the connection's session, also one from a VIM login if the server shares it. To
    /// find that out it may send one request.
    ///
    /// [`Error::LoginRequired`] means that there is no session for the Automation API. Call
    /// [`Connection::login`] first.
    pub async fn from_connection(connection: &Connection) -> Result<Self, Error> {
        connection
            .__attach(Api::Automation, SessionKind::Header)
            .await?;
        Ok(Self {
            connection: connection.clone(),
            options: Options::default(),
        })
    }

    /// The connection, for example to attach a `vim_rs` client.
    pub fn connection(&self) -> Connection {
        self.connection.clone()
    }

    /// Logs out, for all clients of the connection. See [`Connection::close`].
    pub async fn close(&self) -> Result<(), Error> {
        Ok(self.connection.close().await?)
    }

    /// Limits the size of each answer and the time to wait for it.
    pub fn with_limits(mut self, limits: Limits) -> Self {
        self.options.limits = limits;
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
        self.options.api_release = Some(release);
        self
    }
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.options.debug(&self.connection, f)
    }
}

impl Execute for Client {
    type Output<T: Send + 'static> = BoxFuture<'static, Result<T, Error>>;

    /// Nothing is sent until the future is first polled.
    /// Dropping the future after that doesn't undo the operation on the server.
    fn execute<T: Send + 'static>(&self, call: Call<T>) -> Self::Output<T> {
        let Self {
            connection,
            options,
        } = self.clone();
        Box::pin(async move { options.execute(&connection, call).await })
    }
}

impl Options {
    pub(crate) async fn execute<T>(
        &self,
        connection: &Connection,
        call: Call<T>,
    ) -> Result<T, Error> {
        let (mut request, decoder) = call.into_parts()?;
        if let Some(release) = &self.api_release {
            request.add_api_release(release);
        }
        let sent = connection.__send(Api::Automation, request, self.limits);
        decoder.decode(sent.await?.0)
    }

    pub(crate) fn debug(
        &self,
        connection: &dyn fmt::Debug,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.debug_struct("Client")
            .field("connection", connection)
            .field("limits", &self.limits)
            .field("api_release", &self.api_release)
            .finish()
    }
}

/// No client at all: every operation returns its [`Call`].
#[derive(Clone, Copy, Debug, Default)]
pub struct SansIo;

impl Execute for SansIo {
    type Output<T: Send + 'static> = Call<T>;

    fn execute<T: Send + 'static>(&self, call: Call<T>) -> Call<T> {
        call
    }
}

/// One API operation as plain data: an encoded request and its decoder.
#[must_use = "a call does nothing until a client executes it"]
pub struct Call<T> {
    request: Result<Request, Error>,
    decoder: Decoder<T>,
}

impl<T> Call<T> {
    /// The encoded request, or why it can't be sent.
    pub fn request(&self) -> Result<&Request, &Error> {
        self.request.as_ref()
    }

    /// The request to send, and the decoder for its answer.
    pub fn into_parts(self) -> Result<(Request, Decoder<T>), Error> {
        Ok((self.request?, self.decoder))
    }
}

/// Turns the response to one [`Call`] into its result.
pub struct Decoder<T>(fn(Response) -> Result<T, Error>);

impl<T> Decoder<T> {
    /// Reads the answer: the result, or the error that the server sent.
    pub fn decode(self, response: Response) -> Result<T, Error> {
        if !response.is_success() {
            Err(Error::Api(ApiError::new(response).into()))
        } else if response.is_truncated() {
            Err(Error::TooLarge {
                status: response.status(),
                limit: response.limits().success_body,
            })
        } else {
            (self.0)(response)
        }
    }
}
