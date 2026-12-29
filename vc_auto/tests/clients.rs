//! Shared client checks against a local socket.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use vc_auto::api::cis::tagging::Category;
use vc_auto::api::esx::hosts::software::connection_spec::AuthenticationType;
use vc_auto::api::esx::hosts::software::ConnectionSpec;
use vc_auto::api::esx::hosts::Software as HostSoftware;
use vc_auto::api::vcenter::system::HelloSpec;
use vc_auto::api::vcenter::utilization::connections::ListOptions;
use vc_auto::api::vcenter::utilization::Connections;
use vc_auto::api::vcenter::System;
use vc_auto::{blocking, Api, ApiRelease, Client, Connection, Credentials, Error};

const CATEGORY: &str = r#"{"id":"cat/1","name":"os","description":"Guest OS","cardinality":"SINGLE","associable_types":[],"used_by":[]}"#;
const NOT_FOUND: &str =
    r#"{"error_type":"NOT_FOUND","messages":[{"id":"x","default_message":"gone","args":[]}]}"#;

#[derive(Clone, Debug, Default)]
struct Recorded {
    method: String,
    target: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

struct Server {
    origin: String,
    recorded: Arc<Mutex<Vec<Recorded>>>,
    stop: Arc<AtomicBool>,
}

impl Server {
    fn start(handler: impl Fn(&Recorded) -> Reply + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let recorded_thread = recorded.clone();
        let stop_thread = stop.clone();
        let handler = Arc::new(handler);
        thread::spawn(move || {
            while !stop_thread.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        if stop_thread.load(Ordering::SeqCst) {
                            break;
                        }
                        let recorded = recorded_thread.clone();
                        let handler = handler.clone();
                        thread::spawn(move || serve(stream, recorded, handler));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            origin,
            recorded,
            stop,
        }
    }

    fn requests(&self) -> Vec<Recorded> {
        self.recorded.lock().unwrap().clone()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let addr = self.origin.trim_start_matches("http://");
        let _ = TcpStream::connect(addr);
    }
}

enum Reply {
    Http { status: u16, body: String },
    Redirect { location: String },
    Endless,
}

fn serve(
    mut stream: TcpStream,
    recorded: Arc<Mutex<Vec<Recorded>>>,
    handler: Arc<dyn Fn(&Recorded) -> Reply + Send + Sync>,
) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let Some(request) = read_request(&mut stream) else {
        return;
    };
    recorded.lock().unwrap().push(request.clone());
    match handler(&request) {
        Reply::Http { status, body } => {
            let reason = if status == 200 {
                "OK"
            } else if status == 201 {
                "Created"
            } else if status == 204 {
                "No Content"
            } else if status == 404 {
                "Not Found"
            } else {
                "Error"
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
        Reply::Redirect { location } => {
            let _ = write!(
                stream,
                "HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
        }
        Reply::Endless => {
            let _ = write!(
                stream,
                "HTTP/1.1 500 Internal Server Error\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\n"
            );
            let chunk = [b'x'; 1024];
            loop {
                if stream.write_all(&chunk).is_err() {
                    break;
                }
            }
        }
    }
}

fn read_request(stream: &mut TcpStream) -> Option<Recorded> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 1024];
    loop {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(end) = find_headers(&buf) {
            let header_text = std::str::from_utf8(&buf[..end]).ok()?;
            let mut lines = header_text.split("\r\n");
            let request_line = lines.next()?;
            let mut parts = request_line.split(' ');
            let method = parts.next()?.to_string();
            let target = parts.next()?.to_string();
            let mut headers = HashMap::new();
            for line in lines {
                if let Some((name, value)) = line.split_once(':') {
                    headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
                }
            }
            let length = headers
                .get("content-length")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0);
            let mut body = buf[end + 4..].to_vec();
            while body.len() < length {
                let n = stream.read(&mut tmp).ok()?;
                if n == 0 {
                    break;
                }
                body.extend_from_slice(&tmp[..n]);
            }
            body.truncate(length);
            return Some(Recorded {
                method,
                target,
                headers,
                body,
            });
        }
        if buf.len() > 64 * 1024 {
            return None;
        }
    }
}

fn find_headers(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn default_reply(request: &Recorded) -> Reply {
    if request.method == "POST" && request.target == "/api/session" {
        return Reply::Http {
            status: 201,
            body: r#""sess-1""#.into(),
        };
    }
    if request.method == "GET" && request.target.starts_with("/api/cis/tagging/category/") {
        if request.target.ends_with("gone") {
            return Reply::Http {
                status: 404,
                body: NOT_FOUND.into(),
            };
        }
        return Reply::Http {
            status: 200,
            body: CATEGORY.into(),
        };
    }
    if request.method == "GET" && request.target == "/api/esx/software" {
        return Reply::Http {
            status: 404,
            body: NOT_FOUND.into(),
        };
    }
    if request.method == "DELETE" && request.target == "/api/session" {
        return Reply::Http {
            status: 204,
            body: String::new(),
        };
    }
    Reply::Http {
        status: 404,
        body: NOT_FOUND.into(),
    }
}

fn credentials() -> Credentials {
    Credentials::password("admin", "secret")
}

/// Uses a session that was opened elsewhere.
fn reqwest_client(origin: &str) -> Client {
    let conn = Connection::builder(origin)
        .session(Api::Automation, "sess-1")
        .build()
        .unwrap();
    block_on(Client::from_connection(&conn)).unwrap()
}

fn ureq_client(origin: &str) -> blocking::Client {
    let conn = blocking::Connection::builder(origin)
        .session(Api::Automation, "sess-1")
        .build()
        .unwrap();
    blocking::Client::from_connection(&conn).unwrap()
}

fn block_on<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(future)
}

fn header<'a>(request: &'a Recorded, name: &str) -> Option<&'a str> {
    request.headers.get(name).map(String::as_str)
}

#[test]
fn reqwest_get_with_body_and_404() {
    let server = Server::start(default_reply);
    let client = reqwest_client(&server.origin);
    let spec = ConnectionSpec::new(AuthenticationType::Existing);
    let err = block_on(HostSoftware::new(&client).get(&spec)).unwrap_err();
    assert_eq!(err.status(), Some(404));
    let gone = block_on(Category::new(&client).get("gone")).unwrap_err();
    assert_eq!(gone.status(), Some(404));
    let requests = server.requests();
    let get = requests
        .iter()
        .find(|r| r.target == "/api/esx/software")
        .unwrap();
    assert_eq!(get.method, "GET");
    assert!(!get.body.is_empty());
    assert_eq!(header(get, "vmware-api-session-id"), Some("sess-1"));
}

#[test]
fn ureq_get_with_body_and_404() {
    let server = Server::start(default_reply);
    let client = ureq_client(&server.origin);
    let spec = ConnectionSpec::new(AuthenticationType::Existing);
    let err = HostSoftware::new(&client).get(&spec).unwrap_err();
    assert_eq!(err.status(), Some(404), "{err:?}");
    let gone = Category::new(&client).get("gone").unwrap_err();
    assert_eq!(gone.status(), Some(404), "{gone:?}");
    let requests = server.requests();
    let get = requests
        .iter()
        .find(|r| r.target == "/api/esx/software")
        .unwrap();
    assert_eq!(get.method, "GET");
    assert!(!get.body.is_empty());
}

#[test]
fn reqwest_stops_endless_error_body() {
    let server = Server::start(|_| Reply::Endless);
    let client = reqwest_client(&server.origin);
    let err = within(Duration::from_secs(5), move || {
        block_on(Category::new(&client).get("cat/1")).unwrap_err()
    });
    match err {
        Error::Api(api) => {
            assert_eq!(api.status(), 500);
            assert!(api.response().is_truncated());
            assert!(api.response().body().len() <= 64 * 1024);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn ureq_stops_endless_error_body() {
    let server = Server::start(|_| Reply::Endless);
    let client = ureq_client(&server.origin);
    let err = within(Duration::from_secs(5), move || {
        Category::new(&client).get("cat/1").unwrap_err()
    });
    match err {
        Error::Api(api) => {
            assert_eq!(api.status(), 500);
            assert!(api.response().is_truncated());
            assert!(api.response().body().len() <= 64 * 1024);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn reqwest_does_not_follow_redirect() {
    let target = Server::start(|_| Reply::Http {
        status: 200,
        body: CATEGORY.into(),
    });
    let location = format!("{}/api/cis/tagging/category/cat%2F1", target.origin);
    let server = Server::start(move |_| Reply::Redirect {
        location: location.clone(),
    });
    let client = reqwest_client(&server.origin);
    let err = block_on(Category::new(&client).get("cat/1")).unwrap_err();
    assert_eq!(err.status(), Some(302));
    assert!(target.requests().is_empty());
}

#[test]
fn ureq_does_not_follow_redirect() {
    let target = Server::start(|_| Reply::Http {
        status: 200,
        body: CATEGORY.into(),
    });
    let location = format!("{}/api/cis/tagging/category/cat%2F1", target.origin);
    let server = Server::start(move |_| Reply::Redirect {
        location: location.clone(),
    });
    let client = ureq_client(&server.origin);
    let err = Category::new(&client).get("cat/1").unwrap_err();
    assert_eq!(err.status(), Some(302), "{err:?}");
    assert!(target.requests().is_empty());
}

#[test]
fn reqwest_login_sends_password_only_on_session_create() {
    let server = Server::start(default_reply);
    let conn = Connection::builder(&server.origin).build().unwrap();
    block_on(conn.login(&credentials())).unwrap();
    let client = block_on(Client::from_connection(&conn)).unwrap();
    let model = block_on(Category::new(&client).get("cat/1")).unwrap();
    assert_eq!(model.name, "os");
    let requests = server.requests();
    let create = requests
        .iter()
        .find(|r| r.target == "/api/session")
        .unwrap();
    assert_eq!(create.method, "POST");
    assert!(header(create, "authorization")
        .unwrap()
        .starts_with("Basic "));
    assert!(create.body.is_empty());
    let get = requests
        .iter()
        .find(|r| r.target.contains("/cis/tagging/category/"))
        .unwrap();
    assert_eq!(header(get, "vmware-api-session-id"), Some("sess-1"));
    assert!(header(get, "authorization").is_none());
}

#[test]
fn ureq_login_sends_password_only_on_session_create() {
    let server = Server::start(default_reply);
    let conn = blocking::Connection::builder(&server.origin)
        .build()
        .unwrap();
    conn.login(&credentials()).unwrap();
    let client = blocking::Client::from_connection(&conn).unwrap();
    let model = Category::new(&client).get("cat/1").unwrap();
    assert_eq!(model.name, "os");
    let requests = server.requests();
    let create = requests
        .iter()
        .find(|r| r.target == "/api/session")
        .unwrap();
    assert!(header(create, "authorization")
        .unwrap()
        .starts_with("Basic "));
    assert_eq!(header(create, "content-length"), Some("0"));
    assert!(create.body.is_empty());
    let get = requests
        .iter()
        .find(|r| r.target.contains("/cis/tagging/category/"))
        .unwrap();
    assert_eq!(header(get, "vmware-api-session-id"), Some("sess-1"));
    assert!(header(get, "authorization").is_none());
}

#[test]
fn localhost_ignores_http_proxy() {
    if std::env::var_os("VC_AUTO_PROXY_CHILD").is_some() {
        let server = Server::start(default_reply);
        let reqwest = reqwest_client(&server.origin);
        let model = block_on(Category::new(&reqwest).get("cat/1")).unwrap();
        assert_eq!(model.name, "os");
        let ureq = ureq_client(&server.origin);
        let model = Category::new(&ureq).get("cat/1").unwrap();
        assert_eq!(model.name, "os");
        assert_eq!(server.requests().len(), 2);
        return;
    }
    let exe = std::env::current_exe().unwrap();
    let status = std::process::Command::new(exe)
        .env("HTTP_PROXY", "http://127.0.0.1:1")
        .env("http_proxy", "http://127.0.0.1:1")
        .env("HTTPS_PROXY", "http://127.0.0.1:1")
        .env("VC_AUTO_PROXY_CHILD", "1")
        .args(["--exact", "localhost_ignores_http_proxy", "--nocapture"])
        .status()
        .unwrap();
    assert!(status.success());
}

fn release() -> ApiRelease {
    ApiRelease::new("8.0.3.0").unwrap()
}

fn hello_body() -> HelloSpec {
    HelloSpec::new(vec!["8.0.3.0".into()])
}

fn query_options() -> ListOptions {
    ListOptions {
        services: vec!["vpxd".into()],
        ..ListOptions::default()
    }
}

#[test]
fn reqwest_sends_api_release_on_every_request() {
    let server = Server::start(default_reply);
    let plain = reqwest_client(&server.origin);
    let _ = block_on(Category::new(&plain).list());
    let _ = block_on(System::new(&plain).hello(&hello_body()));
    let recorded = server.requests();
    assert_eq!(recorded[0].target, "/api/cis/tagging/category");
    assert_eq!(recorded[1].target, "/api/vcenter/system?action=hello");

    let client = plain.with_api_release(release());
    assert!(format!("{client:?}").contains("8.0.3.0"));
    let _ = block_on(Category::new(&client).list());
    let options = query_options();
    let _ = block_on(Connections::new(&client).list(&options));
    let _ = block_on(System::new(&client).hello(&hello_body()));
    let recorded = server.requests();
    assert_eq!(
        recorded[2].target,
        "/api/cis/tagging/category?api_release=8.0.3.0"
    );
    assert_eq!(
        recorded[3].target,
        "/api/vcenter/utilization/connections?services=vpxd&api_release=8.0.3.0"
    );
    assert_eq!(
        recorded[4].target,
        "/api/vcenter/system?action=hello&api_release=8.0.3.0"
    );
}

#[test]
fn ureq_sends_api_release_on_every_request() {
    let server = Server::start(default_reply);
    let plain = ureq_client(&server.origin);
    let _ = Category::new(&plain).list();
    let _ = System::new(&plain).hello(&hello_body());
    let recorded = server.requests();
    assert_eq!(recorded[0].target, "/api/cis/tagging/category");
    assert_eq!(recorded[1].target, "/api/vcenter/system?action=hello");

    let client = plain.with_api_release(release());
    assert!(format!("{client:?}").contains("8.0.3.0"));
    let _ = Category::new(&client).list();
    let options = query_options();
    let _ = Connections::new(&client).list(&options);
    let _ = System::new(&client).hello(&hello_body());
    let recorded = server.requests();
    assert_eq!(
        recorded[2].target,
        "/api/cis/tagging/category?api_release=8.0.3.0"
    );
    assert_eq!(
        recorded[3].target,
        "/api/vcenter/utilization/connections?services=vpxd&api_release=8.0.3.0"
    );
    assert_eq!(
        recorded[4].target,
        "/api/vcenter/system?action=hello&api_release=8.0.3.0"
    );
}

#[test]
fn a_client_needs_a_session_and_close_ends_it() {
    let server = Server::start(default_reply);
    let conn = Connection::builder(&server.origin).build().unwrap();
    let result = block_on(Client::from_connection(&conn));
    assert!(matches!(result, Err(Error::LoginRequired)));
    assert!(server.requests().is_empty());

    block_on(conn.login(&credentials())).unwrap();
    let client = block_on(Client::from_connection(&conn)).unwrap();
    let other = block_on(Client::from_connection(&client.connection())).unwrap();
    block_on(client.close()).unwrap();
    let _ = block_on(Category::new(&other).get("cat/1"));
    let requests = server.requests();
    let session = |r: &Recorded| header(r, "vmware-api-session-id").map(str::to_owned);
    assert_eq!(requests.len(), 3);
    assert_eq!(requests[1].method, "DELETE");
    assert_eq!(requests[1].target, "/api/session");
    assert_eq!(session(&requests[1]).as_deref(), Some("sess-1"));
    assert_eq!(session(&requests[2]), None);
}

#[test]
fn a_blocking_client_needs_a_session_and_drop_ends_it() {
    let server = Server::start(default_reply);
    let conn = blocking::Connection::builder(&server.origin)
        .build()
        .unwrap();
    let result = blocking::Client::from_connection(&conn);
    assert!(matches!(result, Err(Error::LoginRequired)));

    conn.login(&credentials()).unwrap();
    let client = blocking::Client::from_connection(&conn).unwrap();
    drop(conn);
    assert_eq!(server.requests().len(), 1);
    drop(client);
    assert_eq!(server.requests()[1].method, "DELETE");
}

#[test]
fn a_rejected_login_is_not_authenticated() {
    let server = Server::start(|_| Reply::Http {
        status: 401,
        body: r#"{"error_type":"UNAUTHENTICATED","messages":[]}"#.into(),
    });
    let conn = blocking::Connection::builder(&server.origin)
        .build()
        .unwrap();
    let error = Error::from(conn.login(&credentials()).unwrap_err());
    assert!(matches!(error, Error::Http(_)));
    assert!(error.is_not_authenticated());

    let client = ureq_client(&server.origin);
    let error = Category::new(&client).list().unwrap_err();
    assert!(error.is_not_authenticated());
    assert!(matches!(error.clone(), Error::Api(_)));
}

fn within<T>(timeout: Duration, f: impl FnOnce() -> T + Send + 'static) -> T
where
    T: Send + 'static,
{
    let (tx, rx) = std::sync::mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(timeout).expect("client hung")
}
