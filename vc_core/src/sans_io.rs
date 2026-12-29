//! Your own I/O: for FFI, simulators and custom event loops.
//!
//! An [`Outbox`] is a transport that only collects requests. A [`Flow`] runs an async
//! operation step by step, without a runtime.
//!
//! ```
//! use vc_core::sans_io::{Flow, Outbox};
//! use vc_core::{Connection, Credentials, Response};
//!
//! # fn main() -> Result<(), vc_core::Error> {
//! let outbox = Outbox::new();
//! let conn = Connection::builder("vc.example.com")
//!     .transport(outbox.clone())
//!     .build()?;
//! let credentials = Credentials::password("user", "password");
//! let mut flow = Flow::new(conn.login(&credentials));
//! loop {
//!     if let Some(result) = flow.step() {
//!         result?;
//!         break;
//!     }
//!     for out in outbox.take_requests() {
//!         // Send `out.request` to `out.origin` here.
//!         let body = br#""session-id""#.to_vec();
//!         let answer = Response::from_parts(201, vec![], body, out.limits);
//!         outbox.reply(out.id, Ok(answer));
//!     }
//! }
//! # Ok(())
//! # }
//! ```

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Waker};

use crate::{BoxFuture, Limits, Request, Response, Transport, TransportError};

type Reply = Result<Response, TransportError>;

/// Names one request of an [`Outbox`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RequestId(u64);

/// A request to send.
#[derive(Clone, Debug)]
pub struct Outgoing {
    /// To pass to [`Outbox::reply`].
    pub id: RequestId,
    /// `https://host[:port]`, to put before `request.target`.
    pub origin: String,
    /// What to send.
    pub request: Request,
    /// How much of the answer to read, and how long to wait.
    pub limits: Limits,
}

/// A [`Transport`] without I/O. Clones share their requests.
///
/// See [`Transport`] for what the code that sends the requests must do.
#[derive(Clone, Default)]
pub struct Outbox(Arc<Mutex<State>>);

#[derive(Default)]
struct State {
    last_id: u64,
    outgoing: Vec<Outgoing>,
    waiting: HashMap<RequestId, Slot>,
}

#[derive(Default)]
struct Slot {
    reply: Option<Reply>,
    waker: Option<Waker>,
}

impl std::fmt::Debug for Outbox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Outbox")
    }
}

impl Outbox {
    /// An outbox without requests.
    pub fn new() -> Self {
        Self::default()
    }

    /// The requests that were made since the last call.
    pub fn take_requests(&self) -> Vec<Outgoing> {
        std::mem::take(&mut self.lock().outgoing)
    }

    /// Answers a request. Replies may come in any order.
    ///
    /// `false` if nobody waits for this reply any more.
    pub fn reply(&self, id: RequestId, reply: Reply) -> bool {
        let waker = {
            let mut state = self.lock();
            let Some(slot) = state.waiting.get_mut(&id) else {
                return false;
            };
            slot.reply = Some(reply);
            slot.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
        true
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Transport for Outbox {
    fn send(&self, origin: &str, request: Request, limits: Limits) -> BoxFuture<'_, Reply> {
        let origin = origin.to_string();
        Box::pin(async move {
            let id = {
                let mut state = self.lock();
                state.last_id += 1;
                let id = RequestId(state.last_id);
                state.waiting.insert(id, Slot::default());
                state.outgoing.push(Outgoing {
                    id,
                    origin,
                    request,
                    limits,
                });
                id
            };
            Waiting { outbox: self, id }.await
        })
    }
}

struct Waiting<'a> {
    outbox: &'a Outbox,
    id: RequestId,
}

impl Future for Waiting<'_> {
    type Output = Reply;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Reply> {
        let mut state = self.outbox.lock();
        let slot = state.waiting.entry(self.id).or_default();
        match slot.reply.take() {
            Some(reply) => Poll::Ready(reply),
            None => {
                slot.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// Also runs when the operation is cancelled. Then the request may not be taken yet.
impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        let mut state = self.outbox.lock();
        state.waiting.remove(&self.id);
        state.outgoing.retain(|out| out.id != self.id);
    }
}

/// An async operation that runs step by step. Dropping it cancels the operation.
///
/// Only for operations that wait for nothing but an [`Outbox`]. Nothing wakes a flow, so call
/// [`step`](Self::step) after each reply.
pub struct Flow<'a, T>(Option<BoxFuture<'a, T>>);

impl<'a, T> Flow<'a, T> {
    /// Wraps an operation. It starts with the first [`step`](Self::step).
    pub fn new(future: impl Future<Output = T> + Send + 'a) -> Self {
        Self(Some(Box::pin(future)))
    }

    /// Runs until the operation needs a reply (`None`) or ends (`Some`).
    ///
    /// # Panics
    ///
    /// If called again after `Some`.
    pub fn step(&mut self) -> Option<T> {
        let future = self.0.as_mut().expect("Flow::step called after it ended");
        match future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        {
            Poll::Ready(output) => {
                self.0 = None;
                Some(output)
            }
            Poll::Pending => None,
        }
    }
}

impl<T> std::fmt::Debug for Flow<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Flow")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Method, TransportErrorKind};

    async fn get(outbox: &Outbox, target: &str) -> Vec<u8> {
        let request = Request {
            method: Method::Get,
            target: target.into(),
            headers: vec![],
            body: None,
        };
        let sent = outbox.send("https://vc", request, Limits::default()).await;
        sent.unwrap().into_body()
    }

    fn echo(out: &Outgoing) -> Reply {
        let body = out.request.target.clone().into_bytes();
        Ok(Response::from_parts(200, vec![], body, out.limits))
    }

    #[test]
    fn replies_in_any_order() {
        let outbox = Outbox::new();
        let mut a = Flow::new(get(&outbox, "/a"));
        let mut b = Flow::new(get(&outbox, "/b"));
        assert!(a.step().is_none() && b.step().is_none());
        let requests = outbox.take_requests();
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0].origin, "https://vc");
        assert!(outbox.reply(requests[1].id, echo(&requests[1])));
        assert!(a.step().is_none());
        assert_eq!(b.step().unwrap(), b"/b");
        assert!(outbox.reply(requests[0].id, echo(&requests[0])));
        assert_eq!(a.step().unwrap(), b"/a");
        assert!(!outbox.reply(requests[0].id, echo(&requests[0])));
    }

    #[test]
    fn a_dropped_flow_takes_its_requests_along() {
        let outbox = Outbox::new();
        let mut flow = Flow::new(get(&outbox, "/a"));
        flow.step();
        drop(flow);
        assert!(outbox.take_requests().is_empty());

        let mut flow = Flow::new(get(&outbox, "/b"));
        flow.step();
        let requests = outbox.take_requests();
        drop(flow);
        let error = TransportError::new(TransportErrorKind::Other, false, "x");
        assert!(!outbox.reply(requests[0].id, Err(error)));
    }

    #[test]
    #[should_panic(expected = "Flow::step called after it ended")]
    fn a_finished_flow_panics_clearly() {
        let mut flow = Flow::new(async {});
        assert!(flow.step().is_some());
        flow.step();
    }

    #[test]
    fn wait_is_woken_from_another_thread() {
        let outbox = Outbox::new();
        let peer = outbox.clone();
        let thread = std::thread::spawn(move || loop {
            if let Some(out) = peer.take_requests().first() {
                std::thread::sleep(std::time::Duration::from_millis(20));
                return peer.reply(out.id, echo(out));
            }
            std::thread::yield_now();
        });
        assert_eq!(crate::__private::wait(get(&outbox, "/a")), b"/a");
        assert!(thread.join().unwrap());
    }
}
