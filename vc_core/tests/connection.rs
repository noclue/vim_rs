//! Sessions, against a fake transport.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use vc_core::__private::wait;
use vc_core::{
    Api, BoxFuture, Connection, Credentials, Error, Limits, LogoutEvent, Method, Request, Response,
    SessionKind, SessionUse, Transport, TransportError, TransportErrorKind, RELEASES,
};

use Api::{Automation, Vim};
use SessionKind::{Header, SoapCookie};

const SHARED: (u16, &str) = (200, r#"{"api_release":"8.0.3.0"}"#);
const NOT_SHARED: (u16, &str) = (404, "");
const LOGIN: &str = "Post /api/session -";
const HELLO: &str = "Post /api/vcenter/system?action=hello -";

/// A server that hands out the sessions S1, S2 and so on.
#[derive(Clone)]
struct Fake(Arc<Mutex<State>>);

struct State {
    hello: (u16, &'static str),
    login_status: u16,
    get: Response,
    /// Of `GET /api/session`.
    session_status: u16,
    logout_status: u16,
    /// What a destructor can do.
    sends_on_drop: bool,
    logins: u32,
    seen: Vec<Request>,
    timeouts: Vec<Option<Duration>>,
}

fn answer(status: u16, headers: &[(&str, &str)], body: &str) -> Response {
    let headers = headers
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
    Response::from_parts(status, headers, body.into(), Limits::default())
}

impl Fake {
    fn new(hello: (u16, &'static str)) -> Self {
        Self(Arc::new(Mutex::new(State {
            hello,
            login_status: 201,
            get: answer(200, &[], "null"),
            session_status: 200,
            logout_status: 204,
            sends_on_drop: true,
            logins: 0,
            seen: vec![],
            timeouts: vec![],
        })))
    }

    fn set(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.0.lock().unwrap());
    }

    fn connect(&self) -> Connection {
        Connection::builder("vc.example.com")
            .transport(self.clone())
            .build()
            .unwrap()
    }

    fn answer(&self, origin: &str, request: Request, limits: Limits) -> Response {
        assert_eq!(origin, "https://vc.example.com");
        let mut state = self.0.lock().unwrap();
        state.timeouts.push(limits.timeout);
        let (method, target) = (request.method, request.target.clone());
        state.seen.push(request);
        if target.ends_with("action=hello") {
            let (status, body) = state.hello;
            return answer(status, &[], body);
        }
        match (method, target.as_str()) {
            (Method::Post, "/api/session") => {
                state.logins += 1;
                let body = format!("\"S{}\"", state.logins);
                answer(state.login_status, &[], &body)
            }
            (Method::Get, "/api/session") => answer(state.session_status, &[], "{}"),
            (Method::Delete, _) | (_, "/logout") => answer(state.logout_status, &[], ""),
            _ => state.get.clone(),
        }
    }

    /// Method, target and session of each request.
    fn log(&self) -> Vec<String> {
        let state = self.0.lock().unwrap();
        let line = |request: &Request| {
            let session = header(request, "vmware-api-session-id")
                .or_else(|| header(request, "cookie"))
                .unwrap_or("-");
            format!("{:?} {} {session}", request.method, request.target)
        };
        state.seen.iter().map(line).collect()
    }

    fn last(&self) -> String {
        self.log().pop().unwrap()
    }
}

impl Transport for Fake {
    fn send(
        &self,
        origin: &str,
        request: Request,
        limits: Limits,
    ) -> BoxFuture<'_, Result<Response, TransportError>> {
        let origin = origin.to_string();
        Box::pin(async move { Ok(self.answer(&origin, request, limits)) })
    }

    fn send_on_drop(
        &self,
        origin: &str,
        request: Request,
        limits: Limits,
    ) -> Option<Result<Response, TransportError>> {
        let sends = self.0.lock().unwrap().sends_on_drop;
        sends.then(|| Ok(self.answer(origin, request, limits)))
    }
}

fn header<'a>(request: &'a Request, name: &str) -> Option<&'a str> {
    let mut found = request.headers.iter().filter(|h| h.0 == name);
    let value = found.next().map(|h| h.1.as_str());
    assert!(found.next().is_none(), "{name} is there twice");
    value
}

fn request(target: &str) -> Request {
    Request {
        method: Method::Get,
        target: target.into(),
        headers: vec![],
        body: None,
    }
}

fn login(conn: &Connection) -> Result<(), Error> {
    wait(conn.login(&Credentials::password("user", "secret")))
}

fn get(conn: &Connection, api: Api) -> SessionUse {
    let target = match api {
        Automation => "/api/x",
        Vim => "/sdk/x",
    };
    let sent = wait(conn.__send(api, request(target), Limits::default()));
    sent.unwrap().1
}

fn attach(conn: &Connection, api: Api, kind: SessionKind) -> Result<(), Error> {
    wait(conn.__attach(api, kind))
}

/// What `vim_rs` does, without the calls that don't matter here.
fn vim_login(conn: &Connection, fake: &Fake, kind: SessionKind, id: &str) {
    conn.__start_session(Vim, kind).unwrap();
    let cookie = format!("vmware_soap_session={id}; Path=/");
    let header = match kind {
        Header => ("vmware-api-session-id", id),
        SoapCookie => ("set-cookie", cookie.as_str()),
    };
    fake.set(|state| state.get = answer(200, &[header], "null"));
    get(conn, Vim);
    fake.set(|state| state.get = answer(200, &[], "null"));
    let logout = Request {
        method: Method::Post,
        ..request("/logout")
    };
    conn.__set_logout(Vim, logout, None);
}

fn is_login_required(result: Result<(), Error>) -> bool {
    matches!(result, Err(Error::LoginRequired))
}

#[test]
fn hello_decides_whether_the_session_is_shared() {
    for (hello, expected) in [
        (SHARED, Some(true)),
        ((200, r#"{"api_release":"9.1.0.0"}"#), Some(true)),
        ((200, r#"{"api_release":""}"#), Some(false)),
        ((200, "{}"), Some(false)),
        ((400, ""), Some(false)),
        ((401, ""), Some(false)),
        ((404, ""), Some(false)),
        ((407, ""), None),
        ((408, ""), None),
        ((429, ""), None),
        ((500, ""), None),
        ((503, "<html>"), None),
        ((302, ""), None),
        ((200, "<html>"), None),
        // Not from the offer.
        ((200, r#"{"api_release":"8.0.2.0"}"#), None),
    ] {
        let fake = Fake::new(hello);
        let conn = fake.connect();
        for _ in 0..2 {
            match (wait(conn.shares_session()), expected) {
                (Ok(shares), Some(expected)) => assert_eq!(shares, expected, "{hello:?}"),
                (Err(Error::Http(error)), None) => assert_eq!(error.status(), hello.0),
                (result, _) => panic!("{hello:?}: {result:?}"),
            }
        }
        // Only an answer is remembered.
        let expected = if expected.is_some() { 1 } else { 2 };
        assert_eq!(fake.log().len(), expected, "{hello:?}");
    }
}

#[test]
fn a_transport_error_of_hello_is_not_remembered() {
    struct Down;
    impl Transport for Down {
        fn send(
            &self,
            _: &str,
            _: Request,
            _: Limits,
        ) -> BoxFuture<'_, Result<Response, TransportError>> {
            let error = TransportError::new(TransportErrorKind::Connect, false, "down");
            Box::pin(async { Err(error) })
        }
    }
    let conn = Connection::builder("vc").transport(Down).build().unwrap();
    for _ in 0..2 {
        assert!(matches!(
            wait(conn.shares_session()),
            Err(Error::Transport(_))
        ));
    }
}

#[test]
fn hello_offers_the_releases_that_share_and_carries_no_session() {
    let fake = Fake::new(SHARED);
    let conn = fake.connect();
    login(&conn).unwrap();
    assert!(wait(conn.shares_session()).unwrap());
    assert_eq!(fake.log(), [LOGIN, HELLO]);
    let body = fake.0.lock().unwrap().seen[1].body.clone().unwrap();
    let last = RELEASES.iter().position(|r| *r == "8.0.3.0").unwrap();
    let offer = RELEASES[..=last].join(r#"",""#);
    assert_eq!(
        String::from_utf8(body).unwrap(),
        format!(r#"{{"api_releases":["{offer}"]}}"#)
    );
}

#[test]
fn an_accepted_release_can_replace_hello() {
    for (release, asks) in [
        (RELEASES[0], false),
        ("8.0.3.1", false),
        ("8.0.3.0", false),
        ("8.0.2.0", true),
        ("9.1.2.1", true),
    ] {
        let fake = Fake::new(SHARED);
        let conn = fake.connect();
        conn.__note_release(release);
        assert!(wait(conn.shares_session()).unwrap());
        assert_eq!(fake.log().len(), usize::from(asks), "{release}");
    }
}

#[test]
fn a_shared_session_has_one_login_and_one_logout() {
    let fake = Fake::new(SHARED);
    let conn = fake.connect();
    login(&conn).unwrap();
    login(&conn).unwrap();
    attach(&conn, Vim, Header).unwrap();
    get(&conn, Vim);
    let clone = conn.clone();
    wait(conn.close()).unwrap();
    wait(clone.close()).unwrap();
    get(&conn, Vim);
    drop((conn, clone));
    assert_eq!(
        fake.log(),
        [
            LOGIN,
            HELLO,
            "Get /sdk/x S1",
            "Delete /api/session S1",
            "Get /sdk/x -"
        ]
    );
}

#[test]
fn the_last_clone_logs_out_with_a_time_limit() {
    let fake = Fake::new(SHARED);
    let conn = fake.connect();
    login(&conn).unwrap();
    let clone = conn.clone();
    drop(conn);
    assert_eq!(fake.log(), [LOGIN]);
    drop(clone);
    assert_eq!(fake.log(), [LOGIN, "Delete /api/session S1"]);
    let timeouts = fake.0.lock().unwrap().timeouts.clone();
    assert_eq!(timeouts, [None, Some(Duration::from_secs(5))]);
}

#[test]
fn separate_sessions_need_two_logins_and_close_ends_both() {
    let fake = Fake::new(NOT_SHARED);
    let conn = fake.connect();
    login(&conn).unwrap();
    assert!(is_login_required(attach(&conn, Vim, Header)));
    get(&conn, Automation);
    assert_eq!(fake.last(), "Get /api/x S1");

    vim_login(&conn, &fake, Header, "V1");
    attach(&conn, Vim, Header).unwrap();
    get(&conn, Automation);
    assert_eq!(fake.last(), "Get /api/x S1");
    get(&conn, Vim);
    assert_eq!(fake.last(), "Get /sdk/x V1");

    let before = fake.log().len();
    wait(conn.close()).unwrap();
    drop(conn);
    assert_eq!(
        fake.log()[before..],
        ["Post /logout V1", "Delete /api/session S1"]
    );
}

#[test]
fn close_tries_all_sessions_and_returns_the_first_error() {
    let fake = Fake::new(NOT_SHARED);
    let conn = fake.connect();
    login(&conn).unwrap();
    vim_login(&conn, &fake, Header, "V1");
    fake.set(|state| state.logout_status = 503);
    let before = fake.log().len();
    let result = wait(conn.close());
    assert!(matches!(result, Err(Error::Http(error)) if error.status() == 503));
    assert_eq!(fake.log().len(), before + 2);
    wait(conn.close()).unwrap();
}

#[test]
fn a_vim_login_serves_automation_on_a_sharing_server() {
    let fake = Fake::new(SHARED);
    let conn = fake.connect();
    vim_login(&conn, &fake, Header, "V1");
    login(&conn).unwrap();
    get(&conn, Automation);
    wait(conn.close()).unwrap();
    drop(conn);
    assert_eq!(
        fake.log(),
        ["Get /sdk/x -", HELLO, "Get /api/x V1", "Post /logout V1"]
    );
}

#[test]
fn an_injected_session_is_never_logged_out_but_its_replacement_is() {
    let fake = Fake::new(SHARED);
    let conn = Connection::builder("vc.example.com")
        .transport(fake.clone())
        .session(Automation, "INJECTED")
        .build()
        .unwrap();
    login(&conn).unwrap();
    attach(&conn, Vim, Header).unwrap();
    wait(conn.close()).unwrap();
    let used = get(&conn, Vim);
    assert_eq!(fake.log(), [HELLO, "Get /sdk/x INJECTED"]);

    conn.__reject(&used);
    login(&conn).unwrap();
    drop(conn);
    assert_eq!(fake.log()[2..], [LOGIN, "Delete /api/session S1"]);
}

#[test]
fn a_new_login_on_a_shared_session_serves_both_apis() {
    for lost_in in [Automation, Vim] {
        let fake = Fake::new(SHARED);
        let conn = fake.connect();
        login(&conn).unwrap();
        attach(&conn, Vim, Header).unwrap();
        let used = get(&conn, lost_in);
        conn.__reject(&used);
        if lost_in == Automation {
            login(&conn).unwrap();
        } else {
            vim_login(&conn, &fake, Header, "S2");
        }
        // A late answer to a request with the old session.
        conn.__reject(&used);
        for (api, line) in [(Automation, "Get /api/x S2"), (Vim, "Get /sdk/x S2")] {
            get(&conn, api);
            assert_eq!(fake.last(), line);
        }
        let before = fake.log().len();
        wait(conn.close()).unwrap();
        assert_eq!(fake.log().len(), before + 1);
    }
}

#[test]
fn a_401_ends_the_automation_session() {
    let fake = Fake::new(SHARED);
    let conn = fake.connect();
    login(&conn).unwrap();
    fake.set(|state| {
        state.get = answer(401, &[], "");
        state.session_status = 401;
    });
    get(&conn, Automation);
    assert_eq!(fake.last(), "Get /api/session S1");
    // Without a session there is nothing to ask about.
    get(&conn, Automation);
    assert_eq!(fake.last(), "Get /api/x -");
    fake.set(|state| state.get = answer(200, &[], "null"));
    login(&conn).unwrap();
    get(&conn, Automation);
    assert_eq!(fake.last(), "Get /api/x S2");
}

/// For example a wrong password for a guest OS.
#[test]
fn a_401_about_something_else_keeps_the_session() {
    for session_status in [200, 503] {
        let fake = Fake::new(SHARED);
        let conn = fake.connect();
        login(&conn).unwrap();
        fake.set(|state| {
            state.get = answer(401, &[], "wrong guest password");
            state.session_status = session_status;
        });
        let sent = wait(conn.__send(Automation, request("/api/x"), Limits::default()));
        assert_eq!(sent.unwrap().0.body(), b"wrong guest password");
        get(&conn, Vim);
        wait(conn.close()).unwrap();
        assert_eq!(fake.last(), "Delete /api/session S1");
    }
}

#[test]
fn only_vim_rs_ends_a_vim_session() {
    let fake = Fake::new(SHARED);
    let conn = fake.connect();
    vim_login(&conn, &fake, Header, "V1");
    fake.set(|state| state.get = answer(401, &[], ""));
    get(&conn, Vim);
    get(&conn, Vim);
    assert_eq!(fake.last(), "Get /sdk/x V1");
}

#[test]
fn json_and_soap_need_a_connection_each() {
    let is_argument = |result| matches!(result, Err(Error::Argument { .. }));

    let fake = Fake::new(SHARED);
    let conn = fake.connect();
    vim_login(&conn, &fake, SoapCookie, "C1");
    assert_eq!(fake.last(), "Get /sdk/x -");
    assert!(is_argument(conn.__start_session(Vim, Header)));
    // Also with an Automation session that could be shared.
    login(&conn).unwrap();
    assert!(is_argument(attach(&conn, Vim, Header)));
    get(&conn, Vim);
    assert_eq!(fake.last(), "Get /sdk/x vmware_soap_session=C1");
    wait(conn.close()).unwrap();
    let log = fake.log();
    let logouts = &log[log.len() - 2..];
    assert_eq!(
        logouts,
        [
            "Post /logout vmware_soap_session=C1",
            "Delete /api/session S1"
        ]
    );
    // SOAP never asks whether the session is shared.
    assert!(!log.contains(&HELLO.to_string()));

    let fake = Fake::new(SHARED);
    let conn = fake.connect();
    vim_login(&conn, &fake, Header, "V1");
    assert!(is_argument(conn.__start_session(Vim, SoapCookie)));
    assert!(is_argument(attach(&conn, Vim, SoapCookie)));
}

#[test]
fn a_soap_login_leaves_a_lost_shared_session_to_automation() {
    let fake = Fake::new(SHARED);
    let conn = fake.connect();
    login(&conn).unwrap();
    attach(&conn, Vim, Header).unwrap();
    let used = get(&conn, Vim);
    conn.__reject(&used);
    vim_login(&conn, &fake, SoapCookie, "C1");
    get(&conn, Automation);
    assert_eq!(fake.last(), "Get /api/x -");
}

#[test]
fn a_failed_login_changes_nothing() {
    let fake = Fake::new(NOT_SHARED);
    let conn = fake.connect();
    vim_login(&conn, &fake, Header, "V1");
    fake.set(|state| state.login_status = 401);
    let result = login(&conn);
    assert!(matches!(result, Err(Error::Http(error)) if error.status() == 401));
    get(&conn, Vim);
    assert_eq!(fake.last(), "Get /sdk/x V1");
    get(&conn, Automation);
    assert_eq!(fake.last(), "Get /api/x -");
    drop(conn);
    assert_eq!(fake.last(), "Post /logout V1");

    // Rejected here, so nothing is sent.
    let fake = Fake::new(NOT_SHARED);
    let conn = fake.connect();
    let colon = Credentials::password("us:er", "secret");
    assert!(matches!(
        wait(conn.login(&colon)),
        Err(Error::Argument {
            name: "username",
            ..
        })
    ));
    assert!(fake.log().is_empty());
}

#[test]
fn only_the_login_carries_the_password() {
    let fake = Fake::new(SHARED);
    let conn = fake.connect();
    login(&conn).unwrap();
    attach(&conn, Vim, Header).unwrap();
    get(&conn, Automation);
    wait(conn.close()).unwrap();
    let seen = fake.0.lock().unwrap().seen.clone();
    let with: Vec<_> = seen
        .iter()
        .map(|request| header(request, "authorization"))
        .collect();
    assert_eq!(with, [Some("Basic dXNlcjpzZWNyZXQ="), None, None, None]);
}

#[test]
fn accept_language_and_user_agent() {
    for (locale, vim, http) in [
        (None, "en_US", "en-US"),
        (Some("de_DE"), "de_DE", "de-DE"),
        (Some("JA"), "ja", "ja"),
    ] {
        let fake = Fake::new(SHARED);
        let mut builder = Connection::builder("vc.example.com")
            .transport(fake.clone())
            .app_details("my-app", "1.0");
        if let Some(locale) = locale {
            builder = builder.locale(locale);
        }
        let conn = builder.build().unwrap();
        assert_eq!(conn.__locale(), (vim, locale.is_some()));
        login(&conn).unwrap();
        attach(&conn, Vim, Header).unwrap();
        get(&conn, Automation);
        get(&conn, Vim);
        let mut own = request("/api/x");
        own.headers.push(("accept-language", "fr".into()));
        wait(conn.__send(Automation, own, Limits::default())).unwrap();
        wait(conn.close()).unwrap();

        let seen = fake.0.lock().unwrap().seen.clone();
        let languages: Vec<_> = seen.iter().map(|r| header(r, "accept-language")).collect();
        let http = Some(http);
        assert_eq!(languages, [http, http, http, None, Some("fr"), http]);
        for request in &seen {
            let agent = header(request, "user-agent").unwrap();
            assert!(agent.starts_with("my-app/1.0 (vim_rs/"), "{agent}");
        }
    }
}

#[test]
fn the_observer_sees_the_logout_only_if_it_was_sent() {
    for (closes, sends_on_drop, expected) in [
        (true, false, vec!["request S", "response 204"]),
        (false, true, vec!["request S", "response 204"]),
        (false, false, vec![]),
    ] {
        let fake = Fake::new(SHARED);
        fake.set(|state| state.sends_on_drop = sends_on_drop);
        let conn = fake.connect();
        vim_login(&conn, &fake, Header, "S");
        let events = Arc::new(Mutex::new(vec![]));
        let sink = events.clone();
        let observer = move |event: LogoutEvent<'_>| {
            sink.lock().unwrap().push(match event {
                LogoutEvent::Request(request) => {
                    let id = header(request, "vmware-api-session-id").unwrap();
                    format!("request {id}")
                }
                LogoutEvent::Response(response, _) => format!("response {}", response.status()),
                LogoutEvent::Failed(error, _) => format!("failed {error}"),
            });
        };
        conn.__set_logout(Vim, request("/logout"), Some(Arc::new(observer)));
        if closes {
            wait(conn.close()).unwrap();
        }
        drop(conn);
        assert_eq!(*events.lock().unwrap(), expected);
    }
}

#[test]
fn build_rejects_bad_arguments() {
    let builder = || Connection::builder("vc").transport(Fake::new(SHARED));
    for (builder, expected) in [
        (Connection::builder("vc/sdk"), "origin"),
        (builder().locale("english"), "locale"),
        (builder().app_details("app\n", "1"), "app_details"),
        (builder().session(Vim, ""), "session"),
        (builder().session(Vim, "a\r\nb"), "session"),
        #[cfg(feature = "default-client")]
        (builder().insecure(true), "insecure"),
        #[cfg(not(feature = "default-client"))]
        (Connection::builder("vc"), "transport"),
    ] {
        match builder.build() {
            Err(Error::Argument { name, .. }) => assert_eq!(name, expected),
            other => panic!("{expected}: {other:?}"),
        }
    }
}

#[test]
fn debug_prints_no_secrets() {
    let fake = Fake::new(SHARED);
    let conn = fake.connect();
    let credentials = Credentials::password("user", "secret");
    wait(conn.login(&credentials)).unwrap();
    let used = get(&conn, Automation);
    let seen = fake.0.lock().unwrap().seen.clone();
    let text = format!("{conn:?} {credentials:?} {used:?} {seen:?}");
    for secret in ["secret", "dXNlcjpzZWNyZXQ", "S1"] {
        assert!(!text.contains(secret), "{text}");
    }
}

#[test]
fn a_connection_can_be_shared_between_threads() {
    fn check<T: Send + Sync + 'static>() {}
    check::<Connection>();
    check::<Error>();
}

/// The Automation API was never used before, so the two had not been joined yet.
#[test]
fn a_login_also_serves_the_other_api_if_its_session_is_gone() {
    let fake = Fake::new(SHARED);
    let conn = fake.connect();
    conn.__note_release("8.0.3.0");
    login(&conn).unwrap();
    get(&conn, Vim);
    assert_eq!(fake.last(), "Get /sdk/x S1");

    // On other servers it doesn't.
    let fake = Fake::new(NOT_SHARED);
    let conn = fake.connect();
    login(&conn).unwrap();
    get(&conn, Vim);
    assert_eq!(fake.last(), "Get /sdk/x -");
}

#[test]
fn separate_sessions_on_a_server_that_could_share() {
    let fake = Fake::new(SHARED);
    let conn = Connection::builder("vc.example.com")
        .transport(fake.clone())
        .separate_sessions(true)
        .build()
        .unwrap();
    conn.__note_release("8.0.3.0");
    assert!(!wait(conn.shares_session()).unwrap());
    login(&conn).unwrap();
    let vim = wait(conn.__attach(Vim, SessionKind::Header));
    assert!(matches!(vim, Err(Error::LoginRequired)));
    get(&conn, Vim);
    assert_eq!(fake.last(), "Get /sdk/x -");
    // The server was never asked.
    assert!(!fake.log().contains(&HELLO.to_string()));
}
