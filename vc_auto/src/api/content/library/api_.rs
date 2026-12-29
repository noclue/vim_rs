// Auto-generated API structs

/// The Content.Library.Item resource provides operations for managing library items.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Item<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Item<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Copies a library item. 
    ///
    ///  Copying a library item allows a duplicate to be made within the same or different library. The copy occurs by first creating a new library item, whose identifier is returned. The content of the library item is then copied asynchronously. This copy can be tracked as a task. 
    ///
    ///  If the copy fails, Content Library Service will roll back the copy by deleting any content that was already copied, and removing the new library item. A failure during rollback may require manual cleanup by an administrator. 
    ///
    ///  A library item cannot be copied into a subscribed library.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the parameter sourceLibraryItemId requires `System.Read`. 
    ///   -  The resource `com.vmware.content.Library` referenced by the property *Content.Library.ItemModel.library_id* requires `ContentLibrary.AddLibraryItem`.
    ///
    /// `POST /api/content/library/item/{sourceLibraryItemId}?action=copy`
    ///
    /// Operation ID: `Content.Library.Item_copy`
    ///
    /// ## Parameters:
    ///
    /// ### source_library_item_id
    /// Identifier of the existing library item from which the content will be copied.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### body
    /// Specification for the new library item to be created.
    ///
    ///
    /// ## Returns:
    ///
    /// The identifier of the new library item into which the content is being copied.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// -  if one of the following is true for the new library item: 
    ///    - name is empty
    ///    - name exceeds 80 characters
    ///    - description exceeds 2000 characters
    ///
    /// -  if the clientToken does not conform to the UUID format.
    ///
    /// ***Vapi.Std.Errors.InvalidElementType***  if the *Content.Library.ItemModel.library_id* property of destinationCreateSpec refers to a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the content of the source library item specified by sourceLibraryItemId, or the content of the target library specified by the library ID (see *Content.Library.ItemModel.library_id*) property of destinationCreateSpec has been deleted from the storage backings (see LibraryModel#storageBackings) associated with it.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item with sourceLibraryItemId does not exist, or if the library referenced by the *Content.Library.ItemModel.library_id* property of destinationCreateSpec does not exist.
    ///
    /// ***500 Vapi.Std.Errors.ResourceInaccessible***: if the copy operation failed because the source or destination library item is not accessible.
    pub fn copy(
        &self,
        source_library_item_id: &str,
        body: &crate::api::content::library::ItemModel,
        options: &crate::api::content::library::item::CopyOptions,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item/{sourceLibraryItemId}?action=copy")
                .path(&source_library_item_id)
                .body(&body)
                .header("Client-Token", &options.client_token)
                .json(),
        )
    }

    /// Creates a new library item. 
    ///
    ///  A new library item is created without any content. After creation, content can be added through the *Content.Library.Item.UpdateSession* and *Content.Library.Item.Updatesession.File* resources. 
    ///
    ///  A library item cannot be created in a subscribed library.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the property *Content.Library.ItemModel.library_id* requires `ContentLibrary.AddLibraryItem`.
    ///
    /// `POST /api/content/library/item`
    ///
    /// Operation ID: `Content.Library.Item_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification that defines the properties of the new library item.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the new library item.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// -  if one of the following is true for the new library item: 
    ///    - name is empty
    ///    - name exceeds 80 characters
    ///    - description exceeds 2000 characters
    ///
    /// -  if the clientToken does not conform to the UUID format.
    ///
    /// ***Vapi.Std.Errors.InvalidElementType***  if the *Content.Library.ItemModel.library_id* property of createSpec refers to a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the content of the library specified by the library ID (see *Content.Library.ItemModel.library_id*) property of createSpec has been deleted from the storage backings (see LibraryModel#storageBackings) associated with it.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists***  if there is already a library item with same name in the library.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the *Content.Library.ItemModel.library_id* property of createSpec refers to a library that does not exist.
    pub fn create(
        &self,
        body: &crate::api::content::library::ItemModel,
        options: &crate::api::content::library::item::CreateOptions,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item")
                .body(&body)
                .header("Client-Token", &options.client_token)
                .json(),
        )
    }

    /// Deletes a library item. 
    ///
    ///  This operation will immediately remove the item from the library that owns it. The content of the item will be asynchronously removed from the storage backings. The content deletion can be tracked with a task. In the event that the task fails, an administrator may need to manually remove the files from the storage backing. 
    ///
    ///  This operation cannot be used to delete a library item that is a member of a subscribed library. Removing an item from a subscribed library requires deleting the item from the original published local library and syncing the subscribed library.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the parameter libraryItemId requires `ContentLibrary.DeleteLibraryItem`.
    ///
    /// `DELETE /api/content/library/item/{libraryItemId}`
    ///
    /// Operation ID: `Content.Library.Item_delete`
    ///
    /// ## Parameters:
    ///
    /// ### library_item_id
    /// Identifier of the library item to delete.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidElementType***  if the library item with the given libraryItemId is a member of a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the library item contains a virtual machine template and a virtual machine is checked out of the library item.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item with the specified libraryItemId does not exist.
    pub fn delete(&self, library_item_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/content/library/item/{libraryItemId}")
                .path(&library_item_id)
                .empty(),
        )
    }

    /// Returns identifiers of all the visible (as determined by authorization policy) library items matching the requested *Content.Library.Item.FindSpec*.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.content.Library` referenced by the property *Content.Library.Item.FindSpec.library_id* requires `System.Read`.
    ///
    /// `POST /api/content/library/item?action=find`
    ///
    /// Operation ID: `Content.Library.Item_find`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification describing what properties to filter on.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of identifiers of all the visible library items matching the given spec.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.content.library.Item`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if no properties are specified in the spec.
    pub fn find(
        &self,
        body: &crate::api::content::library::item::FindSpec,
    ) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item?action=find")
                .body(&body)
                .json(),
        )
    }

    /// Returns the *Content.Library.ItemModel* with the given identifier.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the parameter libraryItemId requires `System.Read`.
    ///
    /// `GET /api/content/library/item/{libraryItemId}`
    ///
    /// Operation ID: `Content.Library.Item_get`
    ///
    /// ## Parameters:
    ///
    /// ### library_item_id
    /// Identifier of the library item to return.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Content.Library.ItemModel* instance with the given libraryItemId.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no item with the given libraryItemId exists.
    pub fn get(&self, library_item_id: &str) -> C::Output<crate::api::content::library::ItemModel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/{libraryItemId}")
                .path(&library_item_id)
                .json(),
        )
    }

    /// Returns the identifiers of all items in the given library.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `System.Read`.
    ///
    /// `GET /api/content/library/item?library_id`
    ///
    /// Operation ID: `Content.Library.Item_list`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the library whose items should be returned.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of identifiers of the items in the library specified by libraryId.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.content.library.Item`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library associated with libraryId does not exist.
    pub fn list(&self, library_id: &str) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item")
                .query("library_id", &library_id)
                .json(),
        )
    }

    /// Publishes the library item to specified subscriptions of the library. If no subscriptions are specified, then publishes the library item to all subscriptions of the library.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the parameter libraryItemId requires `ContentLibrary.PublishLibraryItem`.
    ///
    /// `POST /api/content/library/item/{libraryItemId}?action=publish`
    ///
    /// Operation ID: `Content.Library.Item_publish`
    ///
    /// ## Parameters:
    ///
    /// ### library_item_id
    /// Library item identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### force_sync_content
    /// Whether to synchronize file content as well as metadata. This parameter applies only if the subscription is on-demand.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***  If one or more arguments in subscriptions is not valid.
    ///
    /// ***Vapi.Std.Errors.InvalidElementType***  If the library item specified by libraryItemId is a member of a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  If the library item specified by libraryItemId does not belong to a published library.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the library item specified by libraryItemId does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the system reports an error while responding to the request.
    pub fn publish(
        &self,
        library_item_id: &str,
        force_sync_content: bool,
        options: &crate::api::content::library::item::PublishOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item/{libraryItemId}?action=publish")
                .path(&library_item_id)
                .field("force_sync_content", &force_sync_content)
                .field("subscriptions", &options.subscriptions)
                .empty(),
        )
    }

    /// Updates the specified properties of a library item. 
    ///
    ///  This is an incremental update to the library item. Properties that are missing or `null` in the update specification are left unchanged. 
    ///
    ///  This operation cannot update a library item that is a member of a subscribed library. Those items must be updated in the source published library and synchronized to the subscribed library.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the parameter libraryItemId requires `ContentLibrary.UpdateLibraryItem`.
    ///
    /// `PATCH /api/content/library/item/{libraryItemId}`
    ///
    /// Operation ID: `Content.Library.Item_update`
    ///
    /// ## Parameters:
    ///
    /// ### library_item_id
    /// Identifier of the library item to update.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### body
    /// Specification of the properties to set.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidElementType***  if the library item corresponding to libraryItemId is a member of a subscribed library.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***  if one of the following is true for the updateSpec: 
    ///    - name is empty
    ///    - name exceeds 80 characters
    ///    - description exceeds 2000 characters
    ///    - version is not equal to the current version of the library item
    ///
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the library item belongs to a published library with JSON persistence enabled (see *Content.Library.PublishInfo.persist_json_enabled*) and the content of the library item specified by libraryItemId has been deleted from the storage backings (see LibraryModel#storageBackings) associated with it.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists***  if there is already a library item with same name in the library.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item specified by libraryItemId does not exist.
    pub fn update(
        &self,
        library_item_id: &str,
        body: &crate::api::content::library::ItemModel,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/content/library/item/{libraryItemId}")
                .path(&library_item_id)
                .body(&body)
                .empty(),
        )
    }
}

/// The Content.Library.SubscribedItem resource manages the unique features of library items that are members of a subscribed library.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SubscribedItem<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SubscribedItem<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Evicts the cached content of a library item in a subscribed library. 
    ///
    ///  This operation allows the cached content of a library item to be removed to free up storage capacity. This operation will only work when a library item is synchronized on-demand. When a library is not synchronized on-demand, it always attempts to keep its cache up-to-date with the published source. Evicting the library item will set *Content.Library.ItemModel.cached* to false.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the parameter libraryItemId requires `ContentLibrary.EvictLibraryItem`.
    ///
    /// `POST /api/content/library/subscribed-item/{libraryItemId}?action=evict`
    ///
    /// Operation ID: `Content.Library.SubscribedItem_evict`
    ///
    /// ## Parameters:
    ///
    /// ### library_item_id
    /// Identifier of the library item whose content should be evicted.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidElementType***  if the library item specified by libraryItemId is not a member of a subscribed library.
    ///
    /// ***Vapi.Std.Errors.InvalidElementConfiguration***  if the library item specified by libraryItemId is a member of a subscribed library that does not synchronize on-demand.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the content of the library item specified by libraryItemId has been deleted from the storage backings (see LibraryModel#storageBackings) associated with it. 
    ///
    ///  For instance, this {@term error) is reported on evicting a library item in an on-demand subscribed library that was restored from backup, and the library item was deleted after backup, thus resulting in its content being deleted from the associated storage backings. In this scenario, the metadata of the library item is present on a restore, while its content has been deleted.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item specified by libraryItemId does not exist.
    pub fn evict(&self, library_item_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/subscribed-item/{libraryItemId}?action=evict")
                .path(&library_item_id)
                .empty(),
        )
    }

    /// Forces the synchronization of an individual library item in a subscribed library. 
    ///
    ///  Synchronizing an individual item will update that item's metadata from the remote source. If the source library item on the remote library has been deleted, this operation will delete the library item from the subscribed library as well. 
    ///
    ///  The default behavior of the synchronization is determined by the *Content.Library.SubscriptionInfo* of the library which owns the library item. 
    ///    - If *Content.Library.SubscriptionInfo.on_demand* is true, then the file content is not synchronized by default. In this case, only the library item metadata is synchronized. The file content may still be forcefully synchronized by passing true for the forceSyncContent parameter.
    ///    - If *Content.Library.SubscriptionInfo.on_demand* is false, then this call will always synchronize the file content. The forceSyncContent parameter is ignored when the subscription is not on-demand.
    ///   When the file content has been synchronized, the *Content.Library.ItemModel.cached* property will be true. 
    ///
    ///  This operation will return immediately and create an asynchronous task to perform the synchronization.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the parameter libraryItemId requires `ContentLibrary.SyncLibraryItem`.
    ///
    /// `POST /api/content/library/subscribed-item/{libraryItemId}?action=sync`
    ///
    /// Operation ID: `Content.Library.SubscribedItem_sync`
    ///
    /// ## Parameters:
    ///
    /// ### library_item_id
    /// Identifier of the library item to synchronize.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### force_sync_content
    /// Whether to synchronize file content as well as metadata. This parameter applies only if the subscription is on-demand.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidElementType***  if the library item specified by libraryItemId is not a member of a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the content of the library item specified by libraryItemId has been deleted from the storage backings (see LibraryModel#storageBackings) associated with it. 
    ///
    ///  For instance, this {@term error) is reported on synchronizing a library item in a subscribed library that was restored from backup, and the library item was deleted after backup, thus resulting in its content being deleted from the associated storage backings. In this scenario, the metadata of the library item is present on a restore, while its content has been deleted.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item specified by libraryItemId could not be found.
    pub fn sync(
        &self,
        library_item_id: &str,
        force_sync_content: bool,
        options: &crate::api::content::library::subscribed_item::SyncOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/subscribed-item/{libraryItemId}?action=sync")
                .path(&library_item_id)
                .field("force_sync_content", &force_sync_content)
                .field("sync_optional_files", &options.sync_optional_files)
                .empty(),
        )
    }
}

/// The Content.Library.Subscriptions resource provides operations for managing the subscription information of the subscribers of a published library.
///
/// This resource was added in __vSphere API 6.7.2__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Subscriptions<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Subscriptions<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a subscription of the published library.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter library requires `ContentLibrary.AddSubscription`.
    ///
    /// `POST /api/content/library/{library}/subscriptions`
    ///
    /// Operation ID: `Content.Library.Subscriptions_create`
    ///
    /// ## Parameters:
    ///
    /// ### library
    /// Identifier of the published library.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    /// ### body
    /// Specification for the subscription.
    ///
    ///
    /// ## Returns:
    ///
    /// Subscription identifier.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.content.library.Subscriptions`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists***  If a subscription of the published library to the specified subscribed library already exists. This is only applicable when subscribedLibrary#subscribedLibrary is specified.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***  If *Content.Library.Subscriptions.CreateSpec* contains invalid arguments.
    ///
    /// ***Vapi.Std.Errors.InvalidElementType***  If the library specified by library is a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  If the library specified by library is not a published library.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the library specified by library does not exist.
    ///
    ///  If the subscribed library specified by subscribedLibrary#subscribedLibrary does not exist at the vCenter instance specified by subscribedLibrary#vcenter.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error***  If the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible***  If the vCenter instance specified by subscribedLibrary#vcenter cannot be contacted or found.
    pub fn create(
        &self,
        library: &str,
        body: &crate::api::content::library::subscriptions::CreateSpec,
        options: &crate::api::content::library::subscriptions::CreateOptions,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/{library}/subscriptions")
                .path(&library)
                .body(&body)
                .header("Client-Token", &options.client_token)
                .json(),
        )
    }

    /// Deletes the specified subscription of the published library. The subscribed library associated with the subscription will not be deleted.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter library requires `ContentLibrary.DeleteSubscription`.
    ///
    /// `DELETE /api/content/library/{library}/subscriptions/{subscription}`
    ///
    /// Operation ID: `Content.Library.Subscriptions_delete`
    ///
    /// ## Parameters:
    ///
    /// ### library
    /// Identifier of the published library.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    /// ### subscription
    /// Subscription identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Subscriptions`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidElementType***  If the library specified by library is a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  If the library specified by library is not a published library.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the library specified by library does not exist.
    ///
    ///  If the subscription specified by subscription does not exist for the library specified by library.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the system reports an error while responding to the request.
    pub fn delete(
        &self,
        library: &str,
        subscription: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/content/library/{library}/subscriptions/{subscription}")
                .path(&library)
                .path(&subscription)
                .empty(),
        )
    }

    /// Returns information about the specified subscription of the published library.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter library requires `System.Read`.
    ///
    /// `GET /api/content/library/{library}/subscriptions/{subscription}`
    ///
    /// Operation ID: `Content.Library.Subscriptions_get`
    ///
    /// ## Parameters:
    ///
    /// ### library
    /// Identifier of the published library.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    /// ### subscription
    /// Identifier of the subscription.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Subscriptions`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the subscription.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***  If the subscription is not valid.
    ///
    /// ***Vapi.Std.Errors.InvalidElementType***  If the library specified by library is a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  If the library specified by library is not a published library.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the library specified by library does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the system reports an error while responding to the request.
    pub fn get(
        &self,
        library: &str,
        subscription: &str,
    ) -> C::Output<crate::api::content::library::subscriptions::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/{library}/subscriptions/{subscription}")
                .path(&library)
                .path(&subscription)
                .json(),
        )
    }

    /// Lists the subscriptions of the published library.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter library requires `System.Read`.
    ///
    /// `GET /api/content/library/{library}/subscriptions`
    ///
    /// Operation ID: `Content.Library.Subscriptions_list`
    ///
    /// ## Parameters:
    ///
    /// ### library
    /// Identifier of the published library.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of commonly used information about subscriptions of the published library.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidElementType***  If the library specified by library is a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  If the library specified by library is not a published library.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the library specified by library does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the system reports an error while responding to the request.
    pub fn list(&self, library: &str) -> C::Output<Vec<crate::api::content::library::subscriptions::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/{library}/subscriptions")
                .path(&library)
                .json(),
        )
    }

    /// Updates the specified subscription of the published library. 
    ///
    ///  This is an incremental update to the subscription. Except for the *Content.Library.Subscriptions.UpdateSpecPlacement* schema, properties that are missing or `null` in the update specification will be left unchanged. If spec#subscribedLibraryPlacement is specified, all properties of the current subscribed library placement will be replaced by this placement.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter library requires `ContentLibrary.UpdateSubscription`.
    ///
    /// `PATCH /api/content/library/{library}/subscriptions/{subscription}`
    ///
    /// Operation ID: `Content.Library.Subscriptions_update`
    ///
    /// ## Parameters:
    ///
    /// ### library
    /// Identifier of the published library.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    /// ### subscription
    /// subscription identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Subscriptions`.
    ///
    /// ### body
    /// Specification of the new property values to set on the subscription.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***  If *Content.Library.Subscriptions.UpdateSpec* contains invalid arguments.
    ///
    /// ***Vapi.Std.Errors.InvalidElementType***  If the library specified by library is a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  If the library specified by library is not a published library.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the library specified by library does not exist.
    ///
    ///  If the subscription specified by subscription does not exist for the library specified by library.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error***  If the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible***  If the subscribed library cannot be contacted or found.
    pub fn update(
        &self,
        library: &str,
        subscription: &str,
        body: &crate::api::content::library::subscriptions::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/content/library/{library}/subscriptions/{subscription}")
                .path(&library)
                .path(&subscription)
                .body(&body)
                .empty(),
        )
    }
}

/// The Content.Library.Usages resource manages usage of a content library by other resource(s). 
///
///  This resource tracks which resource(s) are consuming content from a content library or in other words are associated with a content library (for example, when a content library is associated with a Supervisor or Supervisor namespace). Adding usage on a content library enables a safe library deletion mechanism by checking library usages, and prevents accidental deletion of libraries that are in use. The library usage is tracked per library, and the library usage data will not be synchronized to the target library during sync operation. 
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Usages<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Usages<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Adds a resource usage on a content library. 
    ///
    ///  Adds a usage by a resource on a content library specified by the content library identifier and the associated resource URN. Once a resource usage is added on a content library, the Content Library service will prevent that library from being deleted, unless a force deletion is explicitly specified. This safeguard ensures that actively used libraries are not accidentally deleted which could otherwise disrupt dependent services or workloads.  
    ///
    ///  By default, usage protection applies only to the content library itself and not to the items inside it. This means that even if the library is in use, its individual items can still be deleted. If usage protection on library items is desired, set the *Content.Library.ConfigurationInfo.apply_library_usage_to_items* configuration flag. When this flag is set to `true`, the presence of library usage will also prevent deletion of individual library items inside it, unless the library is forcefully deleted. 
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `ContentLibrary.AddLibraryUsage`.
    ///
    /// `POST /api/content/library/{library}/usages`
    ///
    /// Operation ID: `Content.Library.Usages_add`
    ///
    /// ## Parameters:
    ///
    /// ### library
    /// The identifier of the content library for which the usage needs to be added.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    /// ### body
    /// Specification for the usage on a content library.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the usage on a content library.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.content.library.Usages`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists***  If the usage specified by AddSpec#resourceUrn already exists on the given content library.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***  If the resource URN specified by AddSpec#resourceUrn is not in a valid format.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the content library specified by library does not exist.
    pub fn add(
        &self,
        library: &str,
        body: &crate::api::content::library::usages::AddSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/{library}/usages")
                .path(&library)
                .body(&body)
                .json(),
        )
    }

    /// Retrieves the library usage information for a given usage identifier.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/content/library/{library}/usages/{usage}`
    ///
    /// Operation ID: `Content.Library.Usages_get`
    ///
    /// ## Parameters:
    ///
    /// ### library
    /// The identifier of the content library.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    /// ### usage
    /// The identifier of the content library usage.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Usages`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the usage on a content library.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: -  If the content library specified by library does not exist. 
    ///    -  If content library usage specified by usage does not exist.
    pub fn get(
        &self,
        library: &str,
        usage: &str,
    ) -> C::Output<crate::api::content::library::usages::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/{library}/usages/{usage}")
                .path(&library)
                .path(&usage)
                .json(),
        )
    }

    /// Retrieves the list of resources currently using a content library. A content library can be safely deleted if no usage is present for that library.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/content/library/{library}/usages`
    ///
    /// Operation ID: `Content.Library.Usages_list`
    ///
    /// ## Parameters:
    ///
    /// ### library
    /// The identifier of the content library for which the usage needs to be listed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Returns:
    ///
    /// A *Content.Library.Usages.ListResult* containing the list of resource(s) using the content library.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the content library associated with library does not exist.
    pub fn list(&self, library: &str) -> C::Output<crate::api::content::library::usages::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/{library}/usages")
                .path(&library)
                .json(),
        )
    }

    /// Removes a resource usage on a content library. 
    ///
    ///  Removes the usage of a resource on a content library. Once all the usage on the content library is removed, the content library service will permit deletion of the library. 
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `ContentLibrary.RemoveLibraryUsage`.
    ///
    /// `DELETE /api/content/library/{library}/usages/{usage}`
    ///
    /// Operation ID: `Content.Library.Usages_remove`
    ///
    /// ## Parameters:
    ///
    /// ### library
    /// The identifier of the content library for which the usage needs to be removed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    /// ### usage
    /// The usage to be removed from the content library.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Usages`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: -  If the content library specified by library does not exist. 
    ///    -  If content library usage specified by usage does not exist.
    pub fn remove(
        &self,
        library: &str,
        usage: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/content/library/{library}/usages/{usage}")
                .path(&library)
                .path(&usage)
                .empty(),
        )
    }
}

