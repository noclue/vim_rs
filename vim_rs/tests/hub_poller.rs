//! `HubPoller` step by step, without any I/O or runtime, and its blocking version.

use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use vim_rs::core::hub::{HubBuilder, HubPoller};
use vim_rs::core::pc_cache::{
    Cache, CacheAction, ObjectCache, ObjectCacheListener, ReadWriteCacheProxy,
};
use vim_rs::core::{Client, ClientBuilder, Error, ErrorKind};
use vim_rs::types::enums::MoTypesEnum;
use vim_rs::types::structs::{ManagedObjectReference, ObjectUpdate};
use vim_rs::vc_core::sans_io::{Flow, Outbox, Outgoing};
use vim_rs::vc_core::{Limits, Request, Response, TransportError, TransportErrorKind};
use vim_rs::vim_updatable;

vim_updatable!(
    struct Vm: VirtualMachine {
        name = "name",
        host_name = "guest.host_name",
    }
);

const CONTENT: &str = r#"{"_typeName":"ServiceContent",
    "rootFolder":{"_typeName":"ManagedObjectReference","type":"Folder","value":"group-d1"},
    "propertyCollector":{"_typeName":"ManagedObjectReference","type":"PropertyCollector","value":"default"},
    "viewManager":{"_typeName":"ManagedObjectReference","type":"ViewManager","value":"vmgr"},
    "about":{"_typeName":"AboutInfo","name":"n","fullName":"f","vendor":"v","version":"8","build":"b",
        "osType":"o","productLineId":"p","apiType":"VirtualCenter","apiVersion":"8"}}"#;
const SECOND: Duration = Duration::from_secs(1);

fn mor(kind: &str, id: &str) -> String {
    format!(r#"{{"_typeName":"ManagedObjectReference","type":"{kind}","value":"{id}"}}"#)
}

/// `enter` updates for VMs, whose names are their IDs in capitals.
fn vms(version: &str, ids: &[&str]) -> String {
    let objects = ids.iter().map(|id| {
        let change = format!(
            r#"{{"_typeName":"PropertyChange","name":"name","op":"assign","val":{{"_typeName":"string","_value":"{}"}}}}"#,
            id.to_uppercase()
        );
        let obj = mor("VirtualMachine", id);
        format!(r#"{{"_typeName":"ObjectUpdate","kind":"enter","obj":{obj},"changeSet":[{change}]}}"#)
    });
    let objects: Vec<_> = objects.collect();
    update_set(version, &objects.join(","))
}

fn task_info() -> String {
    format!(
        r#"{{"_typeName":"TaskInfo","key":"t","task":{},"descriptionId":"d","state":"success","cancelled":false,"cancelable":false,"reason":{{"_typeName":"TaskReasonUser","userName":"u"}},"queueTime":"2026-01-01T00:00:00Z","eventChainId":1}}"#,
        mor("Task", "t")
    )
}

#[cfg(feature = "blocking")]
fn finished_task(version: &str) -> String {
    let info = task_info();
    let object = format!(
        r#"{{"_typeName":"ObjectUpdate","kind":"enter","obj":{},"changeSet":[{{"_typeName":"PropertyChange","name":"info","op":"assign","val":{info}}}]}}"#,
        mor("Task", "t")
    );
    update_set(version, &object)
}

fn update_set(version: &str, objects: &str) -> String {
    let filter = mor("PropertyFilter", "filter");
    format!(
        r#"{{"_typeName":"UpdateSet","version":"{version}","filterSet":[{{"_typeName":"PropertyFilterUpdate","filter":{filter},"objectSet":[{objects}]}}]}}"#
    )
}

fn method(request: &Request) -> &str {
    request.target.rsplit('/').next().unwrap()
}

/// The answer to everything but `WaitForUpdatesEx`.
fn answer(request: &Request) -> Response {
    let body = match method(request) {
        "content" => CONTENT.into(),
        "CreatePropertyCollector" => mor("PropertyCollector", "own"),
        "CreateContainerView" => mor("ContainerView", "view"),
        "CreateListView" => mor("ListView", "list"),
        "CreateFilter" => mor("PropertyFilter", "filter"),
        "info" => task_info(),
        _ => String::new(),
    };
    response(&body)
}

fn response(body: &str) -> Response {
    let status = if body.is_empty() { 204 } else { 200 };
    Response::from_parts(status, vec![], body.into(), Limits::default())
}

fn broken() -> TransportError {
    TransportError::new(TransportErrorKind::Connect, false, "refused")
}

/// Runs a flow until it ends, and returns the methods that it called.
fn drive<T>(
    outbox: &Outbox,
    future: impl std::future::Future<Output = T> + Send,
) -> (T, Vec<String>) {
    let mut flow = Flow::new(future);
    let mut log = Vec::new();
    loop {
        if let Some(result) = flow.step() {
            return (result, log);
        }
        let requests = outbox.take_requests();
        assert!(!requests.is_empty(), "stuck after {log:?}");
        for out in requests {
            log.push(method(&out.request).to_string());
            outbox.reply(out.id, Ok(answer(&out.request)));
        }
    }
}

fn connect() -> (Outbox, Arc<Client>, HubPoller) {
    let outbox = Outbox::new();
    let builder = ClientBuilder::new("vc.example.com").http_transport(outbox.clone());
    let (client, _) = drive(&outbox, builder.api_release("8.0.3.0").build());
    let client = client.unwrap();
    let hub = HubBuilder::new(client.clone()).poller().unwrap();
    (outbox, client, hub)
}

fn cache() -> (Arc<RwLock<ObjectCache<Vm>>>, Box<dyn Cache + Send + Sync>) {
    let cache = Arc::new(RwLock::new(ObjectCache::new()));
    (cache.clone(), Box::new(ReadWriteCacheProxy::new(cache)))
}

fn task() -> ManagedObjectReference {
    ManagedObjectReference {
        r#type: MoTypesEnum::Task,
        value: "t".into(),
    }
}

/// Polls until the wait is open, and drops the future.
fn open_wait(outbox: &Outbox, hub: &mut HubPoller) -> Outgoing {
    let mut flow = Flow::new(hub.poll(SECOND * 10));
    assert!(flow.step().is_none());
    let mut requests = outbox.take_requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(method(&requests[0].request), "WaitForUpdatesEx");
    requests.remove(0)
}

#[test]
fn a_dropped_poll_goes_on_and_shutdown_cancels_it() {
    let (outbox, client, mut hub) = connect();
    let root = client.service_content().root_folder.clone();
    let (vm, proxy) = cache();
    let (id, calls) = drive(&outbox, hub.add_container_cache(proxy, &root));
    id.unwrap();
    let expected = [
        "CreatePropertyCollector",
        "CreateContainerView",
        "CreateFilter",
    ];
    assert_eq!(calls, expected);

    // The first state of a new cache comes at once, or there is none.
    let wait = open_wait(&outbox, &mut hub);
    let body = String::from_utf8(wait.request.body.unwrap()).unwrap();
    assert!(body.contains(r#""maxWaitSeconds":0"#), "{body}");
    assert!(outbox.reply(wait.id, Ok(response(&vms("1", &["a", "b"])))));
    let (polled, calls) = drive(&outbox, hub.poll(SECOND));
    let polled = polled.unwrap();
    assert!(calls.is_empty() && polled.not_before.is_none() && !polled.idle);
    assert_eq!(vm.read().unwrap().get("b").unwrap().name, "B");

    // A command while the wait is open doesn't have to wait for it.
    let wait = open_wait(&outbox, &mut hub);
    let body = String::from_utf8(wait.request.body.clone().unwrap()).unwrap();
    assert!(body.contains(r#""maxWaitSeconds":10"#), "{body}");
    let (watch, calls) = drive(&outbox, hub.watch(task()));
    assert_eq!(calls, ["CreateListView", "CreateFilter", "ModifyListView"]);
    let mut watch = watch.unwrap();
    assert!(watch.take().is_none());

    // The first step hands out the cancel.
    let mut flow = Flow::new(hub.shutdown());
    assert!(flow.step().is_none());
    assert_eq!(
        watch.take().unwrap().unwrap_err().kind(),
        ErrorKind::Internal
    );
    assert!(watch.take().is_none());
    let mut calls = Vec::new();
    loop {
        let requests = outbox.take_requests();
        if requests.is_empty() {
            break;
        }
        for out in requests {
            calls.push(method(&out.request).to_string());
            outbox.reply(out.id, Ok(answer(&out.request)));
        }
        assert!(flow.step().is_none());
    }
    calls.sort();
    let filter = "DestroyPropertyFilter";
    let expected = [
        "CancelWaitForUpdates",
        "DestroyPropertyCollector",
        filter,
        filter,
        "DestroyView",
        "DestroyView",
    ];
    assert_eq!(calls, expected);
    outbox.reply(wait.id, Err(broken()));
    assert!(flow.step().unwrap().is_ok());
}

/// Otherwise a connection that goes silent would hang the hub.
#[test]
fn every_request_has_a_time_limit() {
    let (outbox, _client, mut hub) = connect();
    let mut flow = Flow::new(hub.watch(task()));
    assert!(flow.step().is_none());
    let create = outbox.take_requests().remove(0);
    assert_eq!(create.limits.timeout, Some(SECOND * 120));
    drop(flow);

    let (outbox, _client, mut hub) = connect();
    let _watch = drive(&outbox, hub.watch(task())).0.unwrap();
    let wait = open_wait(&outbox, &mut hub);
    assert_eq!(wait.limits.timeout, Some(SECOND * 130));
    let late = TransportError::new(TransportErrorKind::Timeout, true, "silent");
    outbox.reply(wait.id, Err(late));
    let polled = drive(&outbox, hub.poll(SECOND)).0.unwrap();
    assert!(polled.not_before.is_some());
}

#[test]
fn a_retry_pause_is_reported() {
    let (outbox, client, mut hub) = connect();
    let root = client.service_content().root_folder.clone();
    let (_vms, proxy) = cache();
    drive(&outbox, hub.add_container_cache(proxy, &root))
        .0
        .unwrap();
    let wait = open_wait(&outbox, &mut hub);
    outbox.reply(wait.id, Err(broken()));
    let (polled, _) = drive(&outbox, hub.poll(SECOND));
    let pause = polled.unwrap().not_before.unwrap() - Instant::now();
    assert!(pause > SECOND / 2 && pause <= SECOND, "{pause:?}");
    // Until then it does nothing.
    let (polled, calls) = drive(&outbox, hub.poll(SECOND));
    assert!(polled.unwrap().not_before.is_some() && calls.is_empty());

    // A command is sent anyway, and fails at once.
    let (_other, proxy) = cache();
    let mut flow = Flow::new(hub.add_container_cache(proxy, &root));
    assert!(flow.step().is_none());
    let request = outbox.take_requests().remove(0);
    outbox.reply(request.id, Err(broken()));
    let error = flow.step().unwrap().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::RemoteCommunication);
}

/// Without a leave update for the deleted VM.
#[test]
fn an_object_cache_after_a_resync() {
    let (outbox, client, mut hub) = connect();
    let root = client.service_content().root_folder.clone();
    let (vm, proxy) = cache();
    drive(&outbox, hub.add_container_cache(proxy, &root))
        .0
        .unwrap();
    let wait = open_wait(&outbox, &mut hub);
    outbox.reply(wait.id, Ok(response(&vms("1", &["a", "b"]))));
    drive(&outbox, hub.poll(SECOND)).0.unwrap();

    let wait = open_wait(&outbox, &mut hub);
    let fault = br#"{"_typeName":"InvalidCollectorVersion"}"#.to_vec();
    let fault = Response::from_parts(500, vec![], fault, Limits::default());
    outbox.reply(wait.id, Ok(fault));
    drive(&outbox, hub.poll(SECOND)).0.unwrap();
    let wait = open_wait(&outbox, &mut hub);
    let body = String::from_utf8(wait.request.body.unwrap()).unwrap();
    assert!(body.contains(r#""version":"""#), "{body}");
    outbox.reply(wait.id, Ok(response(&vms("1", &["b", "c"]))));
    drive(&outbox, hub.poll(SECOND)).0.unwrap();
    let names: Vec<_> = vm
        .read()
        .unwrap()
        .iter()
        .map(|vm| vm.name.clone())
        .collect();
    assert_eq!(names, ["B", "C"]);
}

fn vm_update(kind: &str, changes: &[(&str, &str)]) -> Vec<ObjectUpdate> {
    let changes = changes.iter().map(|(name, value)| {
        format!(
            r#"{{"_typeName":"PropertyChange","name":"{name}","op":"assign","val":{{"_typeName":"string","_value":"{value}"}}}}"#
        )
    });
    let changes: Vec<_> = changes.collect();
    let json = format!(
        r#"{{"_typeName":"ObjectUpdate","kind":"{kind}","obj":{},"changeSet":[{}]}}"#,
        mor("VirtualMachine", "a"),
        changes.join(",")
    );
    vec![miniserde::json::from_str(&json).unwrap()]
}

/// An `enter` for a known object is its whole state, a `modify` only what changed.
#[test]
fn an_enter_replaces_the_object() {
    let events = Events::default();
    let mut cache = ObjectCache::<Vm>::new_with_listener(Box::new(Log(events.clone())));
    let host = ("guest.hostName", "h");
    let enter = vm_update("enter", &[("name", "one"), host]);
    cache.process_update(enter).unwrap();
    let modify = vm_update("modify", &[("name", "two")]);
    cache.process_update(modify).unwrap();
    assert_eq!(cache["a"].host_name.as_deref(), Some("h"));

    let enter = vm_update("enter", &[("name", "three")]);
    cache.process_update(enter).unwrap();
    assert_eq!(cache["a"].name, "three");
    assert_eq!(cache["a"].host_name, None);

    // Without a value that it needs, for example after losing a permission.
    cache.process_update(vm_update("enter", &[host])).unwrap();
    assert!(cache.is_empty());
    let expected = ["new one", "update two", "update three", "remove three"];
    assert_eq!(*events.lock().unwrap(), expected);
}

type Events = Arc<Mutex<Vec<String>>>;

struct Log(Events);

impl Log {
    fn add(&self, text: String) -> CacheAction {
        self.0.lock().unwrap().push(text);
        CacheAction::Keep
    }
}

impl ObjectCacheListener<Vm> for Log {
    fn on_new(&mut self, vm: &Vm) -> CacheAction {
        self.add(format!("new {}", vm.name))
    }

    fn on_update(&mut self, vm: &Vm) -> CacheAction {
        self.add(format!("update {}", vm.name))
    }

    fn on_remove(&mut self, vm: Vm) {
        self.add(format!("remove {}", vm.name));
    }

    fn on_error(&mut self, error: &Error) {
        self.add(format!("lost session: {}", error.is_not_authenticated()));
    }
}

#[test]
fn a_lost_session_ends_the_hub() {
    let (outbox, client, mut hub) = connect();
    let root = client.service_content().root_folder.clone();
    let events = Events::default();
    let cache = ObjectCache::new_with_listener(Box::new(Log(events.clone())));
    let cache = Box::new(ReadWriteCacheProxy::new(Arc::new(RwLock::new(cache))));
    let added = drive(&outbox, hub.add_container_cache(cache, &root)).0;
    added.unwrap();
    let mut watch = drive(&outbox, hub.watch(task())).0.unwrap();
    let wait = open_wait(&outbox, &mut hub);
    let fault = br#"{"_typeName":"NotAuthenticated"}"#.to_vec();
    let fault = Response::from_parts(500, vec![], fault, Limits::default());
    outbox.reply(wait.id, Ok(fault));
    for _ in 0..2 {
        let error = drive(&outbox, hub.poll(SECOND)).0.unwrap_err();
        assert!(error.is_not_authenticated());
    }
    assert!(watch.take().unwrap().unwrap_err().is_not_authenticated());
    assert_eq!(*events.lock().unwrap(), ["lost session: true"]);
}

#[cfg(feature = "blocking")]
#[test]
fn blocking_wait_for_a_task() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use vim_rs::blocking::{hub::HubBuilder, BlockingTransport, ClientBuilder};

    #[derive(Default)]
    struct Server(AtomicUsize);
    impl BlockingTransport for Server {
        fn send(&self, _: &str, request: Request, _: Limits) -> Result<Response, TransportError> {
            if method(&request) != "WaitForUpdatesEx" {
                return Ok(answer(&request));
            }
            match self.0.fetch_add(1, Ordering::Relaxed) {
                // It retries after a second.
                0 => Err(broken()),
                1 => Ok(response("")),
                _ => Ok(response(&finished_task("1"))),
            }
        }
    }

    let builder = ClientBuilder::new("vc.example.com").http_transport(Server::default());
    let client = builder.api_release("8.0.3.0").build().unwrap();
    let mut hub = HubBuilder::new(&client).poller().unwrap();
    assert!(hub.poll(Duration::MAX).unwrap().idle);
    let started = Instant::now();
    assert!(hub.wait_task(task()).unwrap().is_none());
    let took = started.elapsed();
    assert!(took >= SECOND && took < SECOND * 5, "{took:?}");
    // The server doesn't send it again. So the hub reads it, and doesn't wait.
    let started = Instant::now();
    assert!(hub.wait_task(task()).unwrap().is_none());
    assert!(started.elapsed() < SECOND, "{:?}", started.elapsed());
    hub.shutdown().unwrap();
}

#[cfg(feature = "blocking")]
#[test]
fn blocking_wait_for_an_unknown_task() {
    use vim_rs::blocking::{hub::HubBuilder, BlockingTransport, ClientBuilder};

    struct Server;
    impl BlockingTransport for Server {
        fn send(&self, _: &str, request: Request, _: Limits) -> Result<Response, TransportError> {
            Ok(match method(&request) {
                "ModifyListView" => response(&format!("[{}]", mor("Task", "t"))),
                _ => answer(&request),
            })
        }
    }

    let builder = ClientBuilder::new("vc.example.com").http_transport(Server);
    let client = builder.api_release("8.0.3.0").build().unwrap();
    let mut hub = HubBuilder::new(&client).poller().unwrap();
    let started = Instant::now();
    let error = hub.wait_task(task()).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::TaskNotFound);
    assert!(started.elapsed() < SECOND, "{:?}", started.elapsed());
}
