//! Makes the calls that the core asks for.

use std::future::poll_fn;
use std::task::Poll;
use std::time::Duration;

use crate::core::client::{BoxFuture, Error, Result, VimClientHandle};
use crate::mo::{ListView, PropertyCollector, PropertyFilter, Task, ViewManager};
use crate::types::structs::{ManagedObjectReference, WaitOptions};

use super::state::{CallId, HubCall, HubValue};

const MAX_OBJECT_UPDATES: i32 = 256;

/// How long an answer may take, for a wait in addition to its own time. Only a connection that went
/// silent should reach this: the first state of a large inventory can take a while.
const TIMEOUT: Duration = Duration::from_secs(120);

pub(super) type Reply = Result<HubValue>;

/// The open calls of a hub. They survive when a future that polls them is dropped.
pub(super) struct Calls {
    client: VimClientHandle,
    open: Vec<Open>,
}

struct Open {
    id: CallId,
    is_wait: bool,
    reply: BoxFuture<'static, Reply>,
}

impl Calls {
    pub fn new(client: VimClientHandle) -> Self {
        let open = Vec::new();
        Self { client, open }
    }

    pub fn is_empty(&self) -> bool {
        self.open.is_empty()
    }

    pub fn start(&mut self, id: CallId, call: HubCall) {
        self.open.push(Open {
            id,
            is_wait: matches!(call, HubCall::Wait { .. }),
            reply: Box::pin(make(self.client.clone(), call)),
        });
    }

    /// The next answer, and whether it answers a wait. Needs an open call.
    pub async fn next(&mut self) -> (CallId, bool, Reply) {
        let open = &mut self.open;
        let (index, reply) = poll_fn(|cx| {
            for (index, call) in open.iter_mut().enumerate() {
                if let Poll::Ready(reply) = call.reply.as_mut().poll(cx) {
                    return Poll::Ready((index, reply));
                }
            }
            Poll::Pending
        })
        .await;
        let call = self.open.swap_remove(index);
        (call.id, call.is_wait, reply)
    }
}

pub(super) async fn make(client: VimClientHandle, call: HubCall) -> Reply {
    let timeout = match call {
        HubCall::Wait {
            max_wait_seconds, ..
        } => TIMEOUT + Duration::from_secs(max_wait_seconds.max(0) as u64),
        _ => TIMEOUT,
    };
    let client = client.with_timeout(timeout).unwrap_or(client);
    let collector =
        |mor: &ManagedObjectReference| PropertyCollector::new(client.clone(), &mor.value);
    let views = || match &client.service_content().view_manager {
        Some(views) => Ok(ViewManager::new(client.clone(), &views.value)),
        // Checked by the builder
        None => Err(Error::ParseError("ViewManager not available".to_string())),
    };
    match call {
        HubCall::CreateCollector => {
            let default = collector(&client.service_content().property_collector);
            let created = default.create_property_collector().await?;
            Ok(HubValue::Object(created))
        }
        HubCall::DestroyCollector(mor) => {
            collector(&mor).destroy_property_collector().await?;
            Ok(HubValue::None)
        }
        HubCall::CreateContainerView { container, kind } => {
            let kinds = [kind];
            let views = views()?;
            let view = views.create_container_view(&container, Some(&kinds), true);
            Ok(HubValue::Object(view.await?))
        }
        HubCall::CreateListView(objects) => {
            let view = views()?.create_list_view(Some(&objects)).await?;
            Ok(HubValue::Object(view))
        }
        HubCall::DestroyView(mor) => {
            let (kind, id) = (mor.r#type.as_str(), &mor.value);
            client
                .invoke_void("", kind, id, "DestroyView", None)
                .await?;
            Ok(HubValue::None)
        }
        HubCall::AddToListView(view, tasks) => {
            let view = ListView::new(client.clone(), &view.value);
            let unresolved = view.modify_list_view(Some(&tasks), Some(&[])).await?;
            Ok(HubValue::Unresolved(unresolved.unwrap_or_default()))
        }
        HubCall::RemoveFromListView(view, tasks) => {
            let view = ListView::new(client.clone(), &view.value);
            view.modify_list_view(Some(&[]), Some(&tasks)).await?;
            Ok(HubValue::None)
        }
        HubCall::CreateFilter {
            collector: mor,
            spec,
        } => {
            let filter = collector(&mor).create_filter(&spec, false).await?;
            Ok(HubValue::Object(filter))
        }
        HubCall::DestroyFilter(mor) => {
            let filter = PropertyFilter::new(client.clone(), &mor.value);
            filter.destroy_property_filter().await?;
            Ok(HubValue::None)
        }
        HubCall::ReadTask(task) => {
            let info = Task::new(client.clone(), &task.value).info().await?;
            Ok(HubValue::Task(Box::new(info)))
        }
        HubCall::Wait {
            collector: mor,
            version,
            max_wait_seconds,
        } => {
            let options = WaitOptions {
                max_wait_seconds: Some(max_wait_seconds),
                max_object_updates: Some(MAX_OBJECT_UPDATES),
            };
            let collector = collector(&mor);
            let updates = collector.wait_for_updates_ex(Some(&version), Some(&options));
            Ok(HubValue::Updates(updates.await?))
        }
        HubCall::CancelWait(mor) => {
            collector(&mor).cancel_wait_for_updates().await?;
            Ok(HubValue::None)
        }
    }
}
