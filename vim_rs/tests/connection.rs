//! `ClientBuilder` and `Client` on a connection, against a fake server without any I/O.

use std::sync::{Arc, Mutex};

use vim_rs::core::client::{Error, API_RELEASE, COMPATIBLE_API_RELEASES};
use vim_rs::core::{Client, ClientBuilder};
use vim_rs::mo::Folder;
use vim_rs::types::struct_enum::StructType;
use vim_rs::vc_core::{
    BoxFuture, Connection, Credentials, Limits, Request, Response, Transport, TransportError,
};

const CONTENT: &str = r#"{"_typeName":"ServiceContent",
    "rootFolder":{"_typeName":"ManagedObjectReference","type":"Folder","value":"group-d1"},
    "propertyCollector":{"_typeName":"ManagedObjectReference","type":"PropertyCollector","value":"pc"},
    "sessionManager":{"_typeName":"ManagedObjectReference","type":"SessionManager","value":"SM"},
    "about":{"_typeName":"AboutInfo","name":"n","fullName":"f","vendor":"v","version":"8","build":"b",
        "osType":"o","productLineId":"p","apiType":"VirtualCenter","apiVersion":"8"}}"#;
const USER_SESSION: &str = r#"{"_typeName":"UserSession","key":"k","userName":"u","fullName":"f",
    "loginTime":"2026-01-01T00:00:00Z","lastActiveTime":"2026-01-01T00:00:00Z","locale":"en",
    "messageLocale":"en","extensionSession":false,"ipAddress":"","userAgent":"","callCount":0}"#;
const PROXY_PAGE: &str = "<html>Service Unavailable</html>";

struct State {
    /// The release that `hello` picks.
    release: &'static str,
    /// Status and body of the root folder's name.
    name: (u16, String),
    /// Locales that the login rejects.
    rejected_locale: Option<&'static str>,
    log: Vec<String>,
    logins: usize,
}

#[derive(Clone)]
struct Fake(Arc<Mutex<State>>);

fn fault(name: &str) -> String {
    format!(r#"{{"_typeName":"{name}"}}"#)
}

impl Fake {
    fn new(release: &'static str) -> Self {
        Self(Arc::new(Mutex::new(State {
            release,
            name: (200, r#""Datacenters""#.into()),
            rejected_locale: None,
            log: Vec::new(),
            logins: 0,
        })))
    }

    fn set(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.0.lock().unwrap());
    }

    /// Method, target and session of the requests since the last call.
    fn log(&self) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap().log)
    }

    fn builder(&self) -> ClientBuilder {
        ClientBuilder::new("vc.example.com").http_transport(self.clone())
    }

    fn connect(&self) -> Connection {
        let builder = Connection::builder("vc.example.com");
        builder.transport(self.clone()).build().unwrap()
    }

    fn answer(&self, request: Request, limits: Limits) -> Response {
        let state = &mut *self.0.lock().unwrap();
        let session = request
            .headers
            .iter()
            .find(|h| h.0 == "vmware-api-session-id");
        let session = session.map_or("-", |h| h.1.as_str());
        let body = String::from_utf8(request.body.unwrap_or_default()).unwrap();
        let target = request.target.replace("/sdk/vim25", "");
        let mut line = format!("{:?} {target} {session}", request.method);
        let mut headers = vec![];
        let (status, answer) = if target.ends_with("action=hello") {
            let empty = state.release.is_empty();
            let known = empty || body.contains(&format!("\"{}\"", state.release));
            assert!(known, "not offered: {body}");
            (200, format!(r#"{{"api_release":"{}"}}"#, state.release))
        } else if target.ends_with("/ServiceInstance/content") {
            (200, CONTENT.into())
        } else if target.ends_with("/Login") {
            let locale = body.split(r#""locale":""#).nth(1);
            let locale = locale.and_then(|rest| rest.split('"').next());
            line = format!("{line} {}", locale.unwrap_or("no locale"));
            if locale.is_some() && locale == state.rejected_locale {
                (500, fault("InvalidLocale"))
            } else {
                state.logins += 1;
                let id = format!("V{}", state.logins);
                headers.push(("vmware-api-session-id".to_string(), id));
                (200, USER_SESSION.into())
            }
        } else if target == "/api/session" && line.starts_with("Post") {
            state.logins += 1;
            (201, format!(r#""A{}""#, state.logins))
        } else if target.ends_with("/name") {
            state.name.clone()
        } else {
            (204, String::new())
        };
        state.log.push(line);
        Response::from_parts(status, headers, answer.into_bytes(), limits)
    }
}

impl Transport for Fake {
    fn send(
        &self,
        _: &str,
        request: Request,
        limits: Limits,
    ) -> BoxFuture<'_, Result<Response, TransportError>> {
        Box::pin(async move { Ok(self.answer(request, limits)) })
    }

    fn send_on_drop(
        &self,
        _: &str,
        request: Request,
        limits: Limits,
    ) -> Option<Result<Response, TransportError>> {
        Some(Ok(self.answer(request, limits)))
    }
}

async fn name(client: &Arc<Client>) -> Result<String, Error> {
    Folder::new(client.clone(), "group-d1").name().await
}

fn credentials() -> Credentials {
    Credentials::password("u", "p")
}

#[test]
fn the_release_lists() {
    assert_eq!(COMPATIBLE_API_RELEASES.first(), Some(&API_RELEASE));
    assert_eq!(COMPATIBLE_API_RELEASES.last(), Some(&"8.0.1.0"));
    assert!(COMPATIBLE_API_RELEASES.contains(&"8.0.3.1"));
}

#[tokio::test]
async fn vim_login_call_and_close() {
    let fake = Fake::new("8.0.2.0");
    let client = fake.builder().basic_authn("u", "p").build().await.unwrap();
    assert_eq!(client.api_release(), "8.0.2.0");
    assert_eq!(name(&client).await.unwrap(), "Datacenters");
    client.close().await.unwrap();
    client.close().await.unwrap();
    drop(client);
    assert_eq!(
        fake.log(),
        [
            "Post /api/vcenter/system?action=hello -",
            "Get /8.0.2.0/ServiceInstance/ServiceInstance/content -",
            "Post /8.0.2.0/SessionManager/SM/Login - en_US",
            "Get /8.0.2.0/Folder/group-d1/name V1",
            "Post /8.0.2.0/SessionManager/SM/Logout V1",
        ]
    );
}

#[tokio::test]
async fn a_fixed_release_is_not_negotiated_and_none_in_common_fails() {
    let fake = Fake::new("");
    let client = fake.builder().api_release("8.0.1.0").build().await.unwrap();
    assert_eq!(client.api_release(), "8.0.1.0");
    // Not logged in, so there is nothing to log out.
    drop(client);
    assert_eq!(fake.log().len(), 1);
    let result = fake.builder().build().await.map(|_| ());
    assert!(matches!(result, Err(Error::CannotNegotiateAPIRelease(_))));
}

#[tokio::test]
async fn locale() {
    let login = |fake: &Fake| {
        let log = fake.log();
        let logins = log.iter().filter(|line| line.contains("/Login"));
        let locales = logins.map(|line| line.splitn(4, ' ').nth(3).unwrap().to_string());
        locales.collect::<Vec<_>>()
    };
    let fake = Fake::new("8.0.3.0");
    let builder = || fake.builder().basic_authn("u", "p");

    builder().locale("de-de").build().await.unwrap();
    assert_eq!(login(&fake), ["de_DE"]);

    // Our default must not prevent a login.
    fake.set(|state| state.rejected_locale = Some("en_US"));
    builder().build().await.unwrap();
    assert_eq!(login(&fake), ["en_US", "no locale"]);

    let error = builder().locale("en_US").build().await.err().unwrap();
    assert!(
        matches!(&error, Error::MethodFault(f) if f.type_ == Some(StructType::InvalidLocale)),
        "{error:?}"
    );
    assert_eq!(login(&fake), ["en_US"]);

    let error = builder().locale("German").build().await.err().unwrap();
    assert!(matches!(error, Error::InvalidArgument(_)), "{error:?}");
    assert!(fake.log().is_empty());
}

#[tokio::test]
async fn an_answer_without_a_fault_is_an_http_error() {
    let fake = Fake::new("8.0.3.0");
    let client = fake.builder().build().await.unwrap();
    // The second one comes from another service behind the same address.
    for body in [
        PROXY_PAGE,
        r#"{"error_type":"SERVICE_UNAVAILABLE","messages":[]}"#,
    ] {
        fake.set(|state| state.name = (503, body.into()));
        match name(&client).await {
            Err(Error::Http(error)) => {
                assert_eq!(error.status(), 503);
                assert_eq!(error.body(), body.as_bytes());
            }
            other => panic!("{other:?}"),
        }
    }
}

#[tokio::test]
async fn automation_first_on_a_shared_session() {
    let fake = Fake::new("8.0.3.0");
    let conn = fake.connect();
    conn.login(&credentials()).await.unwrap();
    let client = Client::from_connection(&conn).await.unwrap();
    name(&client).await.unwrap();
    // Our clone of the connection keeps the session.
    drop(client);
    conn.close().await.unwrap();
    assert_eq!(
        fake.log(),
        [
            "Post /api/session -",
            "Post /api/vcenter/system?action=hello -",
            "Get /8.0.3.0/ServiceInstance/ServiceInstance/content -",
            "Get /8.0.3.0/Folder/group-d1/name A1",
            "Delete /api/session A1",
        ]
    );
}

#[tokio::test]
async fn vim_first_on_a_shared_session() {
    let fake = Fake::new("8.0.3.0");
    let client = fake.builder().basic_authn("u", "p").build().await.unwrap();
    fake.log();
    let conn = client.connection();
    // As vc_auto does it. Neither a login nor another `hello` is needed.
    conn.login(&credentials()).await.unwrap();
    assert!(fake.log().is_empty());
    client.close().await.unwrap();
    conn.close().await.unwrap();
    assert_eq!(fake.log(), ["Post /8.0.3.0/SessionManager/SM/Logout V1"]);
}

#[tokio::test]
async fn separate_sessions_before_8_0_3() {
    let fake = Fake::new("8.0.2.0");
    let conn = fake.connect();
    conn.login(&credentials()).await.unwrap();
    // The real server wouldn't pick a release that isn't in the second offer.
    fake.set(|state| state.release = "");
    let on_conn = || ClientBuilder::from_connection(&conn).api_release("8.0.2.0");
    let result = on_conn().build().await.map(|_| ());
    assert!(matches!(result, Err(Error::LoginRequired)));

    let client = on_conn().basic_authn("u", "p").build().await.unwrap();
    // A second client on the same connection doesn't log in again.
    on_conn().basic_authn("u", "p").build().await.unwrap();
    fake.log();
    client.close().await.unwrap();
    assert_eq!(
        fake.log(),
        [
            "Post /8.0.2.0/SessionManager/SM/Logout V2",
            "Delete /api/session A1",
        ]
    );
}

/// The two sessions of an older server, on one that could share.
#[tokio::test]
async fn separate_sessions_on_request() {
    let fake = Fake::new("8.0.3.0");
    let conn = Connection::builder("vc.example.com")
        .transport(fake.clone())
        .separate_sessions(true)
        .build()
        .unwrap();
    let on_conn = || ClientBuilder::from_connection(&conn).api_release("8.0.3.0");
    // VIM first. Its login doesn't serve the Automation API.
    let client = on_conn().basic_authn("u", "p").build().await.unwrap();
    conn.login(&credentials()).await.unwrap();

    // Losing one session leaves the other alone, and a new login replaces only the lost one.
    fake.set(|state| state.name = (500, fault("NotAuthenticated")));
    assert!(name(&client).await.unwrap_err().is_not_authenticated());
    fake.set(|state| state.name = (200, r#""Datacenters""#.into()));
    let result = on_conn().build().await.map(|_| ());
    assert!(matches!(result, Err(Error::LoginRequired)));
    on_conn().basic_authn("u", "p").build().await.unwrap();
    fake.log();
    name(&client).await.unwrap();
    client.close().await.unwrap();
    assert_eq!(
        fake.log(),
        [
            "Get /8.0.3.0/Folder/group-d1/name V3",
            "Post /8.0.3.0/SessionManager/SM/Logout V3",
            "Delete /api/session A2",
        ]
    );
}

#[tokio::test]
async fn settings_of_the_connection_are_rejected() {
    let fake = Fake::new("8.0.3.0");
    let conn = fake.connect();
    let on_conn = || ClientBuilder::from_connection(&conn);
    for (builder, setting) in [
        (on_conn().locale("de"), "locale"),
        (on_conn().app_details("a", "1"), "app_details"),
        (on_conn().http_transport(fake.clone()), "http_transport"),
    ] {
        match builder.build().await.map(|_| ()) {
            Err(Error::InvalidArgument(text)) => assert!(text.starts_with(setting), "{text}"),
            other => panic!("{other:?}"),
        }
    }
    assert!(fake.log().is_empty());
}

#[tokio::test]
async fn a_new_session_after_not_authenticated() {
    let fake = Fake::new("8.0.3.0");
    let client = fake.builder().basic_authn("u", "p").build().await.unwrap();
    let conn = client.connection();

    fake.set(|state| state.name = (500, fault("NotAuthenticated")));
    let error = name(&client).await.unwrap_err();
    assert!(error.is_not_authenticated());
    let error = vim_rs::core::Error::from(error);
    assert!(error.is_not_authenticated());

    // A login through either API serves the client from before.
    fake.set(|state| state.name = (200, r#""Datacenters""#.into()));
    conn.login(&credentials()).await.unwrap();
    fake.log();
    name(&client).await.unwrap();
    assert_eq!(fake.log(), ["Get /8.0.3.0/Folder/group-d1/name A2"]);
    client.close().await.unwrap();
    assert_eq!(fake.log(), ["Delete /api/session A2"]);
}

/// Other faults don't end the session.
#[tokio::test]
async fn other_faults_keep_the_session() {
    let fake = Fake::new("8.0.3.0");
    let client = fake.builder().basic_authn("u", "p").build().await.unwrap();
    fake.set(|state| state.name = (500, fault("NoPermission")));
    let error = name(&client).await.unwrap_err();
    assert!(matches!(&error, Error::MethodFault(_)) && !error.is_not_authenticated());
    fake.log();
    drop(client);
    assert_eq!(fake.log(), ["Post /8.0.3.0/SessionManager/SM/Logout V1"]);
}

#[cfg(feature = "xml")]
mod soap {
    use super::*;
    use vim_rs::core::client::TransportMode;

    /// Answers `hello` with 404 and everything else as an ESXi host does.
    #[derive(Clone, Default)]
    struct Host {
        log: Arc<Mutex<Vec<String>>>,
        refuse_login: bool,
    }

    fn envelope(body: &str) -> String {
        format!(
            r#"<soapenv:Envelope xmlns:soapenv="http://schemas.xmlsoap.org/soap/envelope/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:xsd="http://www.w3.org/2001/XMLSchema"><soapenv:Body>{body}</soapenv:Body></soapenv:Envelope>"#
        )
    }

    impl Host {
        fn answer(&self, request: Request, limits: Limits) -> Response {
            let body = String::from_utf8(request.body.unwrap_or_default()).unwrap();
            let cookie = request.headers.iter().find(|h| h.0 == "cookie");
            let cookie = cookie.map_or("-", |h| h.1.as_str());
            let method = ["RetrieveServiceContent", "Login", "Logout"]
                .into_iter()
                .find(|name| body.contains(&format!("<{name} ")))
                .unwrap_or("hello");
            self.log.lock().unwrap().push(format!("{method} {cookie}"));
            let cookie = |id: &str| {
                vec![(
                    "Set-Cookie".to_string(),
                    format!("vmware_soap_session=\"{id}\"; Path=/; HttpOnly; Secure"),
                )]
            };
            let (status, headers, body) = match method {
                "hello" => (404, vec![], "not found".into()),
                "RetrieveServiceContent" => (
                    200,
                    cookie("before"),
                    envelope(
                        r#"<RetrieveServiceContentResponse xmlns="urn:vim25"><returnval><rootFolder type="Folder">ha-folder-root</rootFolder><propertyCollector type="PropertyCollector">ha-pc</propertyCollector><about><name>n</name><fullName>f</fullName><vendor>v</vendor><version>8</version><build>b</build><osType>o</osType><productLineId>p</productLineId><apiType>HostAgent</apiType><apiVersion>8</apiVersion></about><sessionManager type="SessionManager">ha-sm</sessionManager></returnval></RetrieveServiceContentResponse>"#,
                    ),
                ),
                "Login" if self.refuse_login => (
                    500,
                    vec![],
                    envelope(
                        r#"<soapenv:Fault><faultcode>ServerFaultCode</faultcode><faultstring>no</faultstring><detail><InvalidLoginFault xmlns="urn:vim25" xsi:type="InvalidLogin"/></detail></soapenv:Fault>"#,
                    ),
                ),
                "Login" => (
                    200,
                    cookie("after"),
                    envelope(
                        r#"<LoginResponse xmlns="urn:vim25"><returnval><key>k</key><userName>root</userName><fullName>f</fullName><loginTime>2026-01-01T00:00:00Z</loginTime><lastActiveTime>2026-01-01T00:00:00Z</lastActiveTime><locale>en</locale><messageLocale>en</messageLocale><extensionSession>false</extensionSession><ipAddress></ipAddress><userAgent></userAgent><callCount>0</callCount></returnval></LoginResponse>"#,
                    ),
                ),
                _ => (
                    200,
                    vec![],
                    envelope("<LogoutResponse xmlns=\"urn:vim25\"/>"),
                ),
            };
            Response::from_parts(status, headers, body.into_bytes(), limits)
        }
    }

    impl Transport for Host {
        fn send(
            &self,
            _: &str,
            request: Request,
            limits: Limits,
        ) -> BoxFuture<'_, Result<Response, TransportError>> {
            Box::pin(async move { Ok(self.answer(request, limits)) })
        }
    }

    #[tokio::test]
    async fn auto_falls_back_and_the_cookie_is_the_session() {
        let host = Host::default();
        let client = ClientBuilder::new("esxi.example.com")
            .http_transport(host.clone())
            .transport(TransportMode::Auto)
            .basic_authn("root", "p")
            .build()
            .await
            .unwrap();
        client.close().await.unwrap();
        assert_eq!(
            *host.log.lock().unwrap(),
            [
                "hello -",
                "RetrieveServiceContent -",
                "Login vmware_soap_session=\"before\"",
                "Logout vmware_soap_session=\"after\"",
            ]
        );
    }

    /// The cookie from before the login is no session.
    #[tokio::test]
    async fn a_failed_login_leaves_no_session() {
        let host = Host {
            refuse_login: true,
            ..Host::default()
        };
        let conn = Connection::builder("esxi.example.com");
        let conn = conn.transport(host).build().unwrap();
        let on_conn = || ClientBuilder::from_connection(&conn).transport(TransportMode::Soap);
        let error = on_conn().basic_authn("root", "x").build().await;
        assert!(matches!(error.err(), Some(Error::MethodFault(_))));
        let error = on_conn().build().await;
        assert!(matches!(error.err(), Some(Error::LoginRequired)));
    }
}
