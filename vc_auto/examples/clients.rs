//! Login, the same call through both clients, and error handling.
//!
//! `cargo run --example clients --all-features`

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use vc_auto::api::cis::tagging::Category;
use vc_auto::api::vapi::std::errors::error::Type as ErrorType;
use vc_auto::{blocking, Client, Connection, Credentials, Error};

const CATEGORY: &str = r#"{"id":"cat/1","name":"os","description":"Guest OS","cardinality":"SINGLE","associable_types":[],"used_by":[]}"#;
const NOT_FOUND: &str = r#"{"error_type":"NOT_FOUND","messages":[{"id":"x","default_message":"No such category","args":[]}]}"#;

fn main() -> Result<(), Error> {
    let origin = start_server();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();

    let credentials = Credentials::password("admin", "secret");

    let conn = Connection::builder(&origin).build()?;
    runtime.block_on(conn.login(&credentials))?;
    let async_client = runtime.block_on(Client::from_connection(&conn))?;
    let model = runtime.block_on(Category::new(&async_client).get("cat/1"))?;
    println!("reqwest: {}", model.name);

    match runtime.block_on(Category::new(&async_client).get("gone")) {
        Ok(_) => println!("still there"),
        Err(e) if e.error_type() == Some(&ErrorType::NotFound) => println!("reqwest: {e}"),
        Err(e) => return Err(e),
    }

    runtime.block_on(async_client.close())?;

    let conn = blocking::Connection::builder(&origin).build()?;
    conn.login(&credentials)?;
    let blocking = blocking::Client::from_connection(&conn)?;
    let model = Category::new(&blocking).get("cat/1")?;
    println!("ureq: {}", model.name);
    match Category::new(&blocking).get("gone") {
        Ok(_) => println!("still there"),
        Err(e) if e.error_type() == Some(&ErrorType::NotFound) => println!("ureq: {e}"),
        Err(e) => return Err(e),
    }
    blocking.close()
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
