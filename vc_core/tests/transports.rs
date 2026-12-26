//! The HTTP adapters against a local socket.
#![cfg(any(feature = "reqwest", feature = "ureq"))]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use vc_core::{Limits, Method, Request, Response, TransportError, TransportErrorKind};

type Outcome = Result<Response, TransportError>;

/// What the server does after it has read a request.
#[derive(Clone, Copy)]
enum Reply {
    Text(&'static str),
    /// Never stops sending.
    Endless(&'static str),
    /// Sends this and then nothing, but keeps the connection open.
    Stall(&'static str),
    Hangup,
    /// Answers the first bytes, whatever they are.
    Blurt(&'static str),
}

const OK: Reply = Reply::Text("HTTP/1.1 200 OK\r\nX-Test: yes\r\ncontent-length: 2\r\n\r\nok");

struct Server {
    origin: String,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Server {
    fn start(reply: Reply) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(vec![]));
        let sink = seen.clone();
        // Ends with the test process.
        thread::spawn(move || {
            for stream in listener.incoming() {
                let sink = sink.clone();
                thread::spawn(move || serve(stream.unwrap(), reply, &sink));
            }
        });
        Self { origin, seen }
    }

    fn seen(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }
}

fn serve(mut stream: TcpStream, reply: Reply, seen: &Mutex<Vec<String>>) {
    if let Reply::Blurt(text) = reply {
        let _ = stream.read(&mut [0; 1024]);
        let _ = stream.write_all(text.as_bytes());
        return;
    }
    let Some(request) = read_request(&mut stream) else {
        return;
    };
    seen.lock().unwrap().push(request);
    match reply {
        Reply::Text(text) => {
            let _ = stream.write_all(text.as_bytes());
        }
        Reply::Endless(head) => {
            let _ = stream.write_all(head.as_bytes());
            while stream.write_all(&[b'x'; 1024]).is_ok() {}
        }
        Reply::Stall(text) => {
            let _ = stream.write_all(text.as_bytes());
            thread::sleep(Duration::from_secs(10));
        }
        Reply::Hangup | Reply::Blurt(_) => {}
    }
}

/// Head and body, with the head in lower case.
fn read_request(stream: &mut TcpStream) -> Option<String> {
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut data = Vec::new();
    let end = loop {
        let mut buf = [0; 1024];
        let n = stream.read(&mut buf).ok().filter(|n| *n > 0)?;
        data.extend_from_slice(&buf[..n]);
        if let Some(at) = data.windows(4).position(|w| w == b"\r\n\r\n") {
            break at + 4;
        }
    };
    let head = String::from_utf8(data[..end].to_vec()).unwrap();
    let (line, headers) = head.split_once("\r\n").unwrap();
    let headers = headers.to_lowercase();
    let length = headers
        .lines()
        .find_map(|line| line.strip_prefix("content-length:"))
        .map_or(0, |value| value.trim().parse().unwrap());
    while data.len() < end + length {
        let mut buf = [0; 1024];
        let n = stream.read(&mut buf).ok().filter(|n| *n > 0)?;
        data.extend_from_slice(&buf[..n]);
    }
    let body = String::from_utf8(data[end..].to_vec()).unwrap();
    Some(format!("{line}\r\n{headers}{body}"))
}

fn request(method: Method, target: &str, body: Option<&str>) -> Request {
    Request {
        method,
        target: target.into(),
        headers: vec![("x-own", "1".into())],
        body: body.map(|body| body.as_bytes().to_vec()),
    }
}

fn get() -> Request {
    request(Method::Get, "/api/x", None)
}

fn limits(timeout: Option<u64>) -> Limits {
    let mut limits = Limits::default();
    limits.timeout = timeout.map(Duration::from_millis);
    limits
}

/// The same checks for both adapters.
struct Adapter {
    send: fn(&str, Request, Limits) -> Outcome,
    /// How a failed TLS handshake looks.
    tls: (TransportErrorKind, bool),
}

impl Adapter {
    fn check(&self) {
        self.moves_bytes();
        self.returns_every_status();
        self.stops_at_the_limit();
        self.maps_errors();
    }

    fn moves_bytes(&self) {
        let server = Server::start(OK);
        // The target must arrive unchanged.
        let target = "/api/a%2Fb/%20c/d?x=%7Bid%7D&y=a+b";
        for (method, name) in [
            (Method::Get, "GET"),
            (Method::Post, "POST"),
            (Method::Put, "PUT"),
            (Method::Patch, "PATCH"),
            (Method::Delete, "DELETE"),
        ] {
            for body in [None, Some("{\"a\":1}")] {
                let request = request(method, target, body);
                let answer = (self.send)(&server.origin, request, limits(None)).unwrap();
                assert_eq!(answer.status(), 200);
                assert_eq!(answer.header("x-test"), Some("yes"));
                assert_eq!(answer.body(), b"ok");
                let seen = server.seen().pop().unwrap();
                let line = format!("{name} {target} HTTP/1.1\r\n");
                assert!(seen.starts_with(&line), "{seen}");
                assert!(seen.contains("x-own: 1\r\n"), "{seen}");
                assert!(seen.ends_with(body.unwrap_or("\r\n\r\n")), "{seen}");
                assert!(!seen.contains("transfer-encoding"), "{seen}");
            }
        }
    }

    fn returns_every_status(&self) {
        let elsewhere = Server::start(OK);
        let redirect = format!(
            "HTTP/1.1 302 Found\r\nlocation: {}/x\r\ncontent-length: 0\r\n\r\n",
            elsewhere.origin
        );
        let error = "HTTP/1.1 503 Busy\r\ncontent-length: 4\r\n\r\nbusy";
        for (text, status, body) in [(redirect.leak() as &str, 302, ""), (error, 503, "busy")] {
            let server = Server::start(Reply::Text(text));
            let answer = (self.send)(&server.origin, get(), limits(None)).unwrap();
            assert_eq!(answer.status(), status);
            assert_eq!(answer.body(), body.as_bytes());
            assert_eq!(server.seen().len(), 1);
        }
        assert!(elsewhere.seen().is_empty());
    }

    fn stops_at_the_limit(&self) {
        for (head, kept) in [
            ("HTTP/1.1 500 Error\r\n\r\n", 100),
            ("HTTP/1.1 200 OK\r\n\r\n", 200),
        ] {
            let server = Server::start(Reply::Endless(head));
            let mut limits = limits(None);
            (limits.error_body, limits.success_body) = (100, 200);
            let answer = (self.send)(&server.origin, get(), limits).unwrap();
            assert_eq!(answer.body().len(), kept);
            assert!(answer.is_truncated());
        }
    }

    fn maps_errors(&self) {
        use TransportErrorKind::*;
        // Nobody listens on this port any more.
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr();
        let refused = format!("http://{}", port.unwrap());
        let plain = Server::start(Reply::Blurt("not TLS")).origin;
        let half = "HTTP/1.1 200 OK\r\ncontent-length: 9\r\n\r\nhalf";
        let start = |reply| Server::start(reply).origin;
        for (case, origin, timeout, expected) in [
            ("refused", refused, None, (Connect, false)),
            ("slow", start(Reply::Stall("")), Some(200), (Timeout, true)),
            (
                "slow body",
                start(Reply::Stall(half)),
                Some(200),
                (Timeout, true),
            ),
            ("hangup", start(Reply::Hangup), None, (Io, true)),
            ("cut body", start(Reply::Text(half)), None, (Io, true)),
            ("no TLS", plain.replace("http:", "https:"), None, self.tls),
        ] {
            let mut secret = get();
            secret.target = "/api/x?token=secret".into();
            let error = (self.send)(&origin, secret, limits(timeout)).unwrap_err();
            let got = (error.kind(), error.may_have_been_sent());
            assert_eq!(got, expected, "{case}: {error:?}");
            assert!(std::error::Error::source(&error).is_some());
            let text = format!("{error} {error:?}");
            assert!(!text.contains("secret"), "{case}: {text}");
        }
        let mut bad = get();
        bad.headers.push(("x-bad", "a\nb".into()));
        let error = (self.send)(&start(OK), bad, limits(None)).unwrap_err();
        assert_eq!((error.kind(), error.may_have_been_sent()), (Other, false));
    }
}

#[cfg(any(feature = "default-client", feature = "ureq"))]
/// Runs one test again in a process that has a proxy in its environment.
fn with_proxy(test: &str, body: impl FnOnce(&str)) {
    if let Ok(origin) = std::env::var("VC_CORE_TEST_ORIGIN") {
        return body(&origin);
    }
    let (server, proxy) = (Server::start(OK), Server::start(OK));
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test])
        .env("VC_CORE_TEST_ORIGIN", &server.origin)
        .envs(["HTTP_PROXY", "http_proxy", "ALL_PROXY"].map(|name| (name, &proxy.origin)))
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .status();
    assert!(status.unwrap().success());
    assert!(proxy.seen().is_empty());
    assert_eq!(server.seen().len(), 1);
}

#[cfg(feature = "reqwest")]
mod with_reqwest {
    use super::*;
    use vc_core::{Api, Connection, ReqwestTransport, Transport};

    fn transport() -> ReqwestTransport {
        ReqwestTransport::new(reqwest::Client::builder().no_proxy()).unwrap()
    }

    fn send(origin: &str, request: Request, limits: Limits) -> Outcome {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        runtime.block_on(transport().send(origin, request, limits))
    }

    #[test]
    fn adapter() {
        Adapter {
            send,
            tls: (TransportErrorKind::Connect, false),
        }
        .check();
    }

    #[test]
    fn needs_a_runtime() {
        let transport = transport();
        let sent = transport.send("http://localhost:1", get(), limits(None));
        let error = vc_core::__private::wait(sent).unwrap_err();
        assert_eq!(error.kind(), TransportErrorKind::NoRuntime);
        assert!(!error.may_have_been_sent());
    }

    /// Drops a connection that has something to log out.
    async fn drop_connection(origin: &str) {
        let conn = Connection::builder(origin)
            .transport(transport())
            .session(Api::Vim, "S1")
            .build()
            .unwrap();
        conn.__set_logout(Api::Vim, request(Method::Post, "/logout", None), None);
        drop(conn);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn drop_logs_out_on_a_multi_thread_runtime() {
        let server = Server::start(OK);
        drop_connection(&server.origin).await;
        let seen = server.seen();
        assert!(seen[0].contains("vmware-api-session-id: s1"), "{seen:?}");
    }

    #[tokio::test]
    async fn drop_only_warns_on_a_current_thread_runtime() {
        let server = Server::start(OK);
        drop_connection(&server.origin).await;
        assert!(server.seen().is_empty());
    }

    #[test]
    #[cfg(feature = "default-client")]
    fn the_default_client_uses_no_proxy_for_localhost() {
        let name = "with_reqwest::the_default_client_uses_no_proxy_for_localhost";
        with_proxy(name, |origin| {
            let conn = Connection::builder(origin).build().unwrap();
            let runtime = tokio::runtime::Runtime::new().unwrap();
            let sent = runtime.block_on(conn.__send(Api::Vim, get(), limits(None)));
            assert_eq!(sent.unwrap().0.status(), 200);
        });
    }
}

#[cfg(feature = "ureq")]
mod with_ureq {
    use super::*;
    use vc_core::blocking::Connection;
    use vc_core::{Api, BlockingTransport, Credentials, Error, UreqTransport};

    fn send(origin: &str, request: Request, limits: Limits) -> Outcome {
        UreqTransport::new(ureq::Agent::new_with_defaults()).send(origin, request, limits)
    }

    #[test]
    fn adapter() {
        Adapter {
            send,
            tls: (TransportErrorKind::Tls, true),
        }
        .check();
    }

    #[test]
    fn blocking_connection_logs_in_and_out() {
        let session = "HTTP/1.1 201 Created\r\ncontent-length: 4\r\n\r\n\"S1\"";
        let server = Server::start(Reply::Text(session));
        let conn = Connection::builder(&server.origin).build().unwrap();
        conn.login(&Credentials::password("user", "secret"))
            .unwrap();
        // The destructor logs out too.
        drop(conn);
        let seen = server.seen();
        assert_eq!(seen.len(), 2);
        assert!(seen[0].starts_with("POST /api/session "), "{seen:?}");
        assert!(seen[1].starts_with("DELETE /api/session "), "{seen:?}");
        assert!(seen[1].contains("vmware-api-session-id: s1"), "{seen:?}");
    }

    #[test]
    fn insecure_is_for_the_default_transport() {
        assert!(Connection::builder("vc").insecure(true).build().is_ok());
        let own = UreqTransport::new(ureq::Agent::new_with_defaults());
        let result = Connection::builder("vc")
            .transport(own)
            .insecure(true)
            .build();
        assert!(matches!(
            result,
            Err(Error::Argument {
                name: "insecure",
                ..
            })
        ));
    }

    #[test]
    fn uses_no_proxy_for_localhost() {
        with_proxy("with_ureq::uses_no_proxy_for_localhost", |origin| {
            let conn = Connection::builder(origin).build().unwrap();
            let sent = conn.__inner().__send(Api::Vim, get(), limits(None));
            assert_eq!(vc_core::__private::wait(sent).unwrap().0.status(), 200);
        });
    }
}
