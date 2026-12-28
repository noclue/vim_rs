// Auto-generated operation options

/// Optional inputs of [`SubscribedItem::sync`].
#[derive(Debug, Default)]
pub struct SyncOptions {
    ///  Whether to synchronize optional files. This parameter applies to both types of subscriptions on-demand as well as sync-immediately.
    ///
    /// This parameter was added in __vSphere API 7.0.3.0__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    pub sync_optional_files: Option<bool>,
}

