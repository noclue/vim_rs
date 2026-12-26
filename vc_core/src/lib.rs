//! Shared connection and session handling for the vSphere clients
//! [`vim_rs`](https://docs.rs/vim_rs) (VIM API) and `vc_auto` (Automation API).
//!
//! A [`Connection`] knows the server, the HTTP stack and the sessions. Both clients can use
//! the same one. From vCenter 8.0 U3 they then also share one session.
//!
//! ```no_run
//! # #[cfg(feature = "default-client")]
//! # async fn run() -> Result<(), vc_core::Error> {
//! use vc_core::{Connection, Credentials};
//!
//! let conn = Connection::builder("vc.example.com")
//!     .app_details(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
//!     .build()?;
//! conn.login(&Credentials::password("user", "password")).await?;
//! // Attach clients to `conn` here.
//! conn.close().await?;
//! # Ok(())
//! # }
//! ```
//!
//! # HTTP stacks
//!
//! | Feature | Provides |
//! |---|---|
//! | `default-client` (on by default) | reqwest with its default TLS |
//! | `reqwest` | `ReqwestTransport`, without choosing a TLS library |
//! | `ureq` | `blocking::Connection` and `UreqTransport` |
//! | `blocking` | `blocking::Connection` for your own `BlockingTransport` |
//! | none | your own [`Transport`], or [`sans_io::Outbox`] |
//!
//! An async transport doesn't fit into a blocking connection, or the other way round: that
//! doesn't compile. Types can't stop you from calling the blocking API inside an `async fn`,
//! where it blocks a thread of the runtime. Use tokio's `spawn_blocking` there.

mod connection;
mod error;
mod http;
mod locale;
mod origin;
mod releases;
#[cfg(feature = "reqwest")]
mod reqwest;
mod session;
#[cfg(feature = "ureq")]
mod ureq;
mod user_agent;

#[cfg(feature = "blocking")]
pub mod blocking;
pub mod sans_io;

pub use self::connection::{Connection, ConnectionBuilder, Credentials};
pub use self::error::{Error, HttpError, TransportError, TransportErrorKind};
#[cfg(feature = "blocking")]
pub use self::http::BlockingTransport;
pub use self::http::{
    ApiRelease, BoxError, BoxFuture, Limits, Method, Request, Response, Transport,
};
pub use self::origin::check_origin;
pub use self::releases::RELEASES;
#[cfg(feature = "reqwest")]
pub use self::reqwest::ReqwestTransport;
pub use self::session::Api;
#[doc(hidden)]
pub use self::session::{LogoutEvent, LogoutObserver, SessionKind, SessionUse};
#[cfg(feature = "ureq")]
pub use self::ureq::UreqTransport;

/// Not public API. For `vim_rs` and `vc_auto`, and can change in any release.
#[doc(hidden)]
pub mod __private {
    use std::future::Future;
    use std::pin::pin;
    use std::sync::{Arc, Condvar, Mutex, PoisonError};
    use std::task::{Context, Poll, Wake};

    pub use crate::http::{encode, header_ok};

    /// Not `thread::park`: that could swallow a wake-up meant for the application.
    #[derive(Default)]
    struct Signal {
        woken: Mutex<bool>,
        changed: Condvar,
    }

    impl Wake for Signal {
        fn wake(self: Arc<Self>) {
            *self.woken.lock().unwrap_or_else(PoisonError::into_inner) = true;
            self.changed.notify_one();
        }
    }

    impl Signal {
        fn wait(&self) {
            let mut woken = self.woken.lock().unwrap_or_else(PoisonError::into_inner);
            while !*woken {
                woken = self
                    .changed
                    .wait(woken)
                    .unwrap_or_else(PoisonError::into_inner);
            }
            *woken = false;
        }
    }

    /// Runs a future on this thread, and blocks the thread while the future is pending.
    pub fn wait<F: Future>(future: F) -> F::Output {
        let signal = Arc::new(Signal::default());
        let waker = signal.clone().into();
        let mut cx = Context::from_waker(&waker);
        let mut future = pin!(future);
        loop {
            match future.as_mut().poll(&mut cx) {
                Poll::Ready(output) => return output,
                Poll::Pending => signal.wait(),
            }
        }
    }
}

#[cfg(all(doctest, feature = "default-client", feature = "ureq"))]
#[doc = include_str!("../README.md")]
struct Readme;
