//! What an application writes. Runs offline: `cargo run --example tour`.

use std::collections::VecDeque;
use std::sync::Mutex;

use vc_auto::api::cis::tagging::category::{CreateSpec, UpdateSpec};
use vc_auto::api::cis::tagging::category_model::Cardinality;
use vc_auto::api::cis::tagging::{Category, Tag};
use vc_auto::api::vapi::std::errors::error::Type as ErrorType;
use vc_auto::api::vapi::std::errors::InvalidArgument;
use vc_auto::api::vcenter::tagging::{categories, Categories};
use vc_auto::api::vcenter::vm as vm_models;
use vc_auto::api::vcenter::vm::power::State;
use vc_auto::api::vcenter::vm::GuestOs;
use vc_auto::api::vcenter::{vm, Vm};
use vc_auto::{
    Api, BoxFuture, Client, Connection, Error, ErrorDetail, Limits, Request, Response, Transport,
    TransportError, TransportErrorKind,
};

async fn tour(client: &Client) -> Result<(), Error> {
    // Plain CRUD.
    let categories = Category::new(client);
    let id = categories
        .create(&CreateSpec::new(
            "os",
            "Guest OS",
            Cardinality::Single,
            vec![],
        ))
        .await?;
    let model = categories.get(&id).await?;
    println!("{}: {:?}", model.name, model.cardinality);

    // Change one member.
    let change = UpdateSpec {
        description: Some("Guest operating system".into()),
        ..Default::default()
    };
    categories.update(&id, &change).await?;

    // An inline request object is just an argument.
    let tags = Tag::new(client).list_tags_for_category(&id).await?;
    println!("{} tags", tags.len());

    // Required members are arguments of `new`; set the rest by name.
    let vm_id = Vm::new(client)
        .create(&vm_models::CreateSpec {
            name: Some("db 3".into()),
            placement: Some(vm_models::PlacementSpec {
                folder: Some("group-v3".into()),
                cluster: Some("domain-c8".into()),
                datastore: Some("datastore-11".into()),
                ..Default::default()
            }),
            ..vm_models::CreateSpec::new(GuestOs::OtherLinux64)
        })
        .await?;
    println!("created {vm_id}");

    // An async call is a normal future, so the usual tools work.
    let (a, b) = tokio::join!(categories.get("a"), categories.get("b"));
    println!("{} and {}", a?.name, b?.name);

    // Many optional filters.
    let running = Vm::new(client)
        .list(&vm::ListOptions {
            names: vec!["db 1".into(), "db 2".into()],
            power_states: vec![State::PoweredOn],
            ..Default::default()
        })
        .await?;
    println!("{} running", running.len());

    // Pagination is an ordinary loop.
    let paged = Categories::new(client);
    let mut options = categories::ListOptions::default();
    loop {
        let page = paged.list(&options).await?;
        println!("page of {}", page.items.len());
        let Some(marker) = page.marker else { break };
        options.iterate = Some(categories::IterationSpec {
            marker: Some(marker),
            ..Default::default()
        });
    }

    // One error type; match on what the server said.
    match categories.get("gone").await {
        Ok(_) => println!("still there"),
        Err(e) if e.error_type() == Some(&ErrorType::NotFound) => println!("not found: {e}"),
        Err(e) => return Err(e),
    }

    // Full detail, when the type alone is not enough.
    if let Err(Error::Api(api)) = categories.get("bad").await {
        match api.detail() {
            ErrorDetail::Vapi(e) if e.error_type == Some(ErrorType::InvalidArgument) => {
                let concrete: Option<InvalidArgument> = api.decode();
                println!("invalid argument, concrete model: {}", concrete.is_some());
            }
            ErrorDetail::Oauth(e) => println!("oauth: {:?}", e.error),
            _ => println!("HTTP {}", api.status()),
        }
    }

    categories.delete(&id).await
}

struct Script(Mutex<VecDeque<(u16, &'static str)>>);

impl Transport for Script {
    fn send(
        &self,
        _origin: &str,
        request: Request,
        limits: Limits,
    ) -> BoxFuture<'_, Result<Response, TransportError>> {
        println!("  > {:?} {}", request.method, request.target);
        let next = self.0.lock().unwrap().pop_front();
        Box::pin(async move {
            let (status, body) = next.ok_or_else(|| {
                TransportError::new(TransportErrorKind::Other, false, "script exhausted")
            })?;
            Ok(Response::from_parts(status, vec![], body.into(), limits))
        })
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Error> {
    let script = Script(Mutex::new(VecDeque::from([
        (201, r#""cat/1""#),
        (
            200,
            r#"{"id":"cat/1","name":"os","description":"Guest OS","cardinality":"SINGLE","associable_types":[],"used_by":[]}"#,
        ),
        (204, ""),
        (200, r#"["tag-1"]"#),
        (201, r#""vm-42""#),
        (
            200,
            r#"{"id":"a","name":"a","description":"","cardinality":"SINGLE","associable_types":[],"used_by":[]}"#,
        ),
        (
            200,
            r#"{"id":"b","name":"b","description":"","cardinality":"SINGLE","associable_types":[],"used_by":[]}"#,
        ),
        (200, "[]"),
        (200, r#"{"items":[],"marker":"a+b/c="}"#),
        (200, r#"{"items":[]}"#),
        (
            404,
            r#"{"error_type":"NOT_FOUND","messages":[{"id":"x","default_message":"No such category","args":[]}]}"#,
        ),
        (400, r#"{"error_type":"INVALID_ARGUMENT","messages":[]}"#),
        (204, ""),
    ])));
    // A real application calls `login` instead of passing a session.
    let conn = Connection::builder("vc.example.com")
        .transport(script)
        .session(Api::Automation, "session")
        .build()?;
    let client = Client::from_connection(&conn).await?;
    tour(&client).await
}
