//! The logic of the hub, without I/O, clock or locks.
//!
//! [`HubCore`] compares what should exist on the server with what does, and hands out the next
//! call. A runner makes the call and reports the reply. So a lost collector, an outage or a
//! command that arrives in the middle need no special order: the next call follows from the state.
//!
//! A runner uses it like this:
//!
//! 1. [`HubCore::command`] whenever the application wants something.
//! 2. [`HubCore::next_call`] until it returns `None`, and make those calls.
//! 3. [`HubCore::reply`] for each answer, then 2 again.
//! 4. Nothing to do and nothing open: sleep until [`HubCore::deadline`] or the next command.
//!
//! At most three calls are open at a time: one `Wait`, one `CancelWait`, and one other, "short"
//! call. Nothing here reads the clock. The runner passes `now`.
//!
//! # Times
//!
//! | Time | Starts | Then |
//! |---|---|---|
//! | [`Config::max_wait_seconds`] | with each `Wait` | the *server* answers, even if nothing changed |
//! | retry pause: 1, 2, 4, 8, 16, 30, 30… s | with each failed call | the call is made again |
//! | [`Config::give_up_after`] | with the first failure after a success | the hub ends with the error |
//! | [`Config::idle_cleanup`] | when the last cache and task are gone | the hub removes its objects from the server, but goes on |

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};

use indexmap::IndexMap;
use log::{debug, warn};
use tokio::sync::oneshot;

use crate::core::client::{self, is_request_canceled_error, Error as ClientError};
use crate::core::error::{Error, Result};
use crate::core::pc_cache::Cache;
use crate::core::pc_helpers::obj_spec_for_view;
use crate::core::tasks::{deliver, fault_object, task_info, task_prop_spec, task_result};
use crate::types::enums::ObjectUpdateKindEnum as Kind;
use crate::types::struct_enum::StructType;
use crate::types::structs::{
    ManagedObjectReference, ObjectSpec, ObjectUpdate, PropertyFilterSpec, PropertyFilterUpdate,
    PropertySpec, TaskInfo, UpdateSet,
};
use crate::types::vim_any::VimAny;

use super::CacheId;

/// Knows when the receiver is gone. Needs no runtime.
pub(super) type Done<T> = oneshot::Sender<Result<T>>;
type SharedCache = Box<dyn Cache + Send + Sync>;

/// What a cache covers.
pub(super) enum CacheTarget {
    /// Exactly what the application specified.
    Objects(Vec<ObjectSpec>),
    /// All objects of the cache's type in this container and below. Needs a view.
    Container(ManagedObjectReference),
    /// These objects, in a list view.
    List(Vec<ManagedObjectReference>),
}

/// What the application wants. The `done` channels carry the answer.
///
/// `direct` work is sent even during a retry pause, and an outage fails it at once. Other work
/// waits for the end of the outage.
pub(super) enum Command {
    /// `done` is told when the server has the filter, not when the first objects arrive.
    AddCache {
        cache: SharedCache,
        target: CacheTarget,
        direct: bool,
        done: Done<CacheId>,
    },
    /// `done` is told when its objects are gone from the server.
    RemoveCache {
        id: CacheId,
        direct: bool,
        done: Done<()>,
    },
    /// `done` gets the result of the task. Dropping its receiver stops the watch.
    WatchTask {
        task: ManagedObjectReference,
        /// Told when the server knows that we watch. Makes the command direct.
        added: Option<Done<()>>,
        done: Done<Option<VimAny>>,
    },
    /// Fails all open work, cleans up on the server, and ends.
    Shutdown,
}

/// Connects a call to its reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CallId(u64);

/// One request to the server. `calls.rs` makes it.
pub(super) enum HubCall {
    CreateCollector,
    DestroyCollector(ManagedObjectReference),
    CreateContainerView {
        container: ManagedObjectReference,
        kind: String,
    },
    CreateListView(Vec<ManagedObjectReference>),
    DestroyView(ManagedObjectReference),
    /// The list view holds the watched tasks.
    AddToListView(ManagedObjectReference, Vec<ManagedObjectReference>),
    RemoveFromListView(ManagedObjectReference, Vec<ManagedObjectReference>),
    CreateFilter {
        collector: ManagedObjectReference,
        spec: Arc<PropertyFilterSpec>,
    },
    DestroyFilter(ManagedObjectReference),
    /// The current state of a task.
    ReadTask(ManagedObjectReference),
    /// The long poll, `WaitForUpdatesEx`.
    Wait {
        collector: ManagedObjectReference,
        /// The state that we know. Empty: send everything.
        version: String,
        max_wait_seconds: i32,
    },
    /// Makes the server answer the open `Wait` now.
    CancelWait(ManagedObjectReference),
}

/// A successful answer.
pub(super) enum HubValue {
    None,
    /// What a `Create…` call created.
    Object(ManagedObjectReference),
    /// Tasks that the server doesn't know.
    Unresolved(Vec<ManagedObjectReference>),
    Task(Box<TaskInfo>),
    /// `None`: nothing changed during the wait.
    Updates(Option<UpdateSet>),
}

pub(super) struct Config {
    /// Supplied by the application, so the hub never destroys it.
    pub collector: Option<ManagedObjectReference>,
    /// How long the server may hold a `Wait` open while nothing changes. A change is answered at
    /// once, so this is no delay for updates: a larger value only means fewer empty answers.
    ///
    /// If the HTTP client has a timeout, it must be longer. Otherwise every quiet wait looks like
    /// an outage.
    pub max_wait_seconds: i32,
    /// How long a hub without caches and tasks keeps its collector, list view and task filter, so
    /// that the next task needs one call instead of four. The hub itself goes on, and creates
    /// them again when needed.
    pub idle_cleanup: Duration,
    /// How long calls may fail with transport errors or 502–504 before the hub ends.
    ///
    /// Counted from the first failure. Any successful call starts it again. It is checked when a
    /// call fails, so the end can come up to one retry pause (30 s) later. Other errors don't
    /// wait for this.
    pub give_up_after: Duration,
    /// How long the background runners wait at the end for answers, after an open wait has reached
    /// its time.
    pub closing_time: Duration,
    /// The server is `vcsim`. Each of its filters sends an object only once, whatever version we
    /// ask with. It sends the objects of a new filter only to a wait without a version, and what
    /// got lost only to a new collector.
    pub for_vcsim: bool,
}

/// How often the server may cancel a wait or lose our objects without a single good answer.
const MAX_RESTARTS: u32 = 16;

enum ViewOf {
    Container(ManagedObjectReference),
    List(Vec<ManagedObjectReference>),
}

/// How far the first complete state of a cache has come.
#[derive(Clone, Copy, PartialEq)]
enum Loading {
    /// No wait has started since its filter exists.
    New,
    /// The last wait covers its filter, so the end of the answer completes it.
    Asked,
    /// It has been told. Stays, also when a resync sends everything again.
    Complete,
}

/// A cache that the application wants. Without a `filter`, it isn't on the server yet.
struct CacheEntry {
    cache: SharedCache,
    /// What its view covers. `None` for objects that the application specified.
    view_of: Option<ViewOf>,
    view: Option<ManagedObjectReference>,
    prop_kind: String,
    /// Kept, because a lost filter is created again.
    spec: Option<Arc<PropertyFilterSpec>>,
    filter: Option<ManagedObjectReference>,
    /// Until the filter exists.
    done: Option<Done<CacheId>>,
    /// Someone waits for the filter and wants to know about an outage. `false` once it exists.
    direct: bool,
    loading: Loading,
    /// Its objects must come back in the resync that is under way.
    resyncing: bool,
}

/// A task that someone watches.
struct TaskEntry {
    /// Tells it from an earlier watch of the same task.
    id: u64,
    task: ManagedObjectReference,
    /// Everyone who gets the result.
    waiters: Vec<Done<Option<VimAny>>>,
    /// Told when the task is in the view.
    added: Vec<Done<()>>,
    /// Whether the server has it in our list view.
    in_view: bool,
    /// Read its state once it is in the view, because an update may never come.
    ///
    /// The server compares states: ours, given by the version, with the current one. If it has
    /// told us about this task before, for an earlier watch, it doesn't repeat that. Taking the
    /// task out of the view and adding it again between two waits is no change either.
    ///
    /// The server may have such a task in the view although `in_view` is `false`.
    read: bool,
    /// Add it alone, to find out which task the server doesn't know.
    alone: bool,
    /// It must come back in the resync that is under way.
    resyncing: bool,
}

/// An object on the server that we no longer need.
struct Garbage {
    call: HubCall,
    /// Who asked for it, and whether that was a direct command.
    done: Option<(Done<()>, bool)>,
}

/// What an open call is for.
enum Purpose {
    Collector,
    CacheView(CacheId),
    /// With the collector, which may have been replaced since.
    CacheFilter(CacheId, ManagedObjectReference),
    TaskView,
    TaskFilter(ManagedObjectReference),
    /// With [`TaskEntry::id`].
    AddTasks(Vec<(u64, ManagedObjectReference)>),
    RemoveTasks(Vec<ManagedObjectReference>),
    ReadTask(u64, ManagedObjectReference),
    Destroy(HubCall, Option<Done<()>>),
}

/// Starting over from the current state, when the server can't tell what changed since our version.
///
/// It sends all current objects then. What was there when the wait started and isn't among them
/// has been deleted.
#[derive(PartialEq)]
enum Resync {
    No,
    /// The next wait starts from the beginning.
    Needed,
    /// The answer to that wait is incomplete so far.
    Collecting,
}

enum Phase {
    Running,
    /// Cleaning up. Then the hub ends with this result.
    Closing(Result<()>),
    Ended(Result<()>),
}

/// What the application wants, what the server has, and which calls are open.
pub(super) struct HubCore {
    config: Config,
    phase: Phase,
    /// For [`CallId`] and [`CacheId`].
    last_id: u64,

    // What we want and have. `None` in a server object means: not there, create it when needed.
    collector: Option<ManagedObjectReference>,
    caches: IndexMap<CacheId, CacheEntry>,
    tasks: IndexMap<String, TaskEntry>,
    task_view: Option<ManagedObjectReference>,
    task_filter: Option<ManagedObjectReference>,
    /// Finished or abandoned tasks that are still in the view.
    leaving: Vec<ManagedObjectReference>,
    /// Removed from the view, but maybe still there in the state that our version stands for.
    /// See [`TaskEntry::read`].
    left: Vec<String>,
    /// How many of `left` had been removed when the last wait started. Its answer covers them.
    left_before_wait: usize,
    garbage: VecDeque<Garbage>,

    // The open calls
    call: Option<(CallId, Purpose)>,
    /// With its collector, which may have been replaced since.
    wait: Option<(CallId, ManagedObjectReference)>,
    cancel: Option<CallId>,
    want_cancel: bool,
    /// We have cancelled the last wait ourselves.
    canceled: bool,
    /// Only for the simulator: the next wait has no version, to get the objects of new filters.
    /// The others send nothing then, so this is no resync.
    ask_for_new: bool,

    // Where we are in the stream of updates
    /// From the last answer. Empty: the next wait gets the whole current state.
    version: String,
    /// Such a version works only once.
    truncated: bool,
    resync: Resync,
    /// Since the last good answer to a wait. See [`MAX_RESTARTS`].
    restarts: u32,
    /// Updates for filters whose `CreateFilter` hasn't been answered yet.
    early: Vec<PropertyFilterUpdate>,

    // Times. The first three are for an outage, and any success clears them.
    /// The first failure, with the latest error. See [`Config::give_up_after`].
    failing: Option<(Instant, Error)>,
    /// Failures in a row. They set the length of the next pause.
    failures: u32,
    /// End of the retry pause. Until then only direct work and cleanup are sent.
    retry_at: Option<Instant>,
    /// See [`Config::idle_cleanup`].
    idle_since: Option<Instant>,

    // News for the runner
    /// A watch has ended since it last asked.
    task_ended: bool,
    /// See [`HubCore::updates`].
    updates: u64,
}

impl HubCore {
    pub fn new(config: Config) -> Self {
        Self {
            collector: config.collector.clone(),
            config,
            phase: Phase::Running,
            last_id: 0,
            caches: IndexMap::new(),
            tasks: IndexMap::new(),
            task_view: None,
            task_filter: None,
            leaving: Vec::new(),
            left: Vec::new(),
            left_before_wait: 0,
            garbage: VecDeque::new(),
            call: None,
            wait: None,
            cancel: None,
            want_cancel: false,
            canceled: false,
            ask_for_new: false,
            version: String::new(),
            truncated: false,
            resync: Resync::No,
            restarts: 0,
            early: Vec::new(),
            failing: None,
            failures: 0,
            retry_at: None,
            idle_since: None,
            task_ended: false,
            updates: 0,
        }
    }

    /// For the next `Wait`. An open one keeps its time.
    pub fn set_max_wait(&mut self, seconds: i32) {
        self.config.max_wait_seconds = seconds;
    }

    /// `false` as soon as the hub starts to clean up at its end.
    pub fn is_running(&self) -> bool {
        matches!(self.phase, Phase::Running)
    }

    /// The result, once the hub has ended and all its calls are answered.
    pub fn ended(&self) -> Option<Result<()>> {
        match &self.phase {
            Phase::Ended(result) => Some(result.clone()),
            _ => None,
        }
    }

    /// Since when the server can't be reached, and the latest error.
    pub fn failing(&self) -> Option<&(Instant, Error)> {
        self.failing.as_ref()
    }

    /// Grows whenever the server has sent something for a cache.
    pub fn updates(&self) -> u64 {
        self.updates
    }

    /// Ends a hub that is cleaning up, without waiting for the calls that are still open.
    pub fn abandon(&mut self) {
        if let Phase::Closing(result) = &self.phase {
            self.phase = Phase::Ended(result.clone());
        }
    }

    /// Whether a watch has ended since the last call of this. Then a polling runner returns to the
    /// application instead of starting a wait.
    pub fn take_task_ended(&mut self) -> bool {
        std::mem::take(&mut self.task_ended)
    }

    /// No caches, no tasks, and nothing left on the server.
    pub fn is_idle(&self) -> bool {
        !self.has_work() && !self.has_objects()
    }

    /// Nothing happens before this time, unless a command or a reply arrives.
    pub fn deadline(&self) -> Option<Instant> {
        if !self.is_running() {
            return None;
        }
        if self.retry_at.is_some() {
            return self.retry_at;
        }
        let since = self.idle_since.filter(|_| self.has_objects())?;
        // `None` also if that is beyond what `Instant` can hold, so never.
        since.checked_add(self.config.idle_cleanup)
    }

    /// When the runner should ask again if nothing else happens. `None`: at once, or, for an
    /// empty hub, after the next command.
    pub fn not_before(&self) -> Option<Instant> {
        if self.retry_at.is_none() && self.has_work() {
            return None;
        }
        self.deadline()
    }

    fn has_work(&self) -> bool {
        !self.caches.is_empty()
            || !self.tasks.is_empty()
            || !self.leaving.is_empty()
            || !self.garbage.is_empty()
    }

    /// Whether an idle hub has something to remove from the server.
    fn has_objects(&self) -> bool {
        let own_collector = self.collector.is_some() && self.config.collector.is_none();
        own_collector || self.task_view.is_some() || self.task_filter.is_some()
    }

    fn new_id(&mut self) -> u64 {
        self.last_id += 1;
        self.last_id
    }

    // ---------------------------------------------------------------- commands

    /// Records what the application wants. [`Self::next_call`] then has the calls for it. After the
    /// end of the hub, the command fails at once.
    pub fn command(&mut self, command: Command) {
        let ended = match &self.phase {
            Phase::Running => None,
            Phase::Closing(result) | Phase::Ended(result) => Some(match result {
                Ok(()) => shutdown_requested(),
                Err(error) => error.clone(),
            }),
        };
        match (command, ended) {
            (Command::Shutdown, None) => self.close(Ok(())),
            (Command::Shutdown, Some(_)) => {}
            (Command::AddCache { done, .. }, Some(error)) => drop(done.send(Err(error))),
            (Command::RemoveCache { done, .. }, Some(error)) => drop(done.send(Err(error))),
            (Command::WatchTask { added, done, .. }, Some(error)) => {
                if let Some(added) = added {
                    let _ = added.send(Err(error.clone()));
                }
                let _ = done.send(Err(error));
            }
            (
                Command::AddCache {
                    cache,
                    target,
                    direct,
                    done,
                },
                None,
            ) => self.add_cache(cache, target, direct, done),
            (Command::RemoveCache { id, direct, done }, None) => {
                self.remove_cache(id, Some((done, direct)));
            }
            (Command::WatchTask { task, added, done }, None) => {
                let id = self.new_id();
                // A task that is about to leave stays. Whether it really is in the view isn't sure
                // after an outage, so it is added again. That does no harm.
                let leaving = self.leaving.len();
                self.leaving.retain(|t| t.value != task.value);
                let read = self.leaving.len() < leaving || self.left.contains(&task.value);
                let entry = self.tasks.entry(task.value.clone());
                let entry = entry.or_insert_with(|| TaskEntry {
                    id,
                    task,
                    waiters: Vec::new(),
                    added: Vec::new(),
                    in_view: false,
                    read,
                    alone: false,
                    resyncing: false,
                });
                entry.waiters.push(done);
                match added {
                    Some(added) if entry.in_view => drop(added.send(Ok(()))),
                    added => entry.added.extend(added),
                }
            }
        }
    }

    fn add_cache(
        &mut self,
        cache: SharedCache,
        target: CacheTarget,
        direct: bool,
        done: Done<CacheId>,
    ) {
        let prop_spec = match cache.prop_spec() {
            Ok(spec) => spec,
            Err(error) => return drop(done.send(Err(error))),
        };
        let mut entry = CacheEntry {
            cache,
            view_of: None,
            view: None,
            prop_kind: prop_spec.r#type.clone(),
            spec: None,
            filter: None,
            done: Some(done),
            direct,
            loading: Loading::New,
            resyncing: false,
        };
        match target {
            CacheTarget::Objects(objects) => entry.make_spec(objects, prop_spec),
            CacheTarget::Container(container) => {
                entry.view_of = Some(ViewOf::Container(container));
            }
            CacheTarget::List(objects) => entry.view_of = Some(ViewOf::List(objects)),
        }
        let id = CacheId(self.new_id());
        self.caches.insert(id, entry);
    }

    /// `done` is told after the last of its objects is gone.
    fn remove_cache(&mut self, id: CacheId, done: Option<(Done<()>, bool)>) {
        let entry = self.caches.shift_remove(&id);
        let (filter, view) = entry.map_or((None, None), |e| (e.filter, e.view));
        let mut calls: Vec<_> = filter.map(HubCall::DestroyFilter).into_iter().collect();
        calls.extend(view.map(HubCall::DestroyView));
        let Some(last) = calls.pop() else {
            if let Some((done, _)) = done {
                let _ = done.send(Ok(()));
            }
            return;
        };
        // The filter goes first. Only during an outage a direct command tries the last call alone.
        self.discard(calls);
        self.garbage.push_back(Garbage { call: last, done });
    }

    fn discard(&mut self, calls: impl IntoIterator<Item = HubCall>) {
        let calls = calls.into_iter();
        self.garbage
            .extend(calls.map(|call| Garbage { call, done: None }));
    }

    // ---------------------------------------------------------------- the next call

    /// The next call to make now, or `None` until a reply, a command or [`Self::deadline`].
    ///
    /// Every call that this returns needs a [`Self::reply`]. `allow_wait`: whether the runner can
    /// start a `Wait` now.
    pub fn next_call(&mut self, now: Instant, allow_wait: bool) -> Option<(CallId, HubCall)> {
        self.settle(now);
        if matches!(self.phase, Phase::Ended(_)) {
            return None;
        }
        if self.want_cancel && self.cancel.is_none() {
            self.want_cancel = false;
            if let Some((_, collector)) = self.wait.clone() {
                let id = CallId(self.new_id());
                self.cancel = Some(id);
                self.canceled = true;
                return Some((id, HubCall::CancelWait(collector)));
            }
        }
        let paused = self.retry_at.is_some();
        if self.call.is_none() {
            if let Some((purpose, call)) = self.short_call(paused) {
                let id = CallId(self.new_id());
                self.call = Some((id, purpose));
                return Some((id, call));
            }
        }
        if allow_wait && !paused && self.can_wait() {
            return self.start_wait();
        }
        None
    }

    fn can_wait(&self) -> bool {
        self.is_running()
            && self.wait.is_none()
            // A late cancel must not hit the next wait.
            && self.cancel.is_none()
            // Everything has to be in place, so that a missing object is really gone.
            && (self.resync != Resync::Needed || self.call.is_none())
            && (self.caches.values().any(|c| c.filter.is_some())
                || (self.task_filter.is_some() && self.tasks.values().any(|t| t.in_view)))
    }

    fn start_wait(&mut self) -> Option<(CallId, HubCall)> {
        let collector = self.collector.clone()?;
        if self.resync == Resync::Needed {
            self.resync = Resync::Collecting;
            self.version.clear();
            for entry in self.caches.values_mut() {
                entry.resyncing = entry.filter.is_some();
                if entry.resyncing {
                    entry.cache.begin_resync();
                }
            }
            for task in self.tasks.values_mut() {
                task.resyncing = task.in_view;
            }
        }
        // The rest of a truncated answer comes first, whatever we ask for.
        if self.ask_for_new && !self.truncated {
            self.ask_for_new = false;
            self.version.clear();
        }
        self.left_before_wait = self.left.len();
        self.canceled = false;
        let mut max_wait_seconds = self.config.max_wait_seconds;
        for entry in self.caches.values_mut() {
            if entry.filter.is_some() && entry.loading != Loading::Complete {
                entry.loading = Loading::Asked;
                // An empty cache has no updates, so the server would let us wait for nothing.
                max_wait_seconds = 0;
            }
        }
        let id = CallId(self.new_id());
        self.wait = Some((id, collector.clone()));
        let call = HubCall::Wait {
            collector,
            version: self.version.clone(),
            max_wait_seconds,
        };
        Some((id, call))
    }

    /// The next step towards what we want, most urgent first: remove what we no longer need, take
    /// finished tasks out of the view, then collector, caches, and tasks.
    fn short_call(&mut self, direct_only: bool) -> Option<(Purpose, HubCall)> {
        let closing = !self.is_running();
        let all = closing || !direct_only;
        let garbage = &mut self.garbage;
        let is_due = |g: &Garbage| all || matches!(g.done, Some((_, true)));
        if let Some(item) = garbage.iter().position(is_due) {
            let item = garbage.remove(item)?;
            let done = item.done.map(|(done, _)| done);
            return Some((Purpose::Destroy(item.call.copy(), done), item.call));
        }
        if closing {
            return None;
        }

        // Direct work and what it depends on
        let cache = self
            .caches
            .iter()
            .find(|(_, c)| c.filter.is_none() && (all || c.direct))
            .map(|(id, _)| *id);
        let new_tasks = |t: &&TaskEntry| !t.in_view && (all || !t.added.is_empty());
        let has_new_tasks = self.tasks.values().any(|t| new_tasks(&t));
        // Also creates a lost filter again for the tasks in the view
        let tasks = has_new_tasks || (all && !self.tasks.is_empty());

        if let (Some(view), true) = (&self.task_view, all || has_new_tasks) {
            if !self.leaving.is_empty() {
                let leaving = std::mem::take(&mut self.leaving);
                let call = HubCall::RemoveFromListView(view.clone(), leaving.clone());
                return Some((Purpose::RemoveTasks(leaving), call));
            }
        }
        let needs_filter = cache.is_some() || (tasks && self.task_filter.is_none());
        if needs_filter && self.collector.is_none() {
            return Some((Purpose::Collector, HubCall::CreateCollector));
        }
        if let Some(id) = cache {
            let collector = self.collector.clone()?;
            let entry = &self.caches[&id];
            return Some(match (&entry.spec, &entry.view_of) {
                (Some(spec), _) => {
                    let spec = spec.clone();
                    let purpose = Purpose::CacheFilter(id, collector.clone());
                    (purpose, HubCall::CreateFilter { collector, spec })
                }
                (None, view_of) => {
                    let call = match view_of.as_ref()? {
                        ViewOf::Container(container) => HubCall::CreateContainerView {
                            container: container.clone(),
                            kind: entry.prop_kind.clone(),
                        },
                        ViewOf::List(objects) => HubCall::CreateListView(objects.clone()),
                    };
                    (Purpose::CacheView(id), call)
                }
            });
        }
        if !tasks {
            return None;
        }
        let Some(view) = self.task_view.clone() else {
            return Some((Purpose::TaskView, HubCall::CreateListView(Vec::new())));
        };
        if self.task_filter.is_none() {
            let collector = self.collector.clone()?;
            let spec = Arc::new(filter_spec(obj_spec_for_view(view), task_prop_spec()));
            let purpose = Purpose::TaskFilter(collector.clone());
            return Some((purpose, HubCall::CreateFilter { collector, spec }));
        }
        let new = self.tasks.values().filter(|t| !t.in_view);
        let mut add: Vec<_> = new.clone().map(|t| (t.id, t.task.clone())).collect();
        if let Some(alone) = new.clone().find(|t| t.alone) {
            add = vec![(alone.id, alone.task.clone())];
        }
        if add.is_empty() {
            let task = self.tasks.values().find(|t| all && t.read)?;
            let purpose = Purpose::ReadTask(task.id, task.task.clone());
            return Some((purpose, HubCall::ReadTask(task.task.clone())));
        }
        let tasks = add.iter().map(|(_, task)| task.clone()).collect();
        let call = HubCall::AddToListView(view, tasks);
        Some((Purpose::AddTasks(add), call))
    }

    /// Forgets what nobody wants any more, and ends what is finished.
    fn settle(&mut self, now: Instant) {
        if self.retry_at.is_some_and(|at| at <= now) {
            self.retry_at = None;
        }
        match &self.phase {
            Phase::Running => {}
            Phase::Closing(result) => {
                let open = self.call.is_some() || self.wait.is_some() || self.cancel.is_some();
                if !open && self.garbage.is_empty() {
                    self.phase = Phase::Ended(result.clone());
                }
                return;
            }
            Phase::Ended(_) => return,
        }

        let given_up = |c: &CacheEntry| c.done.as_ref().is_some_and(|done| done.is_closed());
        let caches = self.caches.iter().filter(|(_, c)| given_up(c));
        for id in caches.map(|(id, _)| *id).collect::<Vec<_>>() {
            self.remove_cache(id, None);
        }
        let leaving = &mut self.leaving;
        self.tasks.retain(|_, task| {
            task.waiters.retain(|waiter| !waiter.is_closed());
            task.added.retain(|added| !added.is_closed());
            let wanted = !task.waiters.is_empty();
            if !wanted && (task.in_view || task.read) {
                leaving.push(task.task.clone());
            }
            wanted
        });

        if self.has_work() || self.call.is_some() || self.wait.is_some() {
            self.idle_since = None;
            return;
        }
        let since = *self.idle_since.get_or_insert(now);
        if now.duration_since(since) >= self.config.idle_cleanup {
            self.discard_objects();
        }
    }

    /// Schedules the removal of everything that the hub has on the server.
    fn discard_objects(&mut self) {
        for id in self.caches.keys().copied().collect::<Vec<_>>() {
            self.remove_cache(id, None);
        }
        let filter = self.task_filter.take().map(HubCall::DestroyFilter);
        let view = self.task_view.take().map(HubCall::DestroyView);
        self.leaving.clear();
        self.discard(filter.into_iter().chain(view));
        if self.config.collector.is_none() {
            let collector = self.collector.take();
            self.discard(collector.map(HubCall::DestroyCollector));
        }
        self.version.clear();
        self.resync = Resync::No;
    }

    // ---------------------------------------------------------------- replies

    /// The answer to a call. Unknown IDs are ignored.
    pub fn reply(
        &mut self,
        id: CallId,
        now: Instant,
        reply: std::result::Result<HubValue, ClientError>,
    ) {
        if self.cancel == Some(id) {
            self.cancel = None;
            if let Err(error) = reply {
                debug!("CancelWaitForUpdates failed (ignored): {error}");
            }
        } else if let Some((_, collector)) = self.wait.take_if(|(wait, _)| *wait == id) {
            if Some(collector) == self.collector {
                self.wait_reply(now, reply);
            }
        } else if let Some((_, purpose)) = self.call.take_if(|(call, _)| *call == id) {
            if reply.is_ok() {
                self.works_again();
            }
            self.call_reply(purpose, now, reply);
            if self.call_is_no_filter() {
                self.early.clear();
            }
        }
        self.settle(now);
    }

    fn call_is_no_filter(&self) -> bool {
        let call = self.call.as_ref().map(|(_, purpose)| purpose);
        !matches!(
            call,
            Some(Purpose::CacheFilter(..) | Purpose::TaskFilter(_))
        )
    }

    /// The server has answered, so an outage is over.
    fn works_again(&mut self) {
        self.failing = None;
        self.failures = 0;
        self.retry_at = None;
    }

    fn call_reply(
        &mut self,
        purpose: Purpose,
        now: Instant,
        reply: std::result::Result<HubValue, ClientError>,
    ) {
        if let Purpose::CacheFilter(_, collector) | Purpose::TaskFilter(collector) = &purpose {
            let is_old = self.is_running() && Some(collector) != self.collector.as_ref();
            let concerns_all = |e: &ClientError| e.is_not_authenticated() || is_outage(e);
            if is_old && !reply.as_ref().is_err_and(concerns_all) {
                // The filter went with its collector, and is created again.
                return;
            }
        }
        let object = match reply {
            Ok(HubValue::Object(object)) => Some(object),
            Ok(HubValue::Unresolved(unresolved)) => {
                if let Purpose::AddTasks(added) = purpose {
                    self.tasks_added(added, &unresolved);
                }
                return;
            }
            Ok(HubValue::Task(info)) => {
                if let Purpose::ReadTask(id, task) = purpose {
                    self.task_read(id, &task.value, *info);
                }
                return;
            }
            Ok(_) => None,
            Err(error) => return self.call_failed(purpose, now, error),
        };
        let running = self.is_running();
        match (purpose, object) {
            (Purpose::Collector, Some(object)) => {
                if running {
                    self.collector = Some(object);
                    self.version.clear();
                } else {
                    self.discard([HubCall::DestroyCollector(object)]);
                }
            }
            (Purpose::CacheView(id), Some(view)) => match self.caches.get_mut(&id) {
                Some(entry) => {
                    entry.view = Some(view.clone());
                    match entry.cache.prop_spec() {
                        Ok(properties) => entry.make_spec(obj_spec_for_view(view), properties),
                        Err(error) => self.drop_cache(id, &error),
                    }
                }
                None => self.discard([HubCall::DestroyView(view)]),
            },
            (Purpose::CacheFilter(id, _), Some(filter)) => match self.caches.get_mut(&id) {
                Some(entry) => {
                    entry.filter = Some(filter.clone());
                    entry.direct = false;
                    if let Some(done) = entry.done.take() {
                        if done.send(Ok(id)).is_err() {
                            return self.remove_cache(id, None);
                        }
                    }
                    self.filter_created(&filter);
                }
                None => self.discard([HubCall::DestroyFilter(filter)]),
            },
            (Purpose::TaskView, Some(view)) if running => self.task_view = Some(view),
            (Purpose::TaskView, Some(view)) => self.discard([HubCall::DestroyView(view)]),
            (Purpose::TaskFilter(_), Some(filter)) if running => {
                self.task_filter = Some(filter.clone());
                self.filter_created(&filter);
            }
            (Purpose::TaskFilter(_), Some(filter)) => {
                self.discard([HubCall::DestroyFilter(filter)])
            }
            (Purpose::Destroy(_, Some(done)), _) => drop(done.send(Ok(()))),
            (Purpose::RemoveTasks(tasks), _) => self.tasks_removed(tasks),
            _ => {}
        }
    }

    fn filter_created(&mut self, filter: &ManagedObjectReference) {
        let mut updated = Vec::new();
        for update in std::mem::take(&mut self.early) {
            if update.filter.value == filter.value {
                updated.extend(self.apply(update));
            }
        }
        if !self.truncated && self.resync == Resync::No {
            // Only this one: the open wait has yet to answer for the others.
            self.tell_synced(&updated, false);
        }
        self.expect_new_objects();
    }

    fn tasks_added(
        &mut self,
        added: Vec<(u64, ManagedObjectReference)>,
        unresolved: &[ManagedObjectReference],
    ) {
        for (id, task) in added {
            if unresolved.iter().any(|u| u.value == task.value) {
                self.finish_task(&task.value, Err(Error::task_not_found(task.value.clone())));
                continue;
            }
            match self.tasks.get_mut(&task.value) {
                Some(entry) => {
                    entry.in_view = true;
                    entry.alone = false;
                    // It finished while the call was open, and someone watches it again since.
                    entry.read |= entry.id != id;
                    for added in entry.added.drain(..) {
                        let _ = added.send(Ok(()));
                    }
                }
                // It finished, or its waiters gave up, while the call was open.
                None => self.leaving.push(task),
            }
        }
        self.expect_new_objects();
    }

    /// See [`Self::ask_for_new`]. Also if the open wait ends before we can cancel it.
    fn expect_new_objects(&mut self) {
        if !self.config.for_vcsim {
            return;
        }
        self.want_cancel = self.wait.is_some();
        self.ask_for_new = true;
    }

    fn tasks_removed(&mut self, tasks: Vec<ManagedObjectReference>) {
        for task in tasks {
            // Watched again while the call was open
            if let Some(entry) = self.tasks.get_mut(&task.value) {
                entry.in_view = false;
                entry.read = true;
            }
            self.left.push(task.value);
        }
    }

    fn task_read(&mut self, id: u64, task: &str, info: TaskInfo) {
        let entry = self.tasks.get_mut(task);
        let Some(entry) = entry.filter(|entry| entry.id == id) else {
            return;
        };
        // While it isn't finished, all that comes is a change, and the server sends that.
        entry.read = false;
        if let Some(result) = task_result(info) {
            self.finish_task(task, result);
        }
    }

    /// Whether an error concerns the whole hub, one object that has to be created again, or only
    /// the cache or tasks of this call.
    fn call_failed(&mut self, purpose: Purpose, now: Instant, error: ClientError) {
        if !self.is_running() {
            debug!("Cleanup of the hub failed (ignored): {error}");
            // Each further call could take the whole timeout too.
            if is_outage(&error) {
                self.garbage.clear();
            }
            return;
        }
        if error.is_not_authenticated() {
            return self.end(error.into());
        }
        if is_outage(&error) {
            return self.outage(Some(purpose), now, error);
        }
        let lost = not_found(&error);
        match purpose {
            Purpose::Destroy(_, done) => {
                if lost.is_none() {
                    warn!("The hub could not remove an object from the server: {error}");
                }
                if let Some(done) = done {
                    let _ = done.send(Ok(()));
                }
            }
            Purpose::RemoveTasks(_) if is(&lost, &self.task_view) => self.task_view_lost(error),
            Purpose::RemoveTasks(_) => {
                debug!("Removing finished tasks from the view failed (ignored): {error}");
            }
            Purpose::CacheFilter(..) | Purpose::TaskFilter(_) if is(&lost, &self.collector) => {
                self.collector_lost(error);
            }
            Purpose::TaskFilter(_) if is(&lost, &self.task_view) => self.task_view_lost(error),
            Purpose::CacheView(id) | Purpose::CacheFilter(id, _) => {
                match self.caches.get_mut(&id) {
                    Some(entry) if is(&lost, &entry.view) => {
                        entry.view = None;
                        entry.spec = None;
                        if self.too_many_restarts() {
                            self.close(Err(error.into()));
                        }
                    }
                    _ => self.drop_cache(id, &error.into()),
                }
            }
            Purpose::ReadTask(id, task) => {
                if self.tasks.get(&task.value).is_some_and(|t| t.id == id) {
                    let error = match lost {
                        Some(_) => Error::task_not_found(task.value.clone()),
                        None => error.into(),
                    };
                    self.finish_task(&task.value, Err(error));
                }
            }
            Purpose::Collector => {
                let error = Error::from(error);
                let without = self.caches.iter().filter(|(_, c)| c.filter.is_none());
                for id in without.map(|(id, _)| *id).collect::<Vec<_>>() {
                    self.drop_cache(id, &error);
                }
                if self.task_filter.is_none() {
                    self.fail_tasks(&error);
                }
            }
            Purpose::TaskView | Purpose::TaskFilter(_) => self.fail_tasks(&error.into()),
            Purpose::AddTasks(tasks) => match lost {
                _ if is(&lost, &self.task_view) => self.task_view_lost(error),
                Some(Some(object)) if tasks.iter().any(|(_, t)| t.value == object.value) => {
                    let id = object.value;
                    self.finish_task(&id, Err(Error::task_not_found(id.clone())));
                }
                Some(_) if tasks.len() == 1 => {
                    let id = &tasks[0].1.value;
                    self.finish_task(id, Err(Error::task_not_found(id.clone())));
                }
                Some(_) => {
                    for (_, task) in &tasks {
                        if let Some(entry) = self.tasks.get_mut(&task.value) {
                            entry.alone = true;
                        }
                    }
                }
                None => {
                    let error = Error::from(error);
                    for (id, task) in tasks {
                        if self.tasks.get(&task.value).is_some_and(|t| t.id == id) {
                            self.fail_task(&task.value, &error);
                        }
                    }
                }
            },
        }
    }

    fn wait_reply(&mut self, now: Instant, reply: std::result::Result<HubValue, ClientError>) {
        if !self.is_running() {
            return;
        }
        let set = match reply {
            Ok(HubValue::Updates(set)) => set,
            Ok(_) => None,
            Err(error) => return self.wait_failed(now, error),
        };
        self.works_again();
        self.restarts = 0;
        self.truncated = false;
        let mut updated = Vec::new();
        if let Some(set) = set {
            self.version = set.version;
            self.truncated = set.truncated == Some(true);
            for update in set.filter_set.unwrap_or_default() {
                updated.extend(self.apply(update));
            }
        }
        if !self.truncated {
            // Our version is now from after these tasks were removed.
            self.left.drain(..self.left_before_wait);
            self.left_before_wait = 0;
            if self.resync == Resync::Collecting {
                self.end_resync();
            }
            if self.resync == Resync::No && !self.ask_for_new {
                self.tell_synced(&updated, true);
            }
        }
    }

    /// Everything has arrived for the caches in `updated` and, at the end of a wait, for all that
    /// it covers.
    fn tell_synced(&mut self, updated: &[CacheId], wait_ended: bool) {
        for (id, entry) in &mut self.caches {
            let is_updated = updated.contains(id);
            let is_complete = match entry.loading {
                Loading::New => is_updated,
                Loading::Asked => is_updated || wait_ended,
                Loading::Complete => false,
            };
            if is_complete {
                entry.loading = Loading::Complete;
                entry.cache.on_synced();
                // Its updates have counted already.
                self.updates += u64::from(!is_updated);
            }
        }
    }

    fn wait_failed(&mut self, now: Instant, error: ClientError) {
        if error.is_not_authenticated() {
            return self.end(error.into());
        }
        if is_outage(&error) {
            // The answer may be lost. With the same version the server sends it again, except
            // for a truncated one. The simulator never does.
            let truncated = std::mem::take(&mut self.truncated);
            if truncated || self.config.for_vcsim {
                self.start_over();
            }
            return self.outage(None, now, error);
        }
        let canceled = is_request_canceled_error(&error);
        let restart = canceled || error.is_fault(StructType::InvalidCollectorVersion);
        if not_found(&error).is_some() {
            self.collector_lost(error);
        } else if restart && (self.canceled || !self.too_many_restarts()) {
            if canceled && self.config.for_vcsim {
                // Nothing is lost.
                self.ask_for_new = true;
            } else {
                debug!("The hub starts over from the current state: {error}");
                self.start_over();
            }
        } else {
            self.close(Err(error.into()));
        }
    }

    /// The caches and tasks get their whole current state again.
    fn start_over(&mut self) {
        if !self.config.for_vcsim {
            self.resync = Resync::Needed;
        } else if self.config.collector.is_none() {
            let collector = self.collector.take();
            self.discard(collector.map(HubCall::DestroyCollector));
            self.forget_filters();
        } else {
            // We can't replace it, so there is no whole state. A resync would empty the caches.
            self.ask_for_new = true;
        }
    }

    fn too_many_restarts(&mut self) -> bool {
        self.restarts += 1;
        self.restarts > MAX_RESTARTS
    }

    /// Creates the list view and its filter again. Tasks are added again, and a dead one is found
    /// then.
    fn task_view_lost(&mut self, error: ClientError) {
        if self.too_many_restarts() {
            return self.close(Err(error.into()));
        }
        self.task_view = None;
        let filter = self.task_filter.take();
        self.discard(filter.map(HubCall::DestroyFilter));
        self.leaving.clear();
        for task in self.tasks.values_mut() {
            task.in_view = false;
            task.resyncing = false;
        }
    }

    /// The filters went with it, the views didn't. If one is gone too, creating its filter tells.
    fn collector_lost(&mut self, error: ClientError) {
        if self.config.collector.is_some() || self.too_many_restarts() {
            return self.close(Err(error.into()));
        }
        warn!("The hub's property collector is gone. Creating a new one: {error}");
        self.collector = None;
        self.forget_filters();
    }

    /// They went with their collector. The next one gets everything from the beginning.
    fn forget_filters(&mut self) {
        self.task_filter = None;
        for entry in self.caches.values_mut() {
            entry.filter = None;
            entry.resyncing = false;
            if entry.loading == Loading::Asked {
                entry.loading = Loading::New;
            }
        }
        self.resync = Resync::Needed;
    }

    /// Pauses, or ends the hub after [`Config::give_up_after`]. What was asked for stays, except
    /// for direct work.
    fn outage(&mut self, purpose: Option<Purpose>, now: Instant, error: ClientError) {
        let since = self.failing.as_ref().map_or(now, |(since, _)| *since);
        if now.duration_since(since) >= self.config.give_up_after {
            return self.end(error.into());
        }
        // 1, 2, 4, 8, 16, 30, 30, …
        let pause = Duration::from_secs(1 << self.failures.min(5)).min(Duration::from_secs(30));
        self.failures += 1;
        self.retry_at = Some(now + pause);
        debug!("The hub retries in {pause:?}: {error}");

        let error = Error::from(error);
        self.failing = Some((since, error.clone()));
        match purpose {
            None => return,
            Some(Purpose::Destroy(call, done)) => {
                // Direct or not: whoever asked is told, and the object is removed later.
                if let Some(done) = done {
                    let _ = done.send(Err(error));
                }
                self.garbage.push_back(Garbage { call, done: None });
                return;
            }
            // The server may have done it, and only the answer is lost.
            Some(Purpose::RemoveTasks(tasks)) => self.maybe_in_view(tasks),
            Some(Purpose::AddTasks(tasks)) => {
                self.maybe_in_view(tasks.into_iter().map(|(_, task)| task));
            }
            Some(_) => {}
        }
        // Also if the call was for something else: direct work doesn't wait behind it.
        let direct = self.caches.iter().filter(|(_, c)| c.direct);
        for id in direct.map(|(id, _)| *id).collect::<Vec<_>>() {
            self.drop_cache(id, &error);
        }
        for task in self.tasks.values_mut() {
            for added in task.added.drain(..) {
                let _ = added.send(Err(error.clone()));
            }
        }
    }

    /// Whoever still watches these tasks adds them again and reads them. The others leave.
    fn maybe_in_view(&mut self, tasks: impl IntoIterator<Item = ManagedObjectReference>) {
        for task in tasks {
            match self.tasks.get_mut(&task.value) {
                Some(entry) => {
                    entry.in_view = false;
                    entry.read = true;
                }
                None => self.leaving.push(task),
            }
        }
    }

    // ---------------------------------------------------------------- updates

    /// Returns the cache that got the update.
    fn apply(&mut self, update: PropertyFilterUpdate) -> Option<CacheId> {
        let filter = &update.filter.value;
        let is_it =
            |f: &Option<ManagedObjectReference>| f.as_ref().is_some_and(|f| f.value == *filter);
        if is_it(&self.task_filter) {
            for object in update.object_set.unwrap_or_default() {
                self.task_update(object);
            }
            return None;
        }
        let cache = self.caches.iter_mut().find(|(_, c)| is_it(&c.filter));
        if let Some((&id, entry)) = cache {
            let objects = update.object_set.unwrap_or_default();
            self.updates += 1;
            if let Err(error) = entry.cache.process_update(objects) {
                self.drop_cache(id, &error);
            }
            return Some(id);
        }
        if self.call_is_no_filter() {
            debug!("Updates for unknown filter '{filter}'");
        } else {
            self.early.push(update);
        }
        None
    }

    fn task_update(&mut self, update: ObjectUpdate) {
        let id = update.obj.value.clone();
        let Some(entry) = self.tasks.get_mut(&id) else {
            return;
        };
        if update.kind == Kind::Leave {
            // Either the server has deleted it, or this is from before we added it again. Adding
            // it once more tells: a deleted task is unresolved then.
            entry.in_view = false;
            return;
        }
        entry.resyncing = false;
        let missing = update.missing_set.unwrap_or_default();
        if let Some(missing) = missing.into_iter().find(|m| m.path == "info") {
            let error = ClientError::MethodFault(Arc::new(missing.fault));
            return self.finish_task(&id, Err(error.into()));
        }
        let changes = update.change_set.unwrap_or_default();
        let Some(info) = changes.into_iter().find(|c| c.name == "info") else {
            // Not seen so far
            debug!("Incomplete update of task '{id}'");
            entry.read = true;
            return;
        };
        match task_info(info) {
            Ok(info) => {
                if let Some(result) = task_result(info) {
                    self.finish_task(&id, result);
                }
            }
            Err(error) => self.finish_task(&id, Err(error)),
        }
    }

    /// Tells everyone who waits. The task leaves the view soon.
    fn finish_task(&mut self, id: &str, result: Result<Option<VimAny>>) {
        let Some(entry) = self.tasks.shift_remove(id) else {
            return;
        };
        self.task_ended = true;
        for added in entry.added {
            let _ = added.send(Ok(()));
        }
        if entry.in_view || entry.read {
            self.leaving.push(entry.task);
        }
        deliver(entry.waiters, result);
    }

    /// The hub can't watch it. Unlike a result, this also fails whoever still adds the task.
    fn fail_task(&mut self, id: &str, error: &Error) {
        if let Some(entry) = self.tasks.get_mut(id) {
            for added in entry.added.drain(..) {
                let _ = added.send(Err(error.clone()));
            }
        }
        self.finish_task(id, Err(error.clone()));
    }

    fn fail_tasks(&mut self, error: &Error) {
        for id in self.tasks.keys().cloned().collect::<Vec<_>>() {
            self.fail_task(&id, error);
        }
    }

    /// Removes a cache that can't work, and tells its owner.
    fn drop_cache(&mut self, id: CacheId, error: &Error) {
        let Some(entry) = self.caches.get_mut(&id) else {
            return;
        };
        match entry.done.take() {
            Some(done) => drop(done.send(Err(error.clone()))),
            None => {
                warn!("The hub removes a cache: {error}");
                entry.cache.on_error(error);
            }
        }
        self.remove_cache(id, None);
    }

    /// All current objects have arrived.
    fn end_resync(&mut self) {
        self.resync = Resync::No;
        for id in self.caches.keys().copied().collect::<Vec<_>>() {
            let entry = &mut self.caches[&id];
            if std::mem::take(&mut entry.resyncing) {
                self.updates += 1;
                if let Err(error) = entry.cache.end_resync() {
                    self.drop_cache(id, &error);
                }
            }
        }
        let missing = self.tasks.iter().filter(|(_, t)| t.resyncing);
        for id in missing.map(|(id, _)| id.clone()).collect::<Vec<_>>() {
            self.finish_task(&id, Err(Error::task_not_found(id.clone())));
        }
    }

    // ---------------------------------------------------------------- the end

    /// Tells everyone, and removes our objects from the server.
    fn close(&mut self, result: Result<()>) {
        self.fail_all(&result);
        self.discard_objects();
        self.retry_at = None;
        self.want_cancel = self.wait.is_some() && self.cancel.is_none();
        self.phase = Phase::Closing(result);
    }

    /// Without a session or a connection there is nothing to clean up.
    fn end(&mut self, error: Error) {
        let result = Err(error);
        self.fail_all(&result);
        self.garbage.clear();
        self.caches.clear();
        self.call = None;
        self.wait = None;
        self.cancel = None;
        self.phase = Phase::Ended(result);
    }

    /// Fails all commands that wait for something.
    fn fail_all(&mut self, result: &Result<()>) {
        let error = match result {
            Ok(()) => shutdown_requested(),
            Err(error) => error.clone(),
        };
        self.fail_tasks(&error);
        let queued = self.garbage.iter_mut().filter_map(|item| item.done.take());
        let mut removals: Vec<_> = queued.map(|(done, _)| done).collect();
        if let Some((_, Purpose::Destroy(_, done))) = &mut self.call {
            removals.extend(done.take());
        }
        for done in removals {
            let _ = done.send(Err(error.clone()));
        }
        for entry in self.caches.values_mut() {
            if let Some(done) = entry.done.take() {
                let _ = done.send(Err(error.clone()));
            } else if result.is_err() {
                entry.cache.on_error(&error);
            }
        }
    }
}

impl CacheEntry {
    fn make_spec(&mut self, objects: Vec<ObjectSpec>, properties: PropertySpec) {
        self.spec = Some(Arc::new(filter_spec(objects, properties)));
    }
}

impl HubCall {
    /// Only for calls that remove an object.
    fn copy(&self) -> Self {
        match self {
            HubCall::DestroyFilter(object) => HubCall::DestroyFilter(object.clone()),
            HubCall::DestroyView(object) => HubCall::DestroyView(object.clone()),
            HubCall::DestroyCollector(object) => HubCall::DestroyCollector(object.clone()),
            _ => unreachable!("not garbage"),
        }
    }
}

fn filter_spec(object_set: Vec<ObjectSpec>, properties: PropertySpec) -> PropertyFilterSpec {
    PropertyFilterSpec {
        object_set,
        prop_set: vec![properties],
        report_missing_objects_in_results: None,
    }
}

pub(super) fn shutdown_requested() -> Error {
    Error::internal("shutdown requested".to_string())
}

fn is_outage(error: &ClientError) -> bool {
    match error {
        ClientError::Transport(_) => true,
        ClientError::Http(error) => matches!(error.status(), 502..=504),
        _ => false,
    }
}

/// Whether the lost object is this one.
fn is(
    lost: &Option<Option<ManagedObjectReference>>,
    object: &Option<ManagedObjectReference>,
) -> bool {
    object.is_some() && lost.as_ref().is_some_and(|lost| lost == object)
}

/// `Some` if an object doesn't exist, with the object if the fault names it.
fn not_found(error: &ClientError) -> Option<Option<ManagedObjectReference>> {
    match error {
        client::Error::MethodFault(fault) if error.is_fault(StructType::ManagedObjectNotFound) => {
            Some(fault_object(fault))
        }
        _ => None,
    }
}
