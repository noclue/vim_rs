//! Makes the calls that the core asks for.

use crate::core::client::{Error, Result, VimClientHandle};
use crate::mo::{ListView, PropertyCollector, PropertyFilter, Task, ViewManager};
use crate::types::structs::{ManagedObjectReference, WaitOptions};

use super::state::{HubCall, HubValue};

const MAX_OBJECT_UPDATES: i32 = 256;

pub(super) async fn make(client: VimClientHandle, call: HubCall) -> Result<HubValue> {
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
        HubCall::CreateListView => {
            let view = views()?.create_list_view(Some(&[])).await?;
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
