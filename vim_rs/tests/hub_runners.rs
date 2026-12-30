//! The hub in the background, on tokio and in threads, against a server that holds waits open.
//! Like vCenter, it compares states: it sends what is different from the last answer.
#![cfg(any(feature = "reqwest", feature = "blocking"))]

use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use vim_rs::types::structs::ManagedObjectReference;
use vim_rs::vc_core::{Limits, Request, Response, TransportError, TransportErrorKind};
use vim_rs::vim_updatable;

vim_updatable!(
    struct Vm: VirtualMachine {
        name = "name",
    }
);

const CONTENT: &str = r#"{"_typeName":"ServiceContent",
    "rootFolder":{"_typeName":"ManagedObjectReference","type":"Folder","value":"group-d1"},
    "propertyCollector":{"_typeName":"ManagedObjectReference","type":"PropertyCollector","value":"default"},
    "viewManager":{"_typeName":"ManagedObjectReference","type":"ViewManager","value":"vmgr"},
    "about":{"_typeName":"AboutInfo","name":"n","fullName":"f","vendor":"v","version":"8","build":"b",
        "osType":"o","productLineId":"p","apiType":"VirtualCenter","apiVersion":"8"}}"#;
const MS: Duration = Duration::from_millis(1);

fn mor(kind: &str, id: &str) -> String {
    format!(r#"{{"_typeName":"ManagedObjectReference","type":"{kind}","value":"{id}"}}"#)
}

fn task(id: &str) -> ManagedObjectReference {
    miniserde::json::from_str(&mor("Task", id)).unwrap()
}

/// Objects by ID, with the JSON of their only property.
type Objects = BTreeMap<String, String>;

#[derive(Default)]
struct State {
    log: Vec<String>,
    created: usize,
    version: usize,
    vms: Objects,
    /// The filter of the VMs, once it exists.
    vm_filter: Option<String>,
    task_filter: Option<String>,
    finished: Vec<String>,
    view: Vec<String>,
    /// What the client knows.
    sent: BTreeMap<String, Objects>,
    canceled: bool,
    ignore_cancel: bool,
    is_down: bool,
}

#[derive(Clone, Default)]
struct Server(Arc<(Mutex<State>, Condvar)>);

impl Server {
    fn change(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.0 .0.lock().unwrap());
        self.0 .1.notify_all();
    }

    fn calls(&self, name: &str) -> usize {
        let state = self.0 .0.lock().unwrap();
        state.log.iter().filter(|call| *call == name).count()
    }

    fn until(&self, name: &str, count: usize) {
        until(|| self.calls(name) >= count, name);
    }

    /// The wait is open, and nothing else is on its way.
    fn until_quiet(&self) {
        let mut last = 0;
        until(
            || {
                std::thread::sleep(MS * 20);
                let calls = self.0 .0.lock().unwrap().log.len();
                std::mem::replace(&mut last, calls) == calls
            },
            "quiet",
        );
    }

    fn handle(&self, request: Request) -> Result<Response, TransportError> {
        let method = request.target.rsplit('/').next().unwrap().to_string();
        let body = String::from_utf8(request.body.unwrap_or_default()).unwrap();
        let mut state = self.0 .0.lock().unwrap();
        state.log.push(method.clone());
        if state.is_down {
            return Err(broken());
        }
        let mut create = |kind: &str| {
            state.created += 1;
            mor(kind, &format!("{kind}{}", state.created))
        };
        let answer = match method.as_str() {
            "content" => CONTENT.into(),
            "CreatePropertyCollector" => create("PropertyCollector"),
            "CreateContainerView" => create("ContainerView"),
            "CreateListView" => create("ListView"),
            "CreateFilter" => {
                let filter = create("PropertyFilter");
                let id = Some(format!("PropertyFilter{}", state.created));
                if body.contains(r#""type":"Task""#) {
                    state.task_filter = id;
                } else {
                    state.vm_filter = id;
                }
                self.0 .1.notify_all();
                filter
            }
            "ModifyListView" => {
                let (add, remove) = body.split_once(r#""remove""#).unwrap();
                state
                    .view
                    .retain(|id| !remove.contains(&format!("\"{id}\"")));
                for id in ["t1", "t2", "t3"] {
                    if add.contains(&format!("\"{id}\"")) && !state.view.contains(&id.to_string()) {
                        state.view.push(id.into());
                    }
                }
                self.0 .1.notify_all();
                String::new()
            }
            "CancelWaitForUpdates" => {
                state.canceled = !state.ignore_cancel;
                self.0 .1.notify_all();
                String::new()
            }
            "info" => {
                let id = request.target.rsplit('/').nth(1).unwrap();
                task_info(id, state.finished.iter().any(|t| t == id))
            }
            "WaitForUpdatesEx" => {
                let seconds = body.split(r#""maxWaitSeconds":"#).nth(1).unwrap();
                let seconds = seconds.split([',', '}']).next().unwrap().parse().unwrap();
                let end = Instant::now() + Duration::from_secs(seconds);
                state.canceled = false;
                loop {
                    if state.is_down {
                        return Err(broken());
                    }
                    if std::mem::take(&mut state.canceled) {
                        let fault = br#"{"_typeName":"RequestCanceled"}"#.to_vec();
                        return Ok(Response::from_parts(500, vec![], fault, Limits::default()));
                    }
                    let updates = state.updates();
                    if !updates.is_empty() {
                        state.version += 1;
                        break format!(
                            r#"{{"_typeName":"UpdateSet","version":"{}","filterSet":[{updates}]}}"#,
                            state.version
                        );
                    }
                    let left = end.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        break String::new();
                    }
                    state = self.0 .1.wait_timeout(state, left).unwrap().0;
                }
            }
            _ => String::new(),
        };
        let status = if answer.is_empty() { 204 } else { 200 };
        let limits = Limits::default();
        Ok(Response::from_parts(status, vec![], answer.into(), limits))
    }
}

impl State {
    /// The differences to what the client knows.
    fn updates(&mut self) -> String {
        let tasks = self.view.iter().map(|id| {
            let is_finished = self.finished.contains(id);
            (id.clone(), task_info(id, is_finished))
        });
        let tasks: Objects = tasks.collect();
        let filters = [
            (&self.vm_filter, "VirtualMachine", "name", &self.vms),
            (&self.task_filter, "Task", "info", &tasks),
        ];
        let mut sets = Vec::new();
        for (filter, kind, property, now) in filters {
            let Some(filter) = filter else { continue };
            let known = self.sent.entry(filter.clone()).or_default();
            let mut objects = Vec::new();
            for (id, value) in now
                .iter()
                .filter(|(id, value)| known.get(*id) != Some(value))
            {
                let update = if known.contains_key(id) {
                    "modify"
                } else {
                    "enter"
                };
                objects.push(format!(
                    r#"{{"_typeName":"ObjectUpdate","kind":"{update}","obj":{},"changeSet":[{{"_typeName":"PropertyChange","name":"{property}","op":"assign","val":{value}}}]}}"#,
                    mor(kind, id)
                ));
            }
            for id in known.keys().filter(|id| !now.contains_key(*id)) {
                objects.push(format!(
                    r#"{{"_typeName":"ObjectUpdate","kind":"leave","obj":{}}}"#,
                    mor(kind, id)
                ));
            }
            if !objects.is_empty() {
                known.clone_from(now);
                sets.push(format!(
                    r#"{{"_typeName":"PropertyFilterUpdate","filter":{},"objectSet":[{}]}}"#,
                    mor("PropertyFilter", filter),
                    objects.join(",")
                ));
            }
        }
        sets.join(",")
    }

    fn add_vm(&mut self, id: &str, name: &str) {
        let name = format!(r#"{{"_typeName":"string","_value":"{name}"}}"#);
        self.vms.insert(id.into(), name);
    }
}

fn task_info(id: &str, is_finished: bool) -> String {
    let state = if is_finished { "success" } else { "running" };
    format!(
        r#"{{"_typeName":"TaskInfo","key":"{id}","task":{},"descriptionId":"d","state":"{state}","cancelled":false,"cancelable":false,"reason":{{"_typeName":"TaskReasonUser","userName":"u"}},"queueTime":"2026-01-01T00:00:00Z","eventChainId":1}}"#,
        mor("Task", id)
    )
}

fn broken() -> TransportError {
    TransportError::new(TransportErrorKind::Connect, false, "refused")
}

fn until(mut condition: impl FnMut() -> bool, what: &str) {
    let end = Instant::now() + Duration::from_secs(8);
    while !condition() {
        assert!(Instant::now() < end, "timeout: {what}");
        std::thread::sleep(MS * 2);
    }
}

/// The same tests for both runners. `$wait` is `.await` or nothing.
macro_rules! tests {
    ([$($test:tt)*] [$($async:tt)*] [$($wait:tt)*]) => {
        type Vms = Arc<RwLock<ObjectCache<Vm>>>;

        fn cache() -> (Vms, Box<dyn Cache + Send + Sync>) {
            let cache = Arc::new(RwLock::new(ObjectCache::new()));
            (cache.clone(), Box::new(ReadWriteCacheProxy::new(cache)))
        }

        fn names(vms: &Vms) -> Vec<String> {
            vms.read().unwrap().iter().map(|vm| vm.name.clone()).collect()
        }

        fn root() -> ManagedObjectReference {
            miniserde::json::from_str(&mor("Folder", "group-d1")).unwrap()
        }

        $($test)*
        $($async)* fn a_task_and_a_cache_join_an_open_wait() {
            let server = Server::default();
            let client = connect(&server)$($wait)*;
            let hub = start(builder(&client));
            let first = in_background(&hub, "t1");
            server.until("WaitForUpdatesEx", 1);
            server.until_quiet();

            // No wait ends for these, and none has to.
            let second = in_background(&hub, "t2");
            server.change(|s| s.add_vm("vm1", "one"));
            let (vms, proxy) = cache();
            hub.add_container_cache(proxy, &root())$($wait)*.unwrap();
            until(|| names(&vms) == ["one"], "the first VM");
            server.until("ModifyListView", 2);
            server.change(|s| s.finished.push("t2".into()));
            assert!(finish(second)$($wait)*.unwrap().is_none());
            server.change(|s| s.finished.push("t1".into()));
            assert!(finish(first)$($wait)*.unwrap().is_none());
            assert_eq!(server.calls("CreatePropertyCollector"), 1);
            hub.shutdown()$($wait)*;
        }

        $($test)*
        $($async)* fn a_finished_task_can_be_watched_again() {
            let server = Server::default();
            let client = connect(&server)$($wait)*;
            let tracker = TaskTracker::new(&client);
            server.change(|s| s.finished.push("t1".into()));
            let other = { let hub = tracker.clone(); in_background(&hub, "t2") };
            server.until("ModifyListView", 1);
            for _ in 0..3 {
                let started = Instant::now();
                assert!(tracker.wait_any(task("t1"))$($wait)*.unwrap().is_none());
                assert!(started.elapsed() < Duration::from_secs(1), "{:?}", started.elapsed());
            }
            tracker.shutdown()$($wait)*;
            let error = finish(other)$($wait)*.unwrap_err();
            assert!(error.to_string().contains("shutdown"), "{error}");
            // It starts again.
            assert!(tracker.wait_any(task("t1"))$($wait)*.unwrap().is_none());
            tracker.shutdown()$($wait)*;
            assert_eq!(server.calls("DestroyPropertyCollector"), 2);
        }

        $($test)*
        $($async)* fn changes_and_status() {
            let server = Server::default();
            server.change(|s| { s.add_vm("vm1", "one"); s.add_vm("vm2", "two") });
            let client = connect(&server)$($wait)*;
            let hub = start(builder(&client));
            let (vms, proxy) = cache();
            let id = hub.add_container_cache(proxy, &root())$($wait)*.unwrap();
            let mut changes = hub.changes();
            assert!(matches!(changes.next()$($wait)*, HubStatus::Working));
            assert_eq!(names(&vms), ["one", "two"]);

            server.change(|s| s.is_down = true);
            let HubStatus::Retrying { since, error } = changes.next()$($wait)* else {
                panic!("{:?}", hub.status());
            };
            assert!(since.elapsed() < Duration::from_secs(1));
            assert_eq!(error.kind(), ErrorKind::RemoteCommunication);
            // Survives, and catches up.
            server.change(|s| { s.is_down = false; s.add_vm("vm1", "uno") });
            while !matches!(changes.next()$($wait)*, HubStatus::Working) || names(&vms)[0] != "uno" {}

            hub.remove_cache(id)$($wait)*.unwrap();
            assert_eq!(server.calls("DestroyView"), 1);
            hub.shutdown()$($wait)*;
            hub.ended()$($wait)*.unwrap();
            for _ in 0..2 {
                assert!(matches!(changes.next()$($wait)*, HubStatus::Ended(Ok(()))));
            }
            let error = hub.wait_task(task("t1"))$($wait)*.unwrap_err();
            assert!(error.to_string().contains("shutdown"), "{error}");
        }

        $($test)*
        $($async)* fn an_outage_that_lasts() {
            let server = Server::default();
            let client = connect(&server)$($wait)*;
            let hub = start(builder(&client).give_up_after(Duration::from_millis(500)));
            server.change(|s| s.is_down = true);
            let error = hub.wait_task(task("t1"))$($wait)*.unwrap_err();
            assert_eq!(error.kind(), ErrorKind::RemoteCommunication);
            let ended = hub.ended()$($wait)*.unwrap_err();
            assert_eq!(ended.kind(), ErrorKind::RemoteCommunication);
        }

        $($test)*
        $($async)* fn shutdown_ends_an_open_wait() {
            for ignore_cancel in [false, true] {
                let server = Server::default();
                let client = connect(&server)$($wait)*;
                server.change(|s| s.ignore_cancel = ignore_cancel);
                let hub = start(builder(&client).max_wait(Duration::from_secs(2)));
                let waiter = in_background(&hub, "t1");
                server.until("WaitForUpdatesEx", 1);
                server.until_quiet();
                let started = Instant::now();
                hub.shutdown()$($wait)*;
                let took = started.elapsed();
                assert!(finish(waiter)$($wait)*.is_err());
                assert_eq!(server.calls("DestroyPropertyCollector"), 1);
                let limit = if ignore_cancel { 3000 } else { 500 };
                assert!(took < MS * limit, "{ignore_cancel} {took:?}");
                hub.shutdown()$($wait)*;
            }
        }

        $($test)*
        $($async)* fn two_trackers_on_one_hub() {
            let server = Server::default();
            let client = connect(&server)$($wait)*;
            let hub = start(builder(&client));
            let (one, two) = (TaskTracker::with_hub(&hub), TaskTracker::with_hub(&hub));
            let first = in_background(&one, "t1");
            let second = in_background(&two, "t2");
            server.until_quiet();
            one.shutdown()$($wait)*;
            assert!(finish(first)$($wait)*.is_err());
            server.change(|s| s.finished.push("t2".into()));
            assert!(finish(second)$($wait)*.unwrap().is_none());
            assert_eq!(server.calls("CreatePropertyCollector"), 1);
            assert!(matches!(hub.status(), HubStatus::Working));
        }

        $($test)*
        $($async)* fn a_supplied_collector_survives_and_the_last_handle_cleans_up() {
            let server = Server::default();
            let client = connect(&server)$($wait)*;
            let collector = PropertyCollector::new(&client, "mine");
            let hub = start(builder(&client).property_collector(collector));
            let (_vms, proxy) = cache();
            let vm: ManagedObjectReference =
                miniserde::json::from_str(&mor("VirtualMachine", "vm1")).unwrap();
            hub.add_list_cache(proxy, &[vm])$($wait)*.unwrap();
            let mut changes = hub.changes();
            server.until_quiet();
            let started = Instant::now();
            let copy = hub.clone();
            drop(hub);
            assert!(matches!(copy.status(), HubStatus::Working));
            drop(copy);
            assert!(started.elapsed() < MS * 100, "{:?}", started.elapsed());
            while !matches!(changes.next()$($wait)*, HubStatus::Ended(Ok(()))) {}
            assert_eq!(server.calls("DestroyPropertyFilter"), 1);
            assert_eq!(server.calls("DestroyView"), 1);
            assert_eq!(server.calls("DestroyPropertyCollector"), 0);
        }
    };
}

#[cfg(feature = "blocking")]
mod threads {
    use std::sync::RwLock;
    use std::thread::JoinHandle;

    use super::*;
    use vim_rs::blocking::hub::{Hub, HubBuilder, HubStatus};
    use vim_rs::blocking::{
        BlockingTransport, Client, ClientBuilder, PropertyCollector, TaskTracker,
    };
    use vim_rs::core::pc_cache::{Cache, ObjectCache, ReadWriteCacheProxy};
    use vim_rs::core::{ErrorKind, Result};
    use vim_rs::types::vim_any::VimAny;

    impl BlockingTransport for Server {
        fn send(
            &self,
            _: &str,
            request: Request,
            _: Limits,
        ) -> std::result::Result<Response, TransportError> {
            self.handle(request)
        }
    }

    fn connect(server: &Server) -> Client {
        let builder = ClientBuilder::new("vc.example.com").http_transport(server.clone());
        builder.api_release("8.0.3.0").build().unwrap()
    }

    fn builder(client: &Client) -> HubBuilder {
        HubBuilder::new(client)
    }

    fn start(builder: HubBuilder) -> Hub {
        builder.run_in_threads().unwrap()
    }

    trait Waits: Clone + Send + 'static {
        fn wait_for(&self, task: ManagedObjectReference) -> Result<Option<VimAny>>;
    }
    impl Waits for Hub {
        fn wait_for(&self, task: ManagedObjectReference) -> Result<Option<VimAny>> {
            self.wait_task(task)
        }
    }
    impl Waits for TaskTracker {
        fn wait_for(&self, task: ManagedObjectReference) -> Result<Option<VimAny>> {
            self.wait_any(task)
        }
    }

    type Waiter = JoinHandle<Result<Option<VimAny>>>;

    fn in_background(waits: &impl Waits, id: &str) -> Waiter {
        let (waits, task) = (waits.clone(), task(id));
        std::thread::spawn(move || waits.wait_for(task))
    }

    fn finish(waiter: Waiter) -> Result<Option<VimAny>> {
        waiter.join().unwrap()
    }

    tests!([#[test]] [] []);
}

#[cfg(feature = "reqwest")]
mod tokio_task {
    use std::sync::RwLock;

    use super::*;
    use tokio::task::JoinHandle;
    use vim_rs::core::hub::{Hub, HubBuilder, HubStatus};
    use vim_rs::core::pc_cache::{Cache, ObjectCache, ReadWriteCacheProxy};
    use vim_rs::core::{Client, ClientBuilder, ErrorKind, Result};
    use vim_rs::types::vim_any::VimAny;
    use vim_rs::vc_core::{BoxFuture, Transport};

    impl Transport for Server {
        fn send(
            &self,
            _: &str,
            request: Request,
            _: Limits,
        ) -> BoxFuture<'_, std::result::Result<Response, TransportError>> {
            let server = self.clone();
            let answer = tokio::task::spawn_blocking(move || server.handle(request));
            Box::pin(async { answer.await.unwrap() })
        }
    }

    /// The hub has sent the ID, but nobody has read it.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_dropped_add_removes_the_cache() {
        let server = Server::default();
        let client = connect(&server).await;
        let hub = start(builder(&client));
        let (_vms, proxy) = cache();
        let container = root();
        let mut add = Box::pin(hub.add_container_cache(proxy, &container));
        assert!(futures_now(add.as_mut()).is_none());
        server.until("WaitForUpdatesEx", 1);
        assert_eq!(server.calls("DestroyPropertyFilter"), 0);
        drop(add);
        server.until("DestroyPropertyFilter", 1);
        server.until("DestroyView", 1);

        // Who has read the ID keeps the cache.
        let (_vms, proxy) = cache();
        hub.add_container_cache(proxy, &container).await.unwrap();
        server.until_quiet();
        assert_eq!(server.calls("DestroyPropertyFilter"), 1);
        hub.shutdown().await;
    }

    fn futures_now<F: std::future::Future>(future: std::pin::Pin<&mut F>) -> Option<F::Output> {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match future.poll(&mut context) {
            std::task::Poll::Ready(output) => Some(output),
            std::task::Poll::Pending => None,
        }
    }

    async fn connect(server: &Server) -> Arc<Client> {
        let builder = ClientBuilder::new("vc.example.com").http_transport(server.clone());
        builder.api_release("8.0.3.0").build().await.unwrap()
    }

    fn builder(client: &Arc<Client>) -> HubBuilder {
        HubBuilder::new(client.clone())
    }

    fn start(builder: HubBuilder) -> Hub {
        builder.spawn().unwrap()
    }

    // The async types take the client in another form.
    #[derive(Clone)]
    struct TaskTracker(vim_rs::core::tasks::TaskTracker);
    impl TaskTracker {
        fn new(client: &Arc<Client>) -> Self {
            Self(vim_rs::core::tasks::TaskTracker::new(client.clone()))
        }
        fn with_hub(hub: &Hub) -> Self {
            Self(vim_rs::core::tasks::TaskTracker::with_hub(hub))
        }
        async fn wait_any(&self, task: ManagedObjectReference) -> Result<Option<VimAny>> {
            self.0.wait_any(task).await
        }
        async fn shutdown(&self) {
            self.0.shutdown().await;
        }
    }
    struct PropertyCollector;
    impl PropertyCollector {
        #[allow(clippy::new_ret_no_self)]
        fn new(client: &Arc<Client>, id: &str) -> vim_rs::mo::PropertyCollector {
            vim_rs::mo::PropertyCollector::new(client.clone(), id)
        }
    }

    trait Waits: Clone + Send + Sync + 'static {
        fn wait_for(&self, task: ManagedObjectReference) -> BoxFuture<'_, Result<Option<VimAny>>>;
    }
    impl Waits for Hub {
        fn wait_for(&self, task: ManagedObjectReference) -> BoxFuture<'_, Result<Option<VimAny>>> {
            Box::pin(self.wait_task(task))
        }
    }
    impl Waits for TaskTracker {
        fn wait_for(&self, task: ManagedObjectReference) -> BoxFuture<'_, Result<Option<VimAny>>> {
            Box::pin(self.wait_any(task))
        }
    }

    type Waiter = JoinHandle<Result<Option<VimAny>>>;

    fn in_background(waits: &impl Waits, id: &str) -> Waiter {
        let (waits, task) = (waits.clone(), task(id));
        tokio::spawn(async move { waits.wait_for(task).await })
    }

    async fn finish(waiter: Waiter) -> Result<Option<VimAny>> {
        waiter.await.unwrap()
    }

    tests!([#[tokio::test(flavor = "multi_thread", worker_threads = 4)]] [async] [.await]);

    #[test]
    fn needs_a_runtime() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let client = runtime.block_on(connect(&Server::default()));
        assert!(HubBuilder::new(client).spawn().is_err());
    }
}
