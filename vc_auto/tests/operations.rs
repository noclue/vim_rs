//! Exact wire output, checked without sending anything.
#![allow(deprecated)]

use std::collections::BTreeMap;

use vc_auto::api::cis::tagging::category::UpdateSpec;
use vc_auto::api::cis::tagging::{Category, Tag, TagAssociation};
use vc_auto::api::cis::tasks::ListOptions as TaskListOptions;
use vc_auto::api::cis::Tasks;
use vc_auto::api::content::library::Item;
use vc_auto::api::content::LibraryModel;
use vc_auto::api::content::{local_library, LocalLibrary};
use vc_auto::api::esx::hosts::software::connection_spec::AuthenticationType;
use vc_auto::api::esx::hosts::software::ConnectionSpec;
use vc_auto::api::esx::hosts::Software as HostSoftware;
use vc_auto::api::esx::settings::clusters::software::drafts::software::Components as DraftComponents;
use vc_auto::api::esx::settings::clusters::software::{Components, EffectiveComponents};
use vc_auto::api::esx::settings::clusters::Software;
use vc_auto::api::vapi::std::errors::error::Type as ErrorType;
use vc_auto::api::vapi::std::errors::{NotFound, Unauthenticated};
use vc_auto::api::vapi::std::DynamicId;
use vc_auto::api::vcenter::authentication::token::IssueSpec;
use vc_auto::api::vcenter::authentication::Token;
use vc_auto::api::vcenter::consumption_domains::zones::cluster::Associations;
use vc_auto::api::vcenter::datastore::DefaultPolicy;
use vc_auto::api::vcenter::namespace_management::software::Clusters;
use vc_auto::api::vcenter::tagging::categories::IterationSpec;
use vc_auto::api::vcenter::tagging::{categories, Categories};
use vc_auto::api::vcenter::vm::data_sets::Entries;
use vc_auto::api::vcenter::vm::guest::credentials::Type as CredentialsType;
use vc_auto::api::vcenter::vm::guest::Credentials;
use vc_auto::api::vcenter::vm::guest::Processes;
use vc_auto::api::vcenter::vm::power::State;
use vc_auto::api::vcenter::vm::CloneSpec;
use vc_auto::api::vcenter::{vm, Vm};
use vc_auto::{
    Api, BoxFuture, Call, Client, Connection, Error, ErrorDetail, Execute, Limits, Method, Request,
    Response, SansIo, Transport, TransportError, TransportErrorKind,
};

fn request<T>(call: &Call<T>) -> &Request {
    call.request().expect("encoded request")
}

fn body<T>(call: &Call<T>) -> &str {
    std::str::from_utf8(request(call).body.as_deref().unwrap()).unwrap()
}

fn reply<T>(call: Call<T>, status: u16, body: &str) -> Result<T, Error> {
    reply_within(Limits::default(), call, status, body)
}

fn reply_within<T>(limits: Limits, call: Call<T>, status: u16, body: &str) -> Result<T, Error> {
    let mut response = Response::new(status, vec![], limits);
    let _ = response.push(body.as_bytes());
    call.into_parts().unwrap().1.decode(response)
}

#[test]
fn path_segment_is_encoded_and_body_absent() {
    let call = Category::new(&SansIo).get("urn:a/b c");
    assert_eq!(request(&call).method, Method::Get);
    assert_eq!(
        request(&call).target,
        "/api/cis/tagging/category/urn%3Aa%2Fb%20c"
    );
    assert_eq!(request(&call).body, None);
    assert!(request(&call).headers.is_empty());
}

#[test]
fn patch_sends_only_the_changed_member() {
    let spec = UpdateSpec {
        description: Some("x".into()),
        ..Default::default()
    };
    let call = Category::new(&SansIo).update("c", &spec);
    assert_eq!(body(&call), r#"{"description":"x"}"#);
}

#[test]
fn inline_object_and_selector() {
    let call = Tag::new(&SansIo).list_tags_for_category("c");
    assert_eq!(
        request(&call).target,
        "/api/cis/tagging/tag?action=list-tags-for-category"
    );
    assert_eq!(body(&call), r#"{"category_id":"c"}"#);

    let vm = DynamicId::new("VirtualMachine", "vm-1");
    let call = TagAssociation::new(&SansIo).attach("t/1", &vm);
    assert_eq!(
        request(&call).target,
        "/api/cis/tagging/tag-association/t%2F1?action=attach"
    );
    assert_eq!(
        body(&call),
        r#"{"object_id":{"type":"VirtualMachine","id":"vm-1"}}"#
    );
    let call =
        TagAssociation::new(&SansIo).attach_multiple_tags_to_object(&vm, &["a".into(), "b".into()]);
    assert!(body(&call).ends_with(r#""tag_ids":["a","b"]}"#));
}

#[test]
fn query_lists_repeat_and_objects_explode() {
    let api = Vm::new(&SansIo);
    assert_eq!(
        request(&api.list(&Default::default())).target,
        "/api/vcenter/vm"
    );
    let call = api.list(&vm::ListOptions {
        names: vec!["a b".into(), "c&d".into()],
        power_states: vec![State::PoweredOn],
        ..Default::default()
    });
    assert_eq!(
        request(&call).target,
        "/api/vcenter/vm?names=a%20b&names=c%26d&power_states=POWERED_ON"
    );

    let call = Categories::new(&SansIo).list(&categories::ListOptions {
        names: vec![],
        iterate: Some(IterationSpec {
            marker: Some("a+b/c=".into()),
            page_size: Some(10),
            ..Default::default()
        }),
    });
    assert_eq!(
        request(&call).target,
        "/api/vcenter/tagging/categories?marker=a%2Bb%2Fc%3D&page_size=10"
    );
}

#[test]
fn task_selector_survives_and_returns_the_id() {
    let call = Software::new(&SansIo).apply_task("domain-c1", &Default::default());
    assert_eq!(
        request(&call).target,
        "/api/esx/settings/clusters/domain-c1/software?action=apply&vmw-task=true"
    );
    assert_eq!(reply(call, 202, r#""task-1""#).unwrap(), "task-1");
}

#[test]
fn errors_keep_status_type_and_body() {
    let api = Category::new(&SansIo);
    let err = reply(
        api.get("c"),
        404,
        r#"{"error_type":"NOT_FOUND","messages":[]}"#,
    )
    .unwrap_err();
    assert_eq!(err.status(), Some(404));
    assert!(err.api().unwrap().decode::<NotFound>().is_some());

    let err = reply(api.get("c"), 503, "<html>").unwrap_err();
    assert!(matches!(err.api().unwrap().detail(), ErrorDetail::Other));
    assert_eq!(err.api().unwrap().response().body(), b"<html>");

    assert!(matches!(
        reply(api.get("c"), 200, "{}"),
        Err(Error::Decode { .. })
    ));
    assert!(reply(api.delete("c"), 204, "").is_ok());
}

#[test]
fn error_families_are_told_apart() {
    let api = Category::new(&SansIo);
    let detail = |status, body: &str| match reply(api.get("c"), status, body) {
        Err(Error::Api(api)) => match api.detail() {
            ErrorDetail::Vapi(_) => "vapi",
            ErrorDetail::Oauth(_) => "oauth",
            _ => "other",
        },
        _ => "not an API error",
    };
    assert_eq!(
        detail(404, r#"{"error_type":"NOT_FOUND","messages":[]}"#),
        "vapi"
    );
    assert_eq!(detail(404, r#"{"messages":[]}"#), "vapi");
    assert_eq!(
        detail(400, r#"{"error":"invalid_client","challenge":"x"}"#),
        "oauth"
    );
    assert_eq!(detail(502, ""), "other");
}

#[test]
fn error_bodies_are_cut_and_success_bodies_fail() {
    let api = Category::new(&SansIo);
    let limits = {
        let mut limits = Limits::default();
        limits.error_body = 50;
        limits.success_body = 100;
        limits
    };
    let exact = format!("{:<50}", r#"{"error_type":"NOT_FOUND","messages":[]}"#);
    let err = reply_within(limits, api.get("c"), 404, &exact).unwrap_err();
    assert!(!err.api().unwrap().response().is_truncated());
    assert!(err.error_type().is_some());

    let long = format!(r#"{{"error_type":"NOT_FOUND","data":"{exact}","messages":[]}}"#);
    let err = reply_within(limits, api.get("c"), 404, &long).unwrap_err();
    let api_error = err.api().unwrap();
    assert!(api_error.response().is_truncated());
    assert_eq!(api_error.response().body(), &long.as_bytes()[..50]);
    assert_eq!((err.status(), err.error_type()), (Some(404), None));

    let long = format!("[{}]", " ".repeat(99));
    let err = reply_within(limits, api.list(), 200, &long).unwrap_err();
    assert!(matches!(err, Error::TooLarge { limit: 100, .. }));

    match reply_within(limits, api.list(), 200, &" ".repeat(90)) {
        Err(Error::Decode { response, .. }) => assert_eq!(response.body().len(), 50),
        _ => panic!("expected a decode error"),
    }
}

struct Offline;

impl Transport for Offline {
    fn send(
        &self,
        _: &str,
        _: Request,
        _: Limits,
    ) -> BoxFuture<'_, Result<Response, TransportError>> {
        let error = TransportError::new(TransportErrorKind::Connect, false, "offline");
        Box::pin(async { Err(error) })
    }
}

#[tokio::test]
async fn the_default_client_returns_futures() {
    let conn = Connection::builder("vc.example.com")
        .transport(Offline)
        .session(Api::Automation, "sess-1")
        .build()
        .unwrap();
    let api: Category = Category::new(&Client::from_connection(&conn).await.unwrap());
    let spawned = tokio::spawn(api.list()).await.unwrap();
    assert!(matches!(spawned, Err(Error::Transport(_))));
    let (a, b) = tokio::join!(api.get("a"), api.get("b"));
    assert!(a.is_err() && b.is_err());
}

/// Browser futures are not `Send`. Such a client needs no change in generated code.
#[tokio::test]
async fn a_client_may_return_non_send_futures() {
    #[derive(Clone)]
    struct Local(std::rc::Rc<()>);
    impl Execute for Local {
        type Output<T: Send + 'static> =
            std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, Error>>>>;
        fn execute<T: Send + 'static>(&self, call: Call<T>) -> Self::Output<T> {
            let held = self.0.clone();
            Box::pin(async move {
                let _held = held;
                let mut response = Response::new(200, vec![], Limits::default());
                let _ = response.push(br#"["c"]"#);
                call.into_parts().unwrap().1.decode(response)
            })
        }
    }
    let api = Category::new(&Local(Default::default()));
    assert_eq!(api.list().await.unwrap(), ["c"]);
}

#[test]
fn unsafe_path_values_fail_before_io() {
    let api = Category::new(&SansIo);
    for value in ["", ".", ".."] {
        let call = api.get(value);
        assert!(
            matches!(call.request(), Err(Error::Argument { .. })),
            "{value:?}"
        );
        assert!(matches!(call.into_parts(), Err(Error::Argument { .. })));
    }
}

#[test]
fn header_with_a_line_break_is_rejected() {
    let call = LocalLibrary::new(&SansIo).create(
        &LibraryModel {
            name: Some("lib".into()),
            ..Default::default()
        },
        &local_library::CreateOptions {
            client_token: Some("tok\nen".into()),
        },
    );
    assert!(matches!(call.request(), Err(Error::Argument { .. })));
}

#[test]
fn optional_header_and_empty_query_string() {
    let body = LibraryModel {
        name: Some("lib".into()),
        ..Default::default()
    };
    let call = LocalLibrary::new(&SansIo).create(&body, &Default::default());
    assert!(request(&call)
        .headers
        .iter()
        .all(|(name, _)| *name != "Client-Token"));

    let call = LocalLibrary::new(&SansIo).create(
        &body,
        &local_library::CreateOptions {
            client_token: Some("tok en".into()),
        },
    );
    assert_eq!(
        request(&call)
            .headers
            .iter()
            .find(|(name, _)| *name == "Client-Token")
            .map(|(_, value)| value.as_str()),
        Some("tok en")
    );

    let call = Item::new(&SansIo).list("");
    assert_eq!(
        request(&call).target,
        "/api/content/library/item?library_id="
    );
}

#[test]
fn inline_body_with_nothing_set_sends_nothing() {
    let call = Tasks::new(&SansIo).list(&TaskListOptions::default());
    assert_eq!(request(&call).target, "/api/cis/tasks?action=list");
    assert_eq!(request(&call).body, None);
    assert!(request(&call).headers.is_empty());
}

#[test]
fn optional_json_body_none_sends_nothing() {
    let call = DraftComponents::new(&SansIo).set("c", "d", "comp", None);
    assert_eq!(request(&call).body, None);
    assert!(request(&call).headers.is_empty());

    let call = DraftComponents::new(&SansIo).set("c", "d", "comp", Some("1.0"));
    assert_eq!(body(&call), r#""1.0""#);
}

#[test]
fn nullable_output_accepts_null_and_empty_body() {
    let api = DefaultPolicy::new(&SansIo);
    assert_eq!(reply(api.get("ds"), 200, "null").unwrap(), None);
    assert_eq!(reply(api.get("ds"), 200, "").unwrap(), None);
    assert_eq!(
        reply(api.get("ds"), 200, r#""policy-1""#)
            .unwrap()
            .as_deref(),
        Some("policy-1")
    );
    assert!(matches!(
        reply(api.get("ds"), 200, " "),
        Err(Error::Decode { .. })
    ));

    let components = Components::new(&SansIo);
    assert!(reply(components.get("c", "comp"), 200, "null")
        .unwrap()
        .is_none());
    assert!(reply(components.get("c", "comp"), 200, "")
        .unwrap()
        .is_none());
}

#[test]
fn empty_success_body_fails_for_a_required_value() {
    let err = reply(Category::new(&SansIo).list(), 200, "").unwrap_err();
    assert!(matches!(err, Error::Decode { .. }));
}

#[test]
fn form_body_uses_query_encoding() {
    let mut spec = IssueSpec::new("urn:ietf:params:oauth:grant-type:token-exchange");
    spec.scope = Some("a b".into());
    let call = Token::new(&SansIo).issue(&spec);
    assert_eq!(request(&call).target, "/api/vcenter/authentication/token");
    assert_eq!(
        request(&call)
            .headers
            .iter()
            .find(|(name, _)| *name == "content-type")
            .map(|(_, value)| value.as_str()),
        Some("application/x-www-form-urlencoded")
    );
    let encoded = body(&call);
    assert!(
        encoded.contains("grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Atoken-exchange")
    );
    assert!(encoded.contains("scope=a%20b"));
}

#[test]
fn declared_bare_query_is_supplied_by_the_parameter() {
    let call = Item::new(&SansIo).list("lib 1");
    assert_eq!(
        request(&call).target,
        "/api/content/library/item?library_id=lib%201"
    );
}

#[test]
fn undeclared_bare_query_is_kept() {
    let call = EffectiveComponents::new(&SansIo).list_with_removed_components("domain-c1");
    assert_eq!(
        request(&call).target,
        "/api/esx/settings/clusters/domain-c1/software/effective-components?with-removed-components"
    );
}

#[test]
fn integer_path_and_inline_credentials() {
    let credentials = Credentials::new(false, CredentialsType::UsernamePassword);
    let call = Processes::new(&SansIo).get("vm-1", 42, &credentials);
    assert_eq!(
        request(&call).target,
        "/api/vcenter/vm/vm-1/guest/processes/42?action=get"
    );
    assert!(body(&call).contains(r#""credentials""#));
}

#[test]
fn json_string_array_and_map_bodies() {
    let call = Entries::new(&SansIo).set("vm-1", "ds", "k", "hello world");
    assert_eq!(body(&call), r#""hello world""#);

    let call = Associations::new(&SansIo).add("zone-1", &["c1".into(), "c2".into()]);
    assert_eq!(body(&call), r#"["c1","c2"]"#);

    let mut specs = BTreeMap::new();
    specs.insert(
        "c1".into(),
        vc_auto::api::vcenter::namespace_management::software::clusters::UpgradeSpec::new("1.0"),
    );
    let call = Clusters::new(&SansIo).upgrade_multiple(&specs);
    assert!(body(&call).contains(r#""c1""#));
    assert!(body(&call).contains(r#""desired_version":"1.0""#));
}

#[test]
fn get_sends_its_body() {
    let spec = ConnectionSpec::new(AuthenticationType::Existing);
    let call = HostSoftware::new(&SansIo).get(&spec);
    assert_eq!(request(&call).method, Method::Get);
    assert!(request(&call).body.is_some());
    assert_eq!(
        request(&call)
            .headers
            .iter()
            .find(|(name, _)| *name == "content-type")
            .map(|(_, value)| value.as_str()),
        Some("application/json")
    );
}

#[test]
fn clone_method_keeps_its_name() {
    let call = Vm::new(&SansIo).clone(&CloneSpec::new("vm-1", "copy"));
    assert_eq!(request(&call).target, "/api/vcenter/vm?action=clone");
}

#[test]
fn debug_of_nested_error_data_is_safe() {
    let nested = format!("{}0{}", "[".repeat(10_000), "]".repeat(10_000));
    let payload = format!(
        r#"{{"error_type":"NOT_FOUND","messages":[],"data":{{"secret":{nested},"token":"s3cret"}}}}"#
    );
    let err = reply(Category::new(&SansIo).get("c"), 404, &payload).unwrap_err();
    let debug = format!("{err:?}");
    assert!(!debug.contains("s3cret"));
    assert!(!debug.contains(&nested[..32]));
    let display = format!("{err}");
    assert!(!display.contains("s3cret"));
    assert_eq!(err.error_type(), Some(&ErrorType::NotFound));
    let challenge = err.decode::<Unauthenticated>().and_then(|e| e.challenge);
    assert!(challenge.is_none());
}

#[test]
fn request_and_response_debug_hide_bodies() {
    let call =
        Category::new(&SansIo).create(&vc_auto::api::cis::tagging::category::CreateSpec::new(
            "os",
            "Guest OS",
            vc_auto::api::cis::tagging::category_model::Cardinality::Single,
            vec![],
        ));
    let debug = format!("{:?}", request(&call));
    assert!(!debug.contains("Guest OS"));
    assert!(debug.contains("body_len"));

    let mut response = Response::new(200, vec![], Limits::default());
    let _ = response.push(br#""session-secret""#);
    let debug = format!("{response:?}");
    assert!(!debug.contains("session-secret"));
}

#[test]
fn error_text_prefers_the_translation() {
    for (localized, expected) in [
        (r#","localized":"Kategorie fehlt""#, "Kategorie fehlt"),
        ("", "No such category"),
    ] {
        let body = format!(
            r#"{{"error_type":"NOT_FOUND","messages":[{{"id":"x","default_message":"No such category","args":[]{localized}}}]}}"#
        );
        let error = reply(Category::new(&SansIo).get("c"), 404, &body).unwrap_err();
        assert_eq!(error.to_string(), format!("HTTP 404 NotFound: {expected}"));
    }
}
