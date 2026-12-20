//! Login, the same call through both clients, and error handling.
//!
//! `cargo run --example clients --all-features`

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use vc_auto::bindings::cis::tagging::Category;
use vc_auto::bindings::cis::Session;
use vc_auto::bindings::vapi::std::errors::error::Type as ErrorType;
use vc_auto::{Auth, Client, Error, ReqwestTransport, UreqClient};

const CATEGORY: &str = r#"{"id":"cat/1","name":"os","description":"Guest OS","cardinality":"SINGLE","associable_types":[],"used_by":[]}"#;
const NOT_FOUND: &str = r#"{"error_type":"NOT_FOUND","messages":[{"id":"x","default_message":"No such category","args":[]}]}"#;

fn main() -> Result<(), Error> {
    let origin = start_server();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();

    let login = ReqwestTransport::new(
        &origin,
        Auth::Login {
            username: "admin".into(),
            password: "secret".into(),
        },
        reqwest::Client::builder(),
    )?;
    let session = runtime.block_on(Session::new(&Client::new(login.clone())).create())?;
    let async_client = Client::new(login.with_auth(Auth::Session(session.clone()))?);
    let model = runtime.block_on(Category::new(&async_client).get("cat/1"))?;
    println!("reqwest: {}", model.name);

    match runtime.block_on(Category::new(&async_client).get("gone")) {
        Ok(_) => println!("still there"),
        Err(e) if e.error_type() == Some(&ErrorType::NotFound) => println!("reqwest: {e}"),
        Err(e) => return Err(e),
    }

    let blocking = UreqClient::new(
        &origin,
        Auth::Session(session),
        ureq::Agent::new_with_defaults(),
    )?;
    let model = Category::new(&blocking).get("cat/1")?;
    println!("ureq: {}", model.name);
    match Category::new(&blocking).get("gone") {
        Ok(_) => println!("still there"),
        Err(e) if e.error_type() == Some(&ErrorType::NotFound) => println!("ureq: {e}"),
        Err(e) => return Err(e),
    }
    Ok(())
}

fn start_server() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = vec![0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let text = String::from_utf8_lossy(&buf[..n]);
            let (status, body) = if text.starts_with("POST /api/session") {
                (201, r#""sess-1""#)
            } else if text.contains("GET /api/cis/tagging/category/gone") {
                (404, NOT_FOUND)
            } else {
                (200, CATEGORY)
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    origin
}
