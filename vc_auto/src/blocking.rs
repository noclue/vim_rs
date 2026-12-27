//! The blocking client, for ureq or your own [`BlockingTransport`]. The operations are the same
//! as for the async client, but return their result directly.
//!
//! ```no_run
//! # #[cfg(feature = "ureq")]
//! # fn run() -> Result<(), vc_auto::Error> {
//! use vc_auto::api::cis::tagging::Category;
//! use vc_auto::blocking::{Client, Connection};
//! use vc_auto::Credentials;
//!
//! let conn = Connection::builder("vc.example.com").build()?;
//! conn.login(&Credentials::password("user", "password"))?;
//! let client = Client::from_connection(&conn)?;
//! for id in Category::new(&client).list()? {
//!     println!("{id}");
//! }
//! client.close()?;
//! # Ok(())
//! # }
//! ```
//!
//! Don't use it inside an `async fn`: it blocks the thread.

use std::fmt;

use vc_core::__private::wait;
use vc_core::{Api, ApiRelease, Limits, SessionKind};

pub use vc_core::blocking::{Connection, ConnectionBuilder};
pub use vc_core::BlockingTransport;

use crate::core::Options;
use crate::{Call, Error, Execute};

/// Like [`crate::Client`], but its calls block the thread.
#[derive(Clone)]
pub struct Client {
    connection: Connection,
    options: Options,
}

impl Client {
    /// See [`crate::Client::from_connection`].
    pub fn from_connection(connection: &Connection) -> Result<Self, Error> {
        let inner = connection.__inner();
        wait(inner.__attach(Api::Automation, SessionKind::Header))?;
        Ok(Self {
            connection: connection.clone(),
            options: Options::default(),
        })
    }

    /// See [`crate::Client::connection`].
    pub fn connection(&self) -> Connection {
        self.connection.clone()
    }

    /// Logs out, for all clients of the connection. See [`crate::Connection::close`].
    pub fn close(&self) -> Result<(), Error> {
        Ok(self.connection.close()?)
    }

    /// See [`crate::Client::with_limits`].
    pub fn with_limits(mut self, limits: Limits) -> Self {
        self.options.limits = limits;
        self
    }

    /// See [`crate::Client::with_api_release`].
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
    type Output<T: Send + 'static> = Result<T, Error>;

    fn execute<T: Send + 'static>(&self, call: Call<T>) -> Self::Output<T> {
        wait(self.options.execute(self.connection.__inner(), call))
    }
}
