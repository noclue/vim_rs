//! Login, session cookie and logout over SOAP, against a fake host without any I/O.
#![cfg(feature = "xml")]

use std::sync::{Arc, Mutex};

use vim_rs::core::client::{Error, TransportMode};
use vim_rs::core::ClientBuilder;
use vim_rs::mo::Folder;
use vim_rs::vc_core::{
    BoxFuture, Connection, Limits, Request, Response, Transport, TransportError, TransportErrorKind,
};

#[derive(Clone, Copy, Default, PartialEq)]
enum Hello {
    /// As on ESXi.
    #[default]
    NotFound,
    /// The connection breaks.
    Fails,
}

#[derive(Default)]
struct State {
    hello: Hello,
    refuse_login: bool,
    /// The session has ended on the server.
    expired: bool,
    /// The fault of the next property, which then has no value.
    missing: Option<&'static str>,
    /// Sent with the next property.
    new_cookie: Option<&'static str>,
    logins: usize,
    log: Vec<String>,
}

/// Answers as an ESXi host does.
#[derive(Clone, Default)]
struct Host(Arc<Mutex<State>>);

fn envelope(body: &str) -> String {
    format!(
        r#"<soapenv:Envelope xmlns:soapenv="http://schemas.xmlsoap.org/soap/envelope/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:xsd="http://www.w3.org/2001/XMLSchema"><soapenv:Body>{body}</soapenv:Body></soapenv:Envelope>"#
    )
}

fn fault(name: &str) -> String {
    envelope(&format!(
        r#"<soapenv:Fault><faultcode>ServerFaultCode</faultcode><faultstring>no</faultstring><detail><{name}Fault xmlns="urn:vim25" xsi:type="{name}"/></detail></soapenv:Fault>"#
    ))
}

const CONTENT: &str = r#"<RetrieveServiceContentResponse xmlns="urn:vim25"><returnval><rootFolder type="Folder">ha-folder-root</rootFolder><propertyCollector type="PropertyCollector">ha-pc</propertyCollector><about><name>n</name><fullName>f</fullName><vendor>v</vendor><version>8</version><build>b</build><osType>o</osType><productLineId>p</productLineId><apiType>HostAgent</apiType><apiVersion>8</apiVersion></about><sessionManager type="SessionManager">ha-sm</sessionManager></returnval></RetrieveServiceContentResponse>"#;
const USER_SESSION: &str = r#"<LoginResponse xmlns="urn:vim25"><returnval><key>k</key><userName>root</userName><fullName>f</fullName><loginTime>2026-01-01T00:00:00Z</loginTime><lastActiveTime>2026-01-01T00:00:00Z</lastActiveTime><locale>en</locale><messageLocale>en</messageLocale><extensionSession>false</extensionSession><ipAddress></ipAddress><userAgent></userAgent><callCount>0</callCount></returnval></LoginResponse>"#;
const NAME: &str = r#"<RetrievePropertiesExResponse xmlns="urn:vim25"><returnval><objects><obj type="Folder">a</obj><propSet><name>name</name><val xsi:type="xsd:string">root</val></propSet></objects></returnval></RetrievePropertiesExResponse>"#;

const MISSING: &str = r#"<RetrievePropertiesExResponse xmlns="urn:vim25"><returnval><objects><obj type="Folder">a</obj><missingSet><path>name</path><fault><fault xsi:type="FAULT"><object type="Folder">a</object><privilegeId>System.Read</privilegeId></fault><localizedMessage>no</localizedMessage></fault></missingSet></objects></returnval></RetrievePropertiesExResponse>"#;

impl Host {
    fn set(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.0.lock().unwrap());
    }

    /// Method and session cookie of the requests since the last call.
    fn log(&self) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap().log)
    }

    fn answer(&self, request: Request, limits: Limits) -> Result<Response, TransportError> {
        let state = &mut *self.0.lock().unwrap();
        let body = String::from_utf8(request.body.unwrap_or_default()).unwrap();
        let cookies: Vec<_> = request.headers.iter().filter(|h| h.0 == "cookie").collect();
        assert!(cookies.len() < 2, "{cookies:?}");
        let cookie = cookies.first().map_or("-", |h| h.1.as_str());
        let cookie = cookie.trim_start_matches("vmware_soap_session=");
        let methods = [
            "RetrieveServiceContent",
            "Login",
            "Logout",
            "RetrievePropertiesEx",
        ];
        let method = methods
            .into_iter()
            .find(|name| body.contains(&format!("<{name} ")))
            .unwrap_or("hello");
        state.log.push(format!("{method} {cookie}"));

        let set = |id: &str| {
            let cookie = format!("vmware_soap_session=\"{id}\"; Path=/; HttpOnly; Secure");
            vec![("Set-Cookie".to_string(), cookie)]
        };
        let (status, headers, body) = match method {
            "hello" if state.hello == Hello::Fails => {
                let kind = TransportErrorKind::Io;
                return Err(TransportError::new(kind, true, "connection reset"));
            }
            "hello" => (404, vec![], "not found".into()),
            "RetrieveServiceContent" => (200, set("before"), envelope(CONTENT)),
            "Login" if state.refuse_login => (500, vec![], fault("InvalidLogin")),
            "Login" => {
                state.logins += 1;
                state.expired = false;
                (
                    200,
                    set(&format!("S{}", state.logins)),
                    envelope(USER_SESSION),
                )
            }
            _ if state.expired => (500, vec![], fault("NotAuthenticated")),
            "RetrievePropertiesEx" if state.missing.is_some() => {
                let name = state.missing.take().unwrap();
                (200, vec![], envelope(&MISSING.replace("FAULT", name)))
            }
            "RetrievePropertiesEx" => {
                let headers = state.new_cookie.take().map(set).unwrap_or_default();
                (200, headers, envelope(NAME))
            }
            _ => (
                200,
                vec![],
                envelope(r#"<LogoutResponse xmlns="urn:vim25"/>"#),
            ),
        };
        Ok(Response::from_parts(
            status,
            headers,
            body.into_bytes(),
            limits,
        ))
    }
}

impl Transport for Host {
    fn send(
        &self,
        _: &str,
        request: Request,
        limits: Limits,
    ) -> BoxFuture<'_, Result<Response, TransportError>> {
        Box::pin(async move { self.answer(request, limits) })
    }
}

#[tokio::test]
async fn auto_falls_back_and_the_cookie_is_the_session() {
    for hello in [Hello::NotFound, Hello::Fails] {
        let host = Host::default();
        host.set(|state| state.hello = hello);
        let client = ClientBuilder::new("esxi.example.com")
            .http_transport(host.clone())
            .transport(TransportMode::Auto)
            .basic_authn("root", "p")
            .build()
            .await
            .unwrap();
        let name = Folder::new(client.clone(), "a").name().await.unwrap();
        assert_eq!(name, "root");
        client.close().await.unwrap();
        assert_eq!(
            host.log(),
            [
                "hello -",
                "RetrieveServiceContent -",
                "Login \"before\"",
                "RetrievePropertiesEx \"S1\"",
                "Logout \"S1\"",
            ]
        );
    }
}

/// The cookie from before the login is no session.
#[tokio::test]
async fn a_failed_login_leaves_no_session() {
    let host = Host::default();
    host.set(|state| state.refuse_login = true);
    let conn = Connection::builder("esxi.example.com");
    let conn = conn.transport(host).build().unwrap();
    let on_conn = || ClientBuilder::from_connection(&conn).transport(TransportMode::Soap);
    let error = on_conn().basic_authn("root", "x").build().await;
    assert!(matches!(error.err(), Some(Error::MethodFault(_))));
    let error = on_conn().build().await;
    assert!(matches!(error.err(), Some(Error::LoginRequired)));
}

#[cfg(feature = "blocking")]
mod blocking {
    use super::*;
    use vim_rs::blocking::{BlockingTransport, Client, ClientBuilder, Folder};
    use vim_rs::types::struct_enum::StructType;

    impl BlockingTransport for Host {
        fn send(
            &self,
            _: &str,
            request: Request,
            limits: Limits,
        ) -> Result<Response, TransportError> {
            self.answer(request, limits)
        }
    }

    fn connect(host: &Host, mode: TransportMode) -> Client {
        ClientBuilder::new("esxi.example.com")
            .http_transport(host.clone())
            .transport(mode)
            .basic_authn("root", "p")
            .build()
            .unwrap()
    }

    #[test]
    fn auto_falls_back() {
        for hello in [Hello::NotFound, Hello::Fails] {
            let host = Host::default();
            host.set(|state| state.hello = hello);
            // Logs out when it is dropped.
            drop(connect(&host, TransportMode::Auto));
            assert_eq!(
                host.log(),
                [
                    "hello -",
                    "RetrieveServiceContent -",
                    "Login \"before\"",
                    "Logout \"S1\"",
                ]
            );
        }
    }

    #[test]
    fn a_changed_cookie_and_a_new_login() {
        let host = Host::default();
        let client = connect(&host, TransportMode::Soap);
        let folder = Folder::new(&client, "a");
        host.log();

        // The server may replace the cookie at any time.
        host.set(|state| state.new_cookie = Some("changed"));
        folder.name().unwrap();
        folder.name().unwrap();
        assert_eq!(
            host.log(),
            [
                "RetrievePropertiesEx \"S1\"",
                "RetrievePropertiesEx \"changed\""
            ]
        );

        // One property that can't be read, with status 200.
        host.set(|state| state.missing = Some("NoPermission"));
        match folder.name().unwrap_err() {
            Error::MethodFault(fault) => assert_eq!(fault.type_, Some(StructType::NoPermission)),
            other => panic!("{other:?}"),
        }
        host.set(|state| state.missing = Some("NotAuthenticated"));
        assert!(folder.name().unwrap_err().is_not_authenticated());
        let conn = client.connection();
        let on_conn = || ClientBuilder::from_connection(&conn).transport(TransportMode::Soap);
        // The first one kept the session, the second one ended it.
        assert_eq!(
            host.log(),
            [
                "RetrievePropertiesEx \"changed\"",
                "RetrievePropertiesEx \"changed\""
            ]
        );
        assert!(matches!(
            on_conn().build().map(|_| ()),
            Err(Error::LoginRequired)
        ));
        on_conn().basic_authn("root", "p").build().unwrap();

        host.set(|state| state.expired = true);
        assert!(folder.name().unwrap_err().is_not_authenticated());
        let again = on_conn().basic_authn("root", "p").build().unwrap();
        host.log();
        folder.name().unwrap();
        client.close().unwrap();
        drop(again);
        assert_eq!(host.log(), ["RetrievePropertiesEx \"S3\"", "Logout \"S3\""]);
    }
}
