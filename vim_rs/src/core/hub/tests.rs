//! The rules of the hub, on [`HubCore`] alone. The tests play the server and the clock.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::oneshot::{self, Receiver};
use vc_core::{HttpError, Limits, Response, TransportError, TransportErrorKind};

use super::state::*;
use super::CacheId;
use crate::core::client::Error as ClientError;
use crate::core::error::{Error, ErrorKind, Result};
use crate::core::pc_cache::Cache;
use crate::types::enums::MoTypesEnum;
use crate::types::structs::{ManagedObjectReference, ObjectUpdate, PropertySpec, UpdateSet};
use crate::types::vim_any::VimAny;

type Events = Arc<Mutex<Vec<String>>>;

/// Writes down what happens to it.
struct Recorder {
    events: Events,
    fail: bool,
}

impl Cache for Recorder {
    fn prop_spec(&self) -> Result<PropertySpec> {
        Ok(PropertySpec {
            all: None,
            path_set: Some(vec!["name".into()]),
            r#type: "VirtualMachine".into(),
        })
    }

    fn process_update(&mut self, updates: Vec<ObjectUpdate>) -> Result<()> {
        if self.fail {
            return Err(Error::no_data_found());
        }
        let ids = updates.into_iter().map(|u| u.obj.value);
        self.events.lock().unwrap().extend(ids);
        Ok(())
    }

    fn begin_resync(&mut self) {
        self.events.lock().unwrap().push("begin".into());
    }

    fn end_resync(&mut self) -> Result<()> {
        self.events.lock().unwrap().push("end".into());
        Ok(())
    }

    fn on_error(&mut self, _: &Error) {
        self.events.lock().unwrap().push("error".into());
    }
}

fn take(events: &Events) -> Vec<String> {
    std::mem::take(&mut events.lock().unwrap())
}

fn mor(kind: MoTypesEnum, id: &str) -> ManagedObjectReference {
    ManagedObjectReference {
        r#type: kind,
        value: id.into(),
    }
}

fn task(id: &str) -> ManagedObjectReference {
    mor(MoTypesEnum::Task, id)
}

fn fault(name: &str, object: Option<(&str, &str)>) -> ClientError {
    let object = object.map_or(String::new(), |(kind, id)| {
        format!(r#","obj":{{"_typeName":"ManagedObjectReference","type":"{kind}","value":"{id}"}}"#)
    });
    let json = format!(r#"{{"_typeName":"{name}"{object}}}"#);
    ClientError::MethodFault(Arc::new(miniserde::json::from_str(&json).unwrap()))
}

fn broken() -> ClientError {
    TransportError::new(TransportErrorKind::Connect, false, "refused").into()
}

fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

type Reply = std::result::Result<HubValue, ClientError>;
type Watch = Receiver<Result<Option<VimAny>>>;

struct Hub {
    core: HubCore,
    now: Instant,
    objects: usize,
    /// Calls that `next` returned, in words.
    wait: Option<CallId>,
    /// Of the last wait
    max_wait: i32,
}

impl Hub {
    fn new() -> Self {
        Self::with(|_| {})
    }

    fn with(change: impl FnOnce(&mut Config)) -> Self {
        let mut config = Config {
            collector: None,
            max_wait_seconds: 10,
            idle_cleanup: secs(30),
            give_up_after: secs(300),
            closing_time: secs(10),
            for_vcsim: false,
        };
        change(&mut config);
        Self {
            core: HubCore::new(config),
            now: Instant::now(),
            objects: 0,
            wait: None,
            max_wait: -1,
        }
    }

    fn next(&mut self) -> Option<(CallId, String)> {
        let (id, call) = self.core.next_call(self.now, true)?;
        let ids = |tasks: Vec<ManagedObjectReference>| {
            let ids: Vec<_> = tasks.into_iter().map(|t| t.value).collect();
            ids.join(",")
        };
        let text = match call {
            HubCall::CreateCollector => "+collector".into(),
            HubCall::DestroyCollector(c) => format!("-{}", c.value),
            HubCall::CreateContainerView { container, kind } => {
                format!("+view of {kind} in {}", container.value)
            }
            HubCall::CreateListView(objects) if objects.is_empty() => "+list".into(),
            HubCall::CreateListView(objects) => format!("+list of {}", ids(objects)),
            HubCall::DestroyView(v) => format!("-{}", v.value),
            HubCall::AddToListView(_, tasks) => format!("add {}", ids(tasks)),
            HubCall::RemoveFromListView(_, tasks) => format!("remove {}", ids(tasks)),
            HubCall::CreateFilter { spec, .. } => format!("+filter {}", spec.prop_set[0].r#type),
            HubCall::DestroyFilter(f) => format!("-{}", f.value),
            HubCall::Wait {
                version,
                max_wait_seconds,
                ..
            } => {
                self.wait = Some(id);
                self.max_wait = max_wait_seconds;
                format!("wait '{version}'")
            }
            HubCall::ReadTask(task) => format!("read {}", task.value),
            HubCall::CancelWait(_) => "cancel".into(),
        };
        Some((id, text))
    }

    /// The next call, which must be this one.
    fn expect(&mut self, text: &str) -> CallId {
        let (id, call) = self.next().unwrap_or_else(|| panic!("no call, not {text}"));
        assert_eq!(call, text);
        id
    }

    fn reply(&mut self, id: CallId, reply: Reply) {
        self.core.reply(id, self.now, reply);
    }

    /// Answers calls that work, until a wait starts or nothing is left to do.
    fn serve(&mut self) -> Vec<String> {
        let mut log = Vec::new();
        while let Some((id, call)) = self.next() {
            log.push(call.clone());
            if call.starts_with("wait") {
                break;
            }
            self.answer(id, &call);
        }
        log
    }

    fn answer(&mut self, id: CallId, call: &str) {
        let mut object = |kind, name: &str| {
            self.objects += 1;
            HubValue::Object(mor(kind, &format!("{name}{}", self.objects)))
        };
        let value = match call.split(' ').next().unwrap() {
            "+collector" => object(MoTypesEnum::PropertyCollector, "pc"),
            "+view" => object(MoTypesEnum::ContainerView, "view"),
            "+list" => object(MoTypesEnum::ListView, "list"),
            "+filter" => object(MoTypesEnum::PropertyFilter, "filter"),
            "add" => HubValue::Unresolved(vec![]),
            "read" => read_state(&call[5..], "success"),
            _ => HubValue::None,
        };
        self.reply(id, Ok(value));
    }

    /// Answers the open wait with updates of `(filter, object updates)`.
    fn updates(&mut self, version: &str, truncated: bool, filters: &[(&str, String)]) {
        let filters: Vec<_> = filters
            .iter()
            .map(|(filter, objects)| {
                format!(
                    r#"{{"_typeName":"PropertyFilterUpdate","filter":{{"_typeName":"ManagedObjectReference","type":"PropertyFilter","value":"{filter}"}},"objectSet":[{objects}]}}"#
                )
            })
            .collect();
        let json = format!(
            r#"{{"_typeName":"UpdateSet","version":"{version}","truncated":{truncated},"filterSet":[{}]}}"#,
            filters.join(",")
        );
        let set: UpdateSet = miniserde::json::from_str(&json).unwrap();
        self.wait_reply(Ok(HubValue::Updates(Some(set))));
    }

    fn wait_reply(&mut self, reply: Reply) {
        let id = self.wait.take().expect("no open wait");
        self.reply(id, reply);
    }

    fn cache(&mut self, direct: bool) -> (Events, Receiver<Result<CacheId>>) {
        self.cache_with(direct, false)
    }

    fn cache_with(&mut self, direct: bool, fail: bool) -> (Events, Receiver<Result<CacheId>>) {
        let events = Events::default();
        let cache = Box::new(Recorder {
            events: events.clone(),
            fail,
        });
        let (done, result) = oneshot::channel();
        let target = CacheTarget::Container(mor(MoTypesEnum::Folder, "root"));
        self.core.command(Command::AddCache {
            cache,
            target,
            direct,
            done,
        });
        (events, result)
    }

    fn watch(&mut self, id: &str) -> Watch {
        let (done, result) = oneshot::channel();
        self.core.command(Command::WatchTask {
            task: task(id),
            added: None,
            done,
        });
        result
    }
}

impl Hub {
    /// Like `HubPoller::watch`: also tells when the server has the task.
    fn watch_direct(&mut self, id: &str) -> (Receiver<Result<()>>, Watch) {
        let ((done, result), (added, is_added)) = (oneshot::channel(), oneshot::channel());
        self.core.command(Command::WatchTask {
            task: task(id),
            added: Some(added),
            done,
        });
        (is_added, result)
    }

    fn remove_cache(&mut self, id: CacheId) -> Receiver<Result<()>> {
        let (done, removed) = oneshot::channel();
        let direct = false;
        self.core.command(Command::RemoveCache { id, direct, done });
        removed
    }
}

fn object(kind: &str, mo_type: &str, id: &str, changes: &str) -> String {
    format!(
        r#"{{"_typeName":"ObjectUpdate","kind":"{kind}","obj":{{"_typeName":"ManagedObjectReference","type":"{mo_type}","value":"{id}"}},"changeSet":[{changes}]}}"#
    )
}

fn vm(id: &str) -> String {
    object("enter", "VirtualMachine", id, "")
}

fn task_info(id: &str, state: &str) -> String {
    let error = match state {
        "error" => r#","error":{"_typeName":"Timedout"}"#,
        _ => "",
    };
    format!(
        r#"{{"_typeName":"TaskInfo","key":"{id}","task":{{"_typeName":"ManagedObjectReference","type":"Task","value":"{id}"}},"descriptionId":"d","state":"{state}","cancelled":false,"cancelable":false,"reason":{{"_typeName":"TaskReasonUser","userName":"u"}},"queueTime":"2026-01-01T00:00:00Z","eventChainId":1,"result":{{"_typeName":"string","_value":"done"}}{error}}}"#
    )
}

fn task_state(id: &str, state: &str) -> String {
    let info = task_info(id, state);
    let info =
        format!(r#"{{"_typeName":"PropertyChange","name":"info","op":"assign","val":{info}}}"#);
    object("enter", "Task", id, &info)
}

fn read_state(id: &str, state: &str) -> HubValue {
    HubValue::Task(miniserde::json::from_str(&task_info(id, state)).unwrap())
}

fn kind(watch: &mut Watch) -> std::result::Result<bool, ErrorKind> {
    let result = watch.try_recv().expect("no result yet");
    result.map(|v| v.is_some()).map_err(|e| e.kind())
}

fn is_open(watch: &mut Watch) -> bool {
    matches!(watch.try_recv(), Err(oneshot::error::TryRecvError::Empty))
}

// ---------------------------------------------------------------- rule 1 and 3

#[test]
fn one_wait_and_one_other_call() {
    let mut hub = Hub::new();
    let (first, mut added) = hub.cache(false);
    assert_eq!(
        hub.serve(),
        [
            "+collector",
            "+view of VirtualMachine in root",
            "+filter VirtualMachine",
            "wait ''"
        ]
    );
    added.try_recv().unwrap().unwrap();

    // More work while the wait is open.
    let (second, _added) = hub.cache(false);
    let (_third, _added) = hub.cache(false);
    let view = hub.expect("+view of VirtualMachine in root");
    assert!(hub.next().is_none());
    hub.answer(view, "+view");
    let filter = hub.expect("+filter VirtualMachine");

    // The server can send the objects of a filter before we know its ID.
    hub.updates("1", false, &[("filter3", vm("a")), ("filter5", vm("b"))]);
    assert_eq!(take(&first), ["a"]);
    assert!(take(&second).is_empty());
    hub.answer(filter, "+filter");
    assert_eq!(take(&second), ["b"]);
    assert_eq!(hub.serve().last().unwrap(), "wait '1'");
}

#[test]
fn a_new_filter_cancels_the_wait_only_on_request() {
    for enabled in [false, true] {
        let mut hub = Hub::with(|c| c.for_vcsim = enabled);
        let (first, _added) = hub.cache(false);
        hub.serve();
        let (second, _added) = hub.cache(false);
        let calls = hub.serve();
        assert_eq!(calls.last().unwrap() == "cancel", enabled);
        if enabled {
            hub.wait_reply(Err(fault("RequestCanceled", None)));
            assert_eq!(hub.serve(), ["wait ''"]);
            // No resync: the simulator sends only what is new.
            assert!(take(&first).is_empty() && take(&second).is_empty());
        }
    }
}

// ---------------------------------------------------------------- rule 2

#[test]
fn an_idle_hub_cleans_up_after_a_while() {
    let mut hub = Hub::new();
    let mut watch = hub.watch("t1");
    assert_eq!(
        hub.serve(),
        ["+collector", "+list", "+filter Task", "add t1", "wait ''"]
    );
    hub.updates("1", false, &[("filter3", task_state("t1", "success"))]);
    assert_eq!(kind(&mut watch), Ok(true));
    assert_eq!(hub.serve(), ["remove t1"]);
    assert!(!hub.core.is_idle());
    assert_eq!(hub.core.not_before(), Some(hub.now + secs(30)));

    // New work before that uses the same objects.
    hub.now += secs(29);
    let watch = hub.watch("t2");
    assert_eq!(hub.serve(), ["add t2", "wait '1'"]);
    drop(watch);
    hub.wait_reply(Ok(HubValue::Updates(None)));
    assert_eq!(hub.serve(), ["remove t2"]);

    hub.now += secs(29);
    assert!(hub.next().is_none());
    hub.now += secs(1);
    assert_eq!(hub.serve(), ["-filter3", "-list2", "-pc1"]);
    assert!(hub.core.is_idle());
    assert_eq!(hub.core.not_before(), None);

    let _watch = hub.watch("t3");
    assert_eq!(hub.serve().first().unwrap(), "+collector");
}

// ---------------------------------------------------------------- rule 4 and 8

#[test]
fn truncated_updates_and_a_resync() {
    let mut hub = Hub::new();
    let (cache, _added) = hub.cache(false);
    let mut kept = hub.watch("kept");
    let mut lost = hub.watch("lost");
    hub.serve();
    hub.updates("1", true, &[("filter3", vm("a"))]);
    assert_eq!(hub.serve(), ["wait '1'"]);
    hub.wait_reply(Err(fault("InvalidCollectorVersion", None)));
    take(&cache);

    assert_eq!(hub.serve(), ["wait ''"]);
    assert_eq!(take(&cache), ["begin"]);
    // Added after the wait has started, so they may be missing in its answer.
    let (late, _added) = hub.cache(false);
    let mut late_task = hub.watch("late");
    hub.serve();
    hub.updates("7", true, &[("filter3", vm("a"))]);
    assert_eq!(take(&cache), ["a"]);
    assert!(is_open(&mut lost));
    assert_eq!(hub.serve(), ["wait '7'"]);
    hub.updates("8", false, &[("filter5", task_state("kept", "running"))]);
    assert_eq!(take(&cache), ["end"]);
    assert!(take(&late).is_empty());
    assert_eq!(kind(&mut lost), Err(ErrorKind::TaskNotFound));
    assert!(is_open(&mut kept) && is_open(&mut late_task));
}

#[test]
fn endless_cancels_end_the_hub() {
    let mut hub = Hub::new();
    let (cache, _added) = hub.cache(false);
    for _ in 0..16 {
        assert!(hub.serve().last().unwrap().starts_with("wait"));
        hub.wait_reply(Err(fault("RequestCanceled", None)));
    }
    hub.serve();
    hub.wait_reply(Err(fault("RequestCanceled", None)));
    assert_eq!(take(&cache).last().unwrap(), "error");
    assert_eq!(hub.serve(), ["-filter3", "-view2", "-pc1"]);
    assert!(hub.core.ended().unwrap().is_err());
}

/// Our own cancels are no sign of trouble.
#[test]
fn many_new_filters_dont_end_the_hub() {
    let mut hub = Hub::with(|c| c.for_vcsim = true);
    let (_first, _added) = hub.cache(false);
    hub.serve();
    for _ in 0..40 {
        let (_cache, mut added) = hub.cache(false);
        assert_eq!(hub.serve().last().unwrap(), "cancel");
        hub.wait_reply(Err(fault("RequestCanceled", None)));
        assert_eq!(hub.serve(), ["wait ''"]);
        added.try_recv().unwrap().unwrap();
    }
    assert!(hub.core.is_running());
}

// ---------------------------------------------------------------- the simulator
// Each filter sends an object only once, and new filters only to a wait without a version.

fn simulator() -> Hub {
    Hub::with(|c| c.for_vcsim = true)
}

#[test]
fn a_filter_created_between_waits_is_asked_for_on_request() {
    for (enabled, wait) in [(false, "wait '1'"), (true, "wait ''")] {
        let mut hub = Hub::with(|c| c.for_vcsim = enabled);
        let first = hub.synced_cache();
        hub.serve();
        hub.updates("1", false, &[("filter3", vm("a"))]);
        let second = hub.synced_cache();
        assert_eq!(hub.serve().last().unwrap(), wait);
        hub.updates("2", false, &[("filter5", vm("b"))]);
        assert_eq!(take(&first), ["a", "synced"]);
        assert_eq!(take(&second), ["b", "synced"]);
        assert_eq!(hub.serve(), ["wait '2'"]);
    }
}

/// The wait is cancelled, or ends by itself, before the cancel is sent or before it arrives.
#[test]
fn a_new_filter_leaves_the_other_caches_alone() {
    for (sent, arrives) in [(false, false), (true, false), (true, true)] {
        let mut hub = simulator();
        let first = hub.synced_cache();
        hub.serve();
        let second = hub.synced_cache();
        for _ in ["+view", "+filter"] {
            let (id, call) = hub.next().unwrap();
            hub.answer(id, &call);
        }
        let cancel = sent.then(|| hub.expect("cancel"));
        if arrives {
            hub.wait_reply(Err(fault("RequestCanceled", None)));
        } else {
            hub.updates("1", false, &[("filter3", vm("a"))]);
        }
        if let Some(id) = cancel {
            hub.reply(id, Ok(HubValue::None));
        }
        assert_eq!(hub.serve(), ["wait ''"]);
        let before: &[&str] = if arrives { &[] } else { &["a"] };
        assert_eq!(take(&first), before);
        assert!(take(&second).is_empty());
        hub.updates("2", false, &[("filter5", vm("b"))]);
        assert_eq!(take(&first), ["synced"]);
        assert_eq!(take(&second), ["b", "synced"]);
        assert_eq!(hub.serve(), ["wait '2'"]);
    }
}

/// The remaining pages come first, whatever the hub asks for.
#[test]
fn a_new_filter_waits_for_the_last_page() {
    let mut hub = simulator();
    let first = hub.synced_cache();
    hub.serve();
    hub.updates("P", true, &[("filter3", vm("a"))]);
    let second = hub.synced_cache();
    assert_eq!(hub.serve().last().unwrap(), "wait 'P'");
    hub.updates("P", false, &[("filter3", vm("b"))]);
    assert!(take(&second).is_empty());
    assert_eq!(hub.serve(), ["wait ''"]);
    hub.updates("-", false, &[("filter5", vm("c"))]);
    assert_eq!(take(&first), ["a", "b", "synced"]);
    assert_eq!(take(&second), ["c", "synced"]);
}

#[test]
fn a_new_task_leaves_the_others_alone() {
    let mut hub = simulator();
    let mut first = hub.watch("task-1");
    hub.serve();
    hub.updates("1", false, &[("filter3", task_state("task-1", "running"))]);
    let mut second = hub.watch("task-2");
    assert_eq!(hub.serve(), ["add task-2", "wait ''"]);
    hub.updates("2", false, &[("filter3", task_state("task-2", "success"))]);
    assert!(is_open(&mut first));
    assert!(!is_open(&mut second));
}

/// What was lost comes only with a new collector.
#[test]
fn an_outage_replaces_the_collector_of_the_simulator() {
    for truncated in [false, true] {
        let mut hub = simulator();
        let cache = hub.synced_cache();
        hub.serve();
        hub.updates("1", truncated, &[("filter3", vm("a"))]);
        take(&cache);
        hub.serve();
        hub.wait_reply(Err(broken()));
        hub.now += secs(1);
        let calls = ["-pc1", "+collector", "+filter VirtualMachine", "wait ''"];
        assert_eq!(hub.serve(), calls);
        hub.updates("1", false, &[("filter5", vm("b"))]);
        let synced: &[&str] = if truncated { &["synced"] } else { &[] };
        assert_eq!(take(&cache), [&["b", "end"], synced].concat());
    }
}

#[test]
fn an_outage_with_a_supplied_collector_empties_nothing() {
    let mut hub = Hub::with(|c| {
        c.for_vcsim = true;
        c.collector = Some(mor(MoTypesEnum::PropertyCollector, "mine"));
    });
    let cache = hub.synced_cache();
    hub.serve();
    hub.updates("1", true, &[("filter2", vm("a"))]);
    hub.serve();
    hub.wait_reply(Err(broken()));
    hub.now += secs(1);
    assert_eq!(hub.serve(), ["wait ''"]);
    hub.updates("2", false, &[("filter2", vm("b"))]);
    assert_eq!(take(&cache), ["a", "b", "synced"]);
}

// ---------------------------------------------------------------- the first complete state

struct Synced(Events);

impl Cache for Synced {
    fn prop_spec(&self) -> Result<PropertySpec> {
        Recorder {
            events: Events::default(),
            fail: false,
        }
        .prop_spec()
    }

    fn process_update(&mut self, updates: Vec<ObjectUpdate>) -> Result<()> {
        let ids = updates.into_iter().map(|u| u.obj.value);
        self.0.lock().unwrap().extend(ids);
        Ok(())
    }

    fn end_resync(&mut self) -> Result<()> {
        self.0.lock().unwrap().push("end".into());
        Ok(())
    }

    fn on_synced(&mut self) {
        self.0.lock().unwrap().push("synced".into());
    }
}

impl Hub {
    fn synced_cache(&mut self) -> Events {
        let events = Events::default();
        let (done, result) = oneshot::channel();
        // A dropped receiver would remove the cache.
        std::mem::forget(result);
        self.core.command(Command::AddCache {
            cache: Box::new(Synced(events.clone())),
            target: CacheTarget::Container(mor(MoTypesEnum::Folder, "root")),
            direct: false,
            done,
        });
        events
    }

    /// Nothing has changed.
    fn no_updates(&mut self) {
        self.wait_reply(Ok(HubValue::Updates(None)));
    }
}

#[test]
fn an_empty_cache_is_synced_without_waiting() {
    let mut hub = Hub::new();
    let (_cache, _added) = hub.cache(false);
    hub.serve();
    assert_eq!(hub.max_wait, 0);
    hub.no_updates();
    hub.serve();
    assert_eq!(hub.max_wait, 10);

    // A wait that was open before doesn't cover the new filter.
    let mut hub = Hub::new();
    let first = hub.synced_cache();
    hub.serve();
    hub.no_updates();
    assert_eq!(take(&first), ["synced"]);
    hub.serve();
    let second = hub.synced_cache();
    hub.serve();
    let updates = hub.core.updates();
    hub.updates("1", false, &[("filter3", vm("a"))]);
    assert_eq!(take(&first), ["a"]);
    assert!(take(&second).is_empty());
    assert_eq!(hub.serve(), ["wait '1'"]);
    assert_eq!(hub.max_wait, 0);
    hub.no_updates();
    assert_eq!(take(&second), ["synced"]);
    assert_eq!(hub.core.updates(), updates + 2);

    // Once is enough.
    hub.serve();
    assert_eq!(hub.max_wait, 10);
    hub.no_updates();
    assert!(take(&first).is_empty() && take(&second).is_empty());
}

#[test]
fn a_new_filter_says_nothing_about_other_caches() {
    let mut hub = Hub::new();
    let first = hub.synced_cache();
    hub.serve();
    let _second = hub.synced_cache();
    hub.serve();
    assert!(take(&first).is_empty());
    hub.updates("1", false, &[("filter3", vm("a"))]);
    assert_eq!(take(&first), ["a", "synced"]);
}

#[test]
fn a_truncated_state_is_not_complete() {
    let mut hub = Hub::new();
    let cache = hub.synced_cache();
    hub.serve();
    hub.updates("1", true, &[("filter3", vm("a"))]);
    assert_eq!(take(&cache), ["a"]);
    hub.serve();
    hub.updates("2", false, &[("filter3", vm("b"))]);
    assert_eq!(take(&cache), ["b", "synced"]);
}

#[test]
fn synced_with_an_outage_in_between() {
    let mut hub = Hub::new();
    let cache = hub.synced_cache();
    hub.serve();
    hub.updates("1", true, &[("filter3", vm("a"))]);
    hub.serve();
    hub.wait_reply(Err(broken()));
    hub.now += secs(1);
    hub.serve();
    hub.updates("1", false, &[("filter3", vm("a"))]);
    assert_eq!(take(&cache), ["a", "a", "end", "synced"]);
}

#[test]
fn synced_only_once() {
    let version = || fault("InvalidCollectorVersion", None);
    let collector = || fault("ManagedObjectNotFound", Some(("PropertyCollector", "pc1")));
    for (error, filter) in [(version(), "filter3"), (collector(), "filter5")] {
        let mut hub = Hub::new();
        let cache = hub.synced_cache();
        hub.serve();
        hub.updates("1", false, &[("filter3", vm("a"))]);
        assert_eq!(take(&cache), ["a", "synced"]);
        hub.serve();
        hub.wait_reply(Err(error));
        assert_eq!(hub.serve().last().unwrap(), "wait ''");
        hub.updates("1", false, &[(filter, vm("a"))]);
        assert_eq!(take(&cache), ["a", "end"]);
    }
}

#[test]
fn synced_after_the_collector_was_lost() {
    let mut hub = Hub::new();
    let cache = hub.synced_cache();
    hub.serve();
    let lost = fault("ManagedObjectNotFound", Some(("PropertyCollector", "pc1")));
    hub.wait_reply(Err(lost));
    assert_eq!(hub.serve().last().unwrap(), "wait ''");
    assert!(take(&cache).is_empty());
    hub.no_updates();
    assert_eq!(take(&cache), ["end", "synced"]);
}

/// vCenter sends the objects of a new filter in the open wait, maybe before we know its ID.
#[test]
fn synced_by_a_wait_that_was_open_before() {
    for early in [false, true] {
        let mut hub = Hub::new();
        let _first = hub.synced_cache();
        hub.serve();
        hub.no_updates();
        hub.serve();
        let second = hub.synced_cache();
        let view = hub.expect("+view of VirtualMachine in root");
        hub.answer(view, "+view");
        let filter = hub.expect("+filter VirtualMachine");
        if early {
            hub.updates("1", false, &[("filter5", vm("b"))]);
            hub.answer(filter, "+filter");
        } else {
            hub.answer(filter, "+filter");
            hub.updates("1", false, &[("filter5", vm("b"))]);
        }
        assert_eq!(take(&second), ["b", "synced"], "{early}");
    }
}

// ---------------------------------------------------------------- rule 5

#[test]
fn several_waiters_and_failed_tasks() {
    let mut hub = Hub::new();
    let mut watches = [hub.watch("t"), hub.watch("t"), hub.watch("t")];
    let mut failed = hub.watch("f");
    assert_eq!(hub.serve()[3], "add t,f");
    hub.updates("1", false, &[("filter3", task_state("t", "running"))]);
    assert!(is_open(&mut watches[0]));
    hub.serve();
    let states = [task_state("t", "success"), task_state("f", "error")].join(",");
    hub.updates("2", false, &[("filter3", states)]);
    for watch in &mut watches {
        assert_eq!(kind(watch), Ok(true));
    }
    assert_eq!(kind(&mut failed), Err(ErrorKind::TaskFailed));
}

#[test]
fn unknown_tasks() {
    // The server says which ones.
    let mut hub = Hub::new();
    let (mut good, mut bad) = (hub.watch("good"), hub.watch("bad"));
    for call in ["+collector", "+list", "+filter Task"] {
        let id = hub.expect(call);
        hub.answer(id, call);
    }
    let add = hub.expect("add good,bad");
    hub.reply(add, Ok(HubValue::Unresolved(vec![task("bad")])));
    assert_eq!(kind(&mut bad), Err(ErrorKind::TaskNotFound));

    // A fault that names the task.
    let mut bad = hub.watch("bad");
    let mut other = hub.watch("other");
    let add = hub.expect("add bad,other");
    hub.reply(
        add,
        Err(fault("ManagedObjectNotFound", Some(("Task", "bad")))),
    );
    assert_eq!(kind(&mut bad), Err(ErrorKind::TaskNotFound));
    let add = hub.expect("add other");
    hub.answer(add, "add");

    // A fault that doesn't: one by one.
    let mut bad = hub.watch("bad");
    let mut last = hub.watch("last");
    let add = hub.expect("add bad,last");
    hub.reply(add, Err(fault("ManagedObjectNotFound", None)));
    let add = hub.expect("add bad");
    hub.reply(add, Err(fault("ManagedObjectNotFound", None)));
    assert_eq!(kind(&mut bad), Err(ErrorKind::TaskNotFound));
    assert_eq!(hub.serve(), ["add last", "wait ''"]);
    assert!(is_open(&mut good) && is_open(&mut other) && is_open(&mut last));
}

#[test]
fn a_lost_list_view_is_created_again() {
    let mut hub = Hub::new();
    let _first = hub.watch("t1");
    hub.serve();
    let _second = hub.watch("t2");
    let add = hub.expect("add t2");
    hub.reply(
        add,
        Err(fault("ManagedObjectNotFound", Some(("ListView", "list2")))),
    );
    assert_eq!(
        hub.serve(),
        ["-filter3", "+list", "+filter Task", "add t1,t2"]
    );
}

#[test]
fn a_task_that_leaves_the_view_is_checked() {
    let mut hub = Hub::new();
    let mut watch = hub.watch("t");
    hub.serve();
    hub.updates("1", false, &[("filter3", object("leave", "Task", "t", ""))]);
    assert!(is_open(&mut watch));
    let add = hub.expect("add t");
    hub.reply(add, Ok(HubValue::Unresolved(vec![task("t")])));
    assert_eq!(kind(&mut watch), Err(ErrorKind::TaskNotFound));
}

#[test]
fn a_task_watched_again_right_after_it_finished() {
    let mut hub = Hub::new();
    let mut first = hub.watch("t");
    for call in ["+collector", "+list", "+filter Task"] {
        let id = hub.expect(call);
        hub.answer(id, call);
    }
    // Finished before we know that it was added, while another wait is open.
    let (_cache, _added) = hub.cache(false);
    let add = {
        let view = hub.expect("+view of VirtualMachine in root");
        hub.answer(view, "+view");
        let filter = hub.expect("+filter VirtualMachine");
        hub.answer(filter, "+filter");
        hub.expect("add t")
    };
    hub.expect("wait ''");
    hub.updates("1", false, &[("filter3", task_state("t", "success"))]);
    assert_eq!(kind(&mut first), Ok(true));
    hub.answer(add, "add");
    let mut second = hub.watch("t");
    // It is still in the view, so the server would send nothing.
    assert_eq!(hub.serve(), ["add t", "read t", "remove t", "wait '1'"]);
    assert_eq!(kind(&mut second), Ok(true));
}

/// The server compares states. Without a wait in between, a task that left and came back is no
/// change.
#[test]
fn a_task_watched_again_after_it_left_the_view() {
    let mut hub = Hub::new();
    let (_cache, _added) = hub.cache(false);
    let mut first = hub.watch("t");
    hub.serve();
    hub.updates("1", false, &[("filter5", task_state("t", "success"))]);
    assert_eq!(kind(&mut first), Ok(true));
    let remove = hub.expect("remove t");
    hub.answer(remove, "remove t");
    let mut second = hub.watch("t");
    assert_eq!(hub.serve(), ["add t", "read t", "remove t", "wait '1'"]);
    assert_eq!(kind(&mut second), Ok(true));

    // This wait has started after the removal, so its answer covers it.
    hub.updates("2", false, &[]);
    let mut third = hub.watch("t");
    assert_eq!(hub.serve(), ["add t", "wait '2'"]);
    hub.updates("3", false, &[("filter5", task_state("t", "success"))]);
    assert_eq!(kind(&mut third), Ok(true));

    // While the removal is under way. It is still running this time, so an update comes.
    let remove = hub.expect("remove t");
    let mut fourth = hub.watch("t");
    hub.answer(remove, "remove t");
    let add = hub.expect("add t");
    hub.answer(add, "add");
    let read = hub.expect("read t");
    hub.reply(read, Ok(read_state("t", "running")));
    assert_eq!(hub.serve(), ["wait '3'"]);
    assert!(is_open(&mut fourth));
    hub.updates("4", false, &[("filter5", task_state("t", "error"))]);
    assert_eq!(kind(&mut fourth), Err(ErrorKind::TaskFailed));
}

#[test]
fn a_task_that_cannot_be_read() {
    for (name, expected) in [
        ("ManagedObjectNotFound", ErrorKind::TaskNotFound),
        ("NoPermission", ErrorKind::RemoteCommunication),
    ] {
        let mut hub = Hub::new();
        drop(hub.watch("t"));
        let mut first = hub.watch("t");
        hub.serve();
        hub.updates("1", false, &[("filter3", task_state("t", "success"))]);
        assert_eq!(kind(&mut first), Ok(true));
        let mut second = hub.watch("t");
        let add = hub.expect("add t");
        hub.answer(add, "add");
        let read = hub.expect("read t");
        hub.reply(read, Err(broken()));
        assert!(is_open(&mut second));
        hub.now += secs(1);
        let read = hub.expect("read t");
        hub.reply(read, Err(fault(name, None)));
        assert_eq!(kind(&mut second), Err(expected));
        assert_eq!(hub.serve(), ["remove t"]);
    }
}

/// Its update can arrive before the answer to the call that added it. Then a new watch must not
/// take that answer for its own.
#[test]
fn a_task_watched_again_while_it_is_being_added() {
    let mut hub = Hub::new();
    let (_cache, _added) = hub.cache(false);
    hub.serve();
    let mut first = hub.watch("t");
    for call in ["+list", "+filter Task"] {
        let id = hub.expect(call);
        hub.answer(id, call);
    }
    let add = hub.expect("add t");
    hub.updates("1", false, &[("filter5", task_state("t", "success"))]);
    assert_eq!(kind(&mut first), Ok(true));
    let mut second = hub.watch("t");
    hub.answer(add, "add");
    assert_eq!(hub.serve(), ["read t", "remove t", "wait '1'"]);
    assert_eq!(kind(&mut second), Ok(true));
}

/// The server may have added the task although the answer was lost.
#[test]
fn a_task_is_added_again_after_a_lost_answer() {
    let mut hub = Hub::new();
    let _first = hub.watch("t1");
    hub.serve();
    let mut second = hub.watch("t2");
    let add = hub.expect("add t2");
    hub.reply(add, Err(broken()));
    hub.now += secs(1);
    assert_eq!(hub.serve(), ["add t2", "read t2", "remove t2"]);
    assert_eq!(kind(&mut second), Ok(true));

    // Also if nobody watches it any more by then.
    let third = hub.watch("t3");
    let add = hub.expect("add t3");
    hub.reply(add, Err(broken()));
    drop(third);
    hub.now += secs(1);
    assert_eq!(hub.serve(), ["remove t3"]);
}

/// The task that is about to leave may never have been in the view.
#[test]
fn a_task_watched_again_after_a_failed_add() {
    let mut hub = Hub::new();
    let _other = hub.watch("other");
    hub.serve();
    let first = hub.watch("t");
    let add = hub.expect("add t");
    hub.reply(add, Err(broken()));
    drop(first);
    assert!(hub.next().is_none());
    let mut second = hub.watch("t");
    hub.now += secs(1);
    let add = hub.expect("add t");
    hub.answer(add, "add");
    let read = hub.expect("read t");
    hub.reply(read, Ok(read_state("t", "running")));
    assert!(hub.next().is_none());
    hub.updates("1", false, &[("filter3", task_state("t", "success"))]);
    assert_eq!(kind(&mut second), Ok(true));
}

/// `watch` fails if the hub can't watch, but not if the task is the problem.
#[test]
fn what_a_direct_watch_reports() {
    let mut hub = Hub::new();
    let (mut added, _watch) = hub.watch_direct("t");
    let collector = hub.expect("+collector");
    hub.reply(collector, Err(fault("NoPermission", None)));
    assert!(added.try_recv().unwrap().is_err());

    let (mut added, mut watch) = hub.watch_direct("t");
    for call in ["+collector", "+list", "+filter Task"] {
        let id = hub.expect(call);
        hub.answer(id, call);
    }
    let add = hub.expect("add t");
    hub.reply(add, Ok(HubValue::Unresolved(vec![task("t")])));
    assert!(added.try_recv().unwrap().is_ok());
    assert_eq!(kind(&mut watch), Err(ErrorKind::TaskNotFound));

    let (mut added, _watch) = hub.watch_direct("t");
    let add = hub.expect("add t");
    hub.reply(add, Err(fault("NotAuthenticated", None)));
    assert!(added
        .try_recv()
        .unwrap()
        .unwrap_err()
        .is_not_authenticated());
}

// ---------------------------------------------------------------- rule 6

/// A direct command fails even if the call that failed was only in its way.
#[test]
fn a_direct_watch_fails_with_the_call_before_it() {
    let mut hub = Hub::new();
    let _first = hub.watch("t1");
    hub.serve();
    hub.updates("1", false, &[("filter3", task_state("t1", "success"))]);
    let remove = hub.expect("remove t1");
    hub.reply(remove, Err(broken()));
    let (mut added, watch) = hub.watch_direct("t2");
    let remove = hub.expect("remove t1");
    hub.reply(remove, Err(broken()));
    assert!(added.try_recv().unwrap().is_err());
    drop(watch);
    assert!(hub.next().is_none());
}

#[test]
fn an_outage_is_retried_and_waiters_stay() {
    let mut hub = Hub::new();
    let mut watch = hub.watch("t");
    hub.serve();
    for pause in [1, 2, 4, 8, 16, 30, 30] {
        hub.wait_reply(Err(broken()));
        assert_eq!(hub.core.not_before(), Some(hub.now + secs(pause)));
        hub.now += secs(pause) - Duration::from_millis(1);
        assert!(hub.next().is_none());
        hub.now += Duration::from_millis(1);
        assert_eq!(hub.serve(), ["wait ''"]);
    }
    hub.updates("1", false, &[("filter3", task_state("t", "running"))]);
    hub.serve();

    // Success starts the count again. A proxy's 503 counts too.
    let response = Response::from_parts(503, vec![], vec![], Limits::default());
    hub.wait_reply(Err(ClientError::Http(HttpError::from(&response))));
    assert_eq!(hub.core.not_before(), Some(hub.now + secs(1)));
    hub.now += secs(299);
    hub.serve();
    hub.wait_reply(Err(broken()));
    assert!(is_open(&mut watch));
    hub.now += secs(30);
    hub.serve();
    hub.wait_reply(Err(broken()));
    assert_eq!(kind(&mut watch), Err(ErrorKind::RemoteCommunication));
    assert!(hub.core.ended().unwrap().is_err());
    assert!(hub.next().is_none());
}

#[test]
fn only_caches_count_as_updates() {
    let mut hub = Hub::new();
    let _watch = hub.watch("t");
    hub.serve();
    hub.wait_reply(Err(fault("InvalidCollectorVersion", None)));
    hub.serve();
    hub.updates("1", false, &[("filter3", task_state("t", "running"))]);
    assert_eq!(hub.core.updates(), 0);
    let (_cache, _added) = hub.cache(false);
    hub.serve();
    hub.updates("2", false, &[("filter5", vm("a"))]);
    assert_eq!(hub.core.updates(), 1);
}

/// The server sends lost updates again, but a truncated version works only once.
#[test]
fn a_lost_answer() {
    let mut hub = Hub::new();
    let (cache, _added) = hub.cache(false);
    hub.serve();
    for (truncated, next) in [(false, "wait '1'"), (true, "wait ''")] {
        hub.updates("1", truncated, &[]);
        hub.serve();
        hub.wait_reply(Err(broken()));
        hub.now += secs(1);
        assert_eq!(hub.serve(), [next]);
        assert_eq!(take(&cache).len(), usize::from(truncated));
    }
}

#[test]
fn direct_commands_dont_wait_for_the_end_of_an_outage() {
    let mut hub = Hub::new();
    let (_cache, mut added) = hub.cache(false);
    hub.serve();
    let id = added.try_recv().unwrap().unwrap();
    hub.wait_reply(Err(broken()));

    // One that can wait, and one that can't.
    let (_later, mut later) = hub.cache(false);
    assert!(hub.next().is_none());
    let (_cache, mut added) = hub.cache(true);
    let view = hub.expect("+view of VirtualMachine in root");
    hub.reply(view, Err(broken()));
    let error = added.try_recv().unwrap().unwrap_err();
    assert!(matches!(
        error.client_error(),
        Some(ClientError::Transport(_))
    ));
    assert!(later.try_recv().is_err() && hub.next().is_none());

    let (done, mut removed) = oneshot::channel();
    let direct = true;
    hub.core.command(Command::RemoveCache { id, direct, done });
    let view = hub.expect("-view2");
    hub.reply(view, Err(broken()));
    assert!(removed.try_recv().unwrap().is_err());
    hub.now += secs(60);
    // What failed is removed later.
    let calls = hub.serve();
    assert!(calls.contains(&"-view2".into()) && calls.contains(&"-filter3".into()));
    later.try_recv().unwrap().unwrap();
}

// ---------------------------------------------------------------- rule 7, 9, 10, 11 and 12

#[test]
fn a_lost_session_ends_the_hub() {
    let mut hub = Hub::new();
    let (cache, _added) = hub.cache(false);
    let mut watch = hub.watch("t");
    hub.serve();
    hub.wait_reply(Err(fault("NotAuthenticated", None)));
    let error = watch.try_recv().unwrap().unwrap_err();
    assert!(error.is_not_authenticated());
    assert_eq!(take(&cache), ["error"]);
    assert!(hub.next().is_none());
    let mut late = hub.watch("late");
    assert!(late.try_recv().unwrap().unwrap_err().is_not_authenticated());
}

#[test]
fn a_lost_collector_is_created_again() {
    let mut hub = Hub::new();
    let (cache, _added) = hub.cache(false);
    let mut watch = hub.watch("t");
    hub.serve();
    hub.updates("5", false, &[]);
    hub.serve();
    let gone = || fault("ManagedObjectNotFound", Some(("PropertyCollector", "pc1")));
    hub.wait_reply(Err(gone()));
    assert_eq!(
        hub.serve(),
        [
            "+collector",
            "+filter VirtualMachine",
            "+filter Task",
            "wait ''"
        ]
    );
    assert_eq!(take(&cache), ["begin"]);
    hub.updates("1", false, &[("filter7", vm("a"))]);
    assert_eq!(take(&cache), ["a", "end"]);
    assert_eq!(kind(&mut watch), Err(ErrorKind::TaskNotFound));

    // Found by another call, while the wait on the old collector is still open.
    hub.serve();
    let (_second, _added) = hub.cache(false);
    let view = hub.expect("+view of VirtualMachine in root");
    hub.answer(view, "+view");
    let filter = hub.expect("+filter VirtualMachine");
    let current = fault("ManagedObjectNotFound", Some(("PropertyCollector", "pc6")));
    hub.reply(filter, Err(current));
    let calls = hub.serve();
    assert_eq!(calls[0], "+collector");
    hub.wait_reply(Err(gone()));
    assert_eq!(hub.serve(), ["wait ''"]);
}

/// Its answer has nothing to do with the new collector.
#[test]
fn a_filter_for_a_collector_that_is_gone() {
    let gone = || fault("ManagedObjectNotFound", Some(("PropertyCollector", "pc1")));
    for reply in [
        Err(gone()),
        Ok(HubValue::Object(mor(MoTypesEnum::PropertyFilter, "old"))),
    ] {
        let mut hub = Hub::new();
        let (_first, _added) = hub.cache(false);
        hub.serve();
        let (_second, mut added) = hub.cache(false);
        let view = hub.expect("+view of VirtualMachine in root");
        hub.answer(view, "+view");
        let filter = hub.expect("+filter VirtualMachine");
        hub.wait_reply(Err(gone()));
        hub.reply(filter, reply);
        let create = "+filter VirtualMachine";
        assert_eq!(hub.serve(), ["+collector", create, create, "wait ''"]);
        added.try_recv().unwrap().unwrap();
    }
}

#[test]
fn views_that_are_gone_are_created_again() {
    let gone = |kind, id| fault("ManagedObjectNotFound", Some((kind, id)));
    let mut hub = Hub::new();
    let (cache, _added) = hub.cache(false);
    let mut watch = hub.watch("t");
    hub.serve();
    // First the collector is gone, then we find out about the views.
    hub.wait_reply(Err(gone("PropertyCollector", "pc1")));
    let collector = hub.expect("+collector");
    hub.answer(collector, "+collector");
    let filter = hub.expect("+filter VirtualMachine");
    hub.reply(filter, Err(gone("ContainerView", "view2")));
    for call in ["+view of VirtualMachine in root", "+filter VirtualMachine"] {
        let id = hub.expect(call);
        hub.answer(id, call);
    }
    let filter = hub.expect("+filter Task");
    hub.reply(filter, Err(gone("ListView", "list4")));
    let expected = ["+list", "+filter Task", "add t", "wait ''"];
    assert_eq!(hub.serve(), expected);
    assert_eq!(take(&cache), ["begin"]);
    assert!(is_open(&mut watch));

    // Found while a finished task is removed.
    let done = hub.watch("done");
    hub.serve();
    drop(done);
    let remove = hub.expect("remove done");
    hub.reply(remove, Err(gone("ListView", "list9")));
    assert_eq!(hub.serve(), ["-filter10", "+list", "+filter Task", "add t"]);
}

#[test]
fn a_supplied_collector_is_never_replaced_or_destroyed() {
    let supplied = |c: &mut Config| c.collector = Some(mor(MoTypesEnum::PropertyCollector, "mine"));
    let mut hub = Hub::with(supplied);
    let (_cache, _added) = hub.cache(false);
    assert_eq!(hub.serve()[0], "+view of VirtualMachine in root");
    hub.core.command(Command::Shutdown);
    assert_eq!(hub.serve(), ["cancel", "-filter2", "-view1"]);

    let mut hub = Hub::with(supplied);
    let (cache, _added) = hub.cache(false);
    hub.serve();
    hub.wait_reply(Err(fault("ManagedObjectNotFound", None)));
    assert_eq!(take(&cache), ["error"]);
    hub.serve();
    assert!(hub.core.ended().unwrap().is_err());
}

#[test]
fn other_faults() {
    let mut hub = Hub::new();
    let (cache, _added) = hub.cache(false);
    hub.serve();
    // Only the command that caused it
    let (_bad, mut added) = hub.cache(false);
    let view = hub.expect("+view of VirtualMachine in root");
    hub.reply(view, Err(fault("NoPermission", None)));
    assert!(added.try_recv().unwrap().is_err());
    assert!(hub.next().is_none() && take(&cache).is_empty());

    hub.wait_reply(Err(fault("SystemError", None)));
    assert_eq!(take(&cache), ["error"]);
    assert_eq!(hub.serve(), ["-filter3", "-view2", "-pc1"]);
    assert!(hub.core.ended().unwrap().is_err());
}

#[test]
fn a_cache_that_fails_is_removed() {
    let mut hub = Hub::new();
    let (bad, _added) = hub.cache_with(false, true);
    let (good, _added) = hub.cache(false);
    hub.serve();
    hub.updates("1", false, &[("filter3", vm("a")), ("filter5", vm("b"))]);
    assert_eq!(
        (take(&bad), take(&good)),
        (vec!["error".into()], vec!["b".into()])
    );
    assert_eq!(hub.serve(), ["-filter3", "-view2", "wait '1'"]);
}

// ---------------------------------------------------------------- shutdown

#[test]
fn shutdown_during_a_wait() {
    let mut hub = Hub::new();
    let (cache, _added) = hub.cache(false);
    let mut watch = hub.watch("t");
    hub.serve();
    hub.core.command(Command::Shutdown);
    // Told before any cleanup. The caches just stop.
    assert_eq!(kind(&mut watch), Err(ErrorKind::Internal));
    let cancel = hub.expect("cancel");
    assert_eq!(
        hub.serve(),
        ["-filter3", "-view2", "-filter5", "-list4", "-pc1"]
    );
    hub.reply(cancel, Ok(HubValue::None));
    hub.serve();
    assert!(hub.core.ended().is_none());
    // The server ignored the cancel. Late updates are dropped.
    hub.updates("1", false, &[("filter3", vm("a"))]);
    assert!(take(&cache).is_empty());
    assert!(hub.core.ended().unwrap().is_ok());
}

#[test]
fn shutdown_while_a_filter_is_created() {
    let mut hub = Hub::new();
    let (_cache, mut added) = hub.cache(false);
    for call in ["+collector", "+view of VirtualMachine in root"] {
        let id = hub.expect(call);
        hub.answer(id, call);
    }
    let filter = hub.expect("+filter VirtualMachine");
    hub.core.command(Command::Shutdown);
    assert!(added.try_recv().unwrap().is_err());
    assert!(hub.next().is_none());
    hub.answer(filter, "+filter");
    let mut calls = hub.serve();
    calls.sort();
    assert_eq!(calls, ["-filter3", "-pc1", "-view2"]);
    assert!(hub.core.ended().unwrap().is_ok());
}

/// The runners don't wait forever for a server that is silent.
#[test]
fn a_shutdown_without_answers() {
    let mut hub = Hub::new();
    let (_cache, _added) = hub.cache(false);
    hub.serve();
    hub.core.abandon();
    assert!(hub.core.ended().is_none());
    hub.core.command(Command::Shutdown);
    hub.expect("cancel");
    hub.expect("-filter3");
    assert!(hub.next().is_none() && hub.core.ended().is_none());
    hub.core.abandon();
    assert!(hub.core.ended().unwrap().is_ok() && hub.next().is_none());
}

#[test]
fn the_end_while_a_cache_is_removed() {
    // `-filter3` is open, `-view2` still to come.
    let mut hub = Hub::new();
    let (_cache, mut added) = hub.cache(false);
    hub.serve();
    let mut removed = hub.remove_cache(added.try_recv().unwrap().unwrap());
    hub.expect("-filter3");
    hub.core.command(Command::Shutdown);
    let error = removed.try_recv().unwrap().unwrap_err();
    assert!(error.to_string().contains("shutdown"), "{error}");

    // `-view2` is open.
    let mut hub = Hub::new();
    let (_cache, mut added) = hub.cache(false);
    hub.serve();
    let mut removed = hub.remove_cache(added.try_recv().unwrap().unwrap());
    let filter = hub.expect("-filter3");
    hub.answer(filter, "-filter3");
    hub.expect("-view2");
    hub.wait_reply(Err(fault("NotAuthenticated", None)));
    let error = removed.try_recv().unwrap().unwrap_err();
    assert!(error.is_not_authenticated());
}

#[test]
fn an_idle_hub_that_never_cleans_up() {
    let mut hub = Hub::with(|c| c.idle_cleanup = Duration::MAX);
    drop(hub.watch("t"));
    let mut watch = hub.watch("t");
    hub.serve();
    hub.updates("1", false, &[("filter3", task_state("t", "success"))]);
    assert_eq!(kind(&mut watch), Ok(true));
    assert_eq!(hub.serve(), ["remove t"]);
    hub.now += secs(1_000_000);
    assert!(hub.next().is_none());
    assert_eq!(hub.core.not_before(), None);
}

#[test]
fn shutdown_during_a_retry_pause() {
    let mut hub = Hub::new();
    let (_cache, _added) = hub.cache(false);
    hub.serve();
    hub.wait_reply(Err(broken()));
    hub.core.command(Command::Shutdown);
    // The cleanup is tried, but not again and again on a broken connection.
    let id = hub.expect("-filter3");
    hub.reply(id, Err(broken()));
    assert!(hub.next().is_none());
    assert!(hub.core.ended().unwrap().is_ok());
}

/// Only a broken connection ends the cleanup early.
#[test]
fn shutdown_goes_on_after_a_fault() {
    let mut hub = Hub::new();
    let (_cache, _added) = hub.cache(false);
    hub.serve();
    hub.wait_reply(Err(broken()));
    hub.core.command(Command::Shutdown);
    for call in ["-filter3", "-view2", "-pc1"] {
        assert!(hub.core.ended().is_none());
        let id = hub.expect(call);
        hub.reply(id, Err(fault("ManagedObjectNotFound", None)));
    }
    assert!(hub.core.ended().unwrap().is_ok());
}
