use crate::blocking::Client;
use crate::core::client::Result;
/// EventHistoryCollector provides a mechanism for
/// retrieving historical data and updates when the server appends new
/// events.
#[derive(Clone)]
pub struct EventHistoryCollector {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl EventHistoryCollector {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Reads the 'scrollable view' from the current position.
    /// 
    /// The scrollable
    /// position is moved to the next newer page after the read. No item is
    /// returned when the end of the collector is reached.
    ///
    /// ## Parameters:
    ///
    /// ### max_count
    /// The maximum number of items in the page.
    #[inline]
    pub fn read_next_events(&self, max_count: i32) -> Result<Option<Vec<crate::types::structs::Event>>> {
        let input = crate::mo::event_history_collector::ReadNextEventsRequestType {max_count, };
        let bytes_opt = self.client.invoke_optional("", "EventHistoryCollector", &self.mo_id, "ReadNextEvents", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Reads the 'scrollable view' from the current position.
    /// 
    /// The scrollable
    /// position is moved to the next older page after the read. No item is
    /// returned when the head of the collector is reached.
    ///
    /// ## Parameters:
    ///
    /// ### max_count
    /// The maximum number of items in the page.
    #[inline]
    pub fn read_previous_events(&self, max_count: i32) -> Result<Option<Vec<crate::types::structs::Event>>> {
        let input = crate::mo::event_history_collector::ReadPreviousEventsRequestType {max_count, };
        let bytes_opt = self.client.invoke_optional("", "EventHistoryCollector", &self.mo_id, "ReadPreviousEvents", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Destroys this collector.
    #[inline]
    pub fn destroy_collector(&self) -> Result<()> {
        self.client.invoke_void("", "EventHistoryCollector", &self.mo_id, "DestroyCollector", None)
    }
    /// Moves the "scrollable view" to the item immediately preceding the
    /// "viewable latest page".
    /// 
    /// If you use "readPrev",
    /// *ReadPreviousTasks* or
    /// *ReadPreviousEvents*,
    /// all items
    /// are retrieved from the newest item to the oldest item.
    #[inline]
    pub fn reset_collector(&self) -> Result<()> {
        self.client.invoke_void("", "EventHistoryCollector", &self.mo_id, "ResetCollector", None)
    }
    /// Moves the "scrollable view" to the oldest item.
    /// 
    /// If you use
    /// *ReadNextTasks* or
    /// *ReadNextEvents*,
    /// all items are retrieved from the oldest item to the newest item. This
    /// is the default setting when the collector is created.
    #[inline]
    pub fn rewind_collector(&self) -> Result<()> {
        self.client.invoke_void("", "EventHistoryCollector", &self.mo_id, "RewindCollector", None)
    }
    /// Sets the "viewable latest page" size to contain at most the
    /// number of items specified by the maxCount parameter).
    ///
    /// ## Parameters:
    ///
    /// ### max_count
    /// The maximum number of items in the page.
    #[inline]
    pub fn set_collector_page_size(&self, max_count: i32) -> Result<()> {
        let input = crate::mo::event_history_collector::SetCollectorPageSizeRequestType {max_count, };
        self.client.invoke_void("", "EventHistoryCollector", &self.mo_id, "SetCollectorPageSize", Some(&input))
    }
    /// The filter used to create this collector.
    /// 
    /// The type of the returned filter is determined by the managed object
    /// for which the collector is created.
    #[inline]
    pub fn filter(&self) -> Result<crate::types::vim_any::VimAny> {
        let pv_opt = self.client.fetch_property_raw("", "EventHistoryCollector", &self.mo_id, "filter")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property filter was empty".to_string()))?;
        let result: crate::types::vim_any::VimAny = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// Indicates whether the *EventHistoryCollector.latestPage* is initialized.
    /// 
    /// If the
    /// *EventFilterSpec.delayedInit* is `false` or unset this property is always true.
    /// 
    /// ***Since:*** vSphere API Release 8.0.3.0
    #[inline]
    pub fn initialized(&self) -> Result<Option<bool>> {
        let pv_opt = self.client.fetch_property_raw("", "EventHistoryCollector", &self.mo_id, "initialized")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// The items in the 'viewable latest page'.
    /// 
    /// As new events that match the
    /// collector's *EventFilterSpec* are created, they are added to this
    /// page, and the oldest events are removed from the collector to keep the
    /// size of the page to that allowed by
    /// *HistoryCollector.SetCollectorPageSize*.
    /// 
    /// The "oldest event" is the one with the smallest key (event ID). The
    /// events in the returned page are unordered.
    /// While `initialized` is `false` this property will remain empty and once the Collector is initialized it will be populated.
    /// While `initialized` is `true` this property is populated immediately.
    #[inline]
    pub fn latest_page(&self) -> Result<Option<Vec<crate::types::structs::Event>>> {
        let pv_opt = self.client.fetch_property_raw("", "EventHistoryCollector", &self.mo_id, "latestPage")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
