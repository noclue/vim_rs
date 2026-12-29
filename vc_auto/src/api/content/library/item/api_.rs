// Auto-generated API structs

/// The Content.Library.Item.Changes resource provides operations to get a history of the content changes made to a library item.
///
/// This resource was added in __vSphere API 6.9.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Changes<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Changes<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about a library item change.
    ///
    /// This operation was added in __vSphere API 6.9.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the parameter libraryItem requires `System.Read`.
    ///
    /// `GET /api/content/library/item/{libraryItem}/changes/{version}`
    ///
    /// Operation ID: `Content.Library.Item.Changes_get`
    ///
    /// ## Parameters:
    ///
    /// ### library_item
    /// Library item identifer.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### version
    /// Library item version.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.Version`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the specified library item change.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item or version is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        library_item: &str,
        version: &str,
    ) -> C::Output<crate::api::content::library::item::changes::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/{libraryItem}/changes/{version}")
                .path(&library_item)
                .path(&version)
                .json(),
        )
    }

    /// Returns commonly used information about the content changes made to a library item.
    ///
    /// This operation was added in __vSphere API 6.9.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the parameter libraryItem requires `System.Read`.
    ///
    /// `GET /api/content/library/item/{libraryItem}/changes`
    ///
    /// Operation ID: `Content.Library.Item.Changes_list`
    ///
    /// ## Parameters:
    ///
    /// ### library_item
    /// Library item identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of commonly used information about the library item changes.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, library_item: &str) -> C::Output<Vec<crate::api::content::library::item::changes::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/{libraryItem}/changes")
                .path(&library_item)
                .json(),
        )
    }
}

/// The Content.Library.Item.DownloadSession resource manipulates download sessions, which are used to download content from the Content Library Service. 
///
///  A download session is an object that tracks the download of content (that is, downloading content from the Content Library Service) and acts as a lease to keep the download links available. 
///
///  The *Content.Library.Item.Downloadsession.File* resource provides access to the download links.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct DownloadSession<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> DownloadSession<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Cancels the download session. This operation will abort any ongoing transfers and invalidate transfer urls that the client may be downloading from.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `POST /api/content/library/item/download-session/{downloadSessionId}?action=cancel`
    ///
    /// Operation ID: `Content.Library.Item.DownloadSession_cancel`
    ///
    /// ## Parameters:
    ///
    /// ### download_session_id
    /// Identifer of the download session that should be canceled.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.DownloadSession`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the download session is not in the *Content.Library.Item.DownloadSessionModel.State.ACTIVE* state.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no download session with the given identifier exists.
    pub fn cancel(&self, download_session_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item/download-session/{downloadSessionId}?action=cancel")
                .path(&download_session_id)
                .empty(),
        )
    }

    /// Creates a new download session.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the property *Content.Library.Item.DownloadSessionModel.library_item_id* requires `ContentLibrary.DownloadSession`.
    ///
    /// `POST /api/content/library/item/download-session`
    ///
    /// Operation ID: `Content.Library.Item.DownloadSession_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for the new download session to be created.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the new download session being created.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.content.library.item.DownloadSession`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the session specification is not valid.
    ///
    ///  format.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item targeted by the download does not exist.
    pub fn create(
        &self,
        body: &crate::api::content::library::item::DownloadSessionModel,
        options: &crate::api::content::library::item::download_session::CreateOptions,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item/download-session")
                .body(&body)
                .header("Client-Token", &options.client_token)
                .json(),
        )
    }

    /// Deletes a download session. This removes the session and all information associated with it. 
    ///
    ///  Removing a download session leaves any current transfers for that session in an indeterminate state (there is no guarantee that the transfers will be able to complete). However there will no longer be a means of inspecting the status of those downloads except by seeing the effect on the library item. 
    ///
    ///  Download sessions for which there is no download activity or which are complete will automatically be expired and then deleted after a period of time.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `DELETE /api/content/library/item/download-session/{downloadSessionId}`
    ///
    /// Operation ID: `Content.Library.Item.DownloadSession_delete`
    ///
    /// ## Parameters:
    ///
    /// ### download_session_id
    /// Identifier of the download session to be deleted.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.DownloadSession`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the download session does not exist.
    pub fn delete(&self, download_session_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/content/library/item/download-session/{downloadSessionId}")
                .path(&download_session_id)
                .empty(),
        )
    }

    /// Terminates the download session with a client specified error message. 
    ///
    ///  This is useful in transmitting client side failures (for example, not being able to download a file) to the server side.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `POST /api/content/library/item/download-session/{downloadSessionId}?action=fail`
    ///
    /// Operation ID: `Content.Library.Item.DownloadSession_fail`
    ///
    /// ## Parameters:
    ///
    /// ### download_session_id
    /// Identifier of the download session to fail.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.DownloadSession`.
    ///
    /// ### client_error_message
    /// Client side error message. This can be useful in providing some extra details about the client side failure. Note that the message won't be translated to the user's locale.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the download session is not in the *Content.Library.Item.DownloadSessionModel.State.ACTIVE* state.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the download session does not exist.
    pub fn fail(
        &self,
        download_session_id: &str,
        client_error_message: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item/download-session/{downloadSessionId}?action=fail")
                .path(&download_session_id)
                .field("client_error_message", &client_error_message)
                .empty(),
        )
    }

    /// Gets the download session with the specified identifier, including the most up-to-date status information for the session.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/content/library/item/download-session/{downloadSessionId}`
    ///
    /// Operation ID: `Content.Library.Item.DownloadSession_get`
    ///
    /// ## Parameters:
    ///
    /// ### download_session_id
    /// Identifier of the download session to retrieve.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.DownloadSession`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Content.Library.Item.DownloadSessionModel* instance with the given downloadSessionId.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no download session with the given downloadSessionId exists.
    pub fn get(&self, download_session_id: &str) -> C::Output<crate::api::content::library::item::DownloadSessionModel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/download-session/{downloadSessionId}")
                .path(&download_session_id)
                .json(),
        )
    }

    /// Keeps a download session alive. This operation is allowed only if the session is in the *Content.Library.Item.DownloadSessionModel.State.ACTIVE* state. 
    ///
    ///  If there is no activity for a download session for a certain period of time, the download session will expire. The download session expiration timeout is configurable in the Content Library Service system configuration. The default is five minutes. Invoking this operation enables a client to specifically extend the lifetime of an active download session.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `POST /api/content/library/item/download-session/{downloadSessionId}?action=keep-alive`
    ///
    /// Operation ID: `Content.Library.Item.DownloadSession_keepAlive`
    ///
    /// ## Parameters:
    ///
    /// ### download_session_id
    /// Identifier of the download session whose lifetime should be extended.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.DownloadSession`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the download session is not in the *Content.Library.Item.DownloadSessionModel.State.ACTIVE* state.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no download session with the given identifier exists.
    pub fn keep_alive(
        &self,
        download_session_id: &str,
        options: &crate::api::content::library::item::download_session::KeepAliveOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item/download-session/{downloadSessionId}?action=keep-alive")
                .path(&download_session_id)
                .field("progress", &options.progress)
                .empty(),
        )
    }

    /// Lists the identifiers of the download sessions created by the calling user. Optionally may filter by library item.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.item.DownloadSession` referenced by the parameter libraryItemId requires `ContentLibrary.DownloadSession`.
    ///
    /// `GET /api/content/library/item/download-session`
    ///
    /// Operation ID: `Content.Library.Item.DownloadSession_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers of all download sessions created by the calling user.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.content.library.item.DownloadSession`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a library item identifier is given for an item which does not exist.
    pub fn list(&self, options: &crate::api::content::library::item::download_session::ListOptions) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/download-session")
                .query("library_item_id", &options.library_item_id)
                .json(),
        )
    }
}

/// The Content.Library.Item.File resource can be used to query for information on the files within a library item. Files are objects which are added to a library item through the *Content.Library.Item.UpdateSession* and *Content.Library.Item.Updatesession.File* resources.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct File<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> File<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the information for a single file in a library item by its name.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the parameter libraryItemId requires `System.Read`.
    ///
    /// `GET /api/content/library/item/{libraryItemId}/file?name`
    ///
    /// Operation ID: `Content.Library.Item.File_get`
    ///
    /// ## Parameters:
    ///
    /// ### library_item_id
    /// Identifier of the library item whose file information should be returned.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### name
    /// Name of the file in the library item whose information should be returned.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Content.Library.Item.File.Info* object with information on the specified file.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if *Content.Library.Item.File.Info.file_download_endpoint* URI cannot be constructed for the file due to unsupported characters in file name.
    ///
    /// This error was added in __vSphere API 9.0.0.0__.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if libraryItemId refers to a library item that does not exist.
    ///
    ///  if name refers to a file that does not exist in the library item.
    pub fn get(
        &self,
        library_item_id: &str,
        name: &str,
    ) -> C::Output<crate::api::content::library::item::file::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/{libraryItemId}/file")
                .path(&library_item_id)
                .query("name", &name)
                .json(),
        )
    }

    /// Lists all of the files that are stored within a given library item.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the parameter libraryItemId requires `System.Read`.
    ///
    /// `GET /api/content/library/item/{libraryItemId}/file`
    ///
    /// Operation ID: `Content.Library.Item.File_list`
    ///
    /// ## Parameters:
    ///
    /// ### library_item_id
    /// Identifier of the library item whose files should be listed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of all of the files that are stored within the given library item.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if *Content.Library.Item.File.Info.file_download_endpoint* URI cannot be constructed for the file due to unsupported characters in file name.
    ///
    /// This error was added in __vSphere API 9.0.0.0__.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if libraryItemId refers to a library item that does not exist.
    pub fn list(&self, library_item_id: &str) -> C::Output<Vec<crate::api::content::library::item::file::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/{libraryItemId}/file")
                .path(&library_item_id)
                .json(),
        )
    }
}

/// Content.Library.Item.Storage is a resource that represents a specific instance of a file stored on a storage backing. Unlike *Content.Library.Item.File*, which is abstract, storage represents concrete files on the various storage backings. A file is only represented once in *Content.Library.Item.File*, but will be represented multiple times (once for each storage backing) in Content.Library.Item.Storage. The Content.Library.Item.Storage resource provides information on the storage backing and the specific location of the file in that backing to privileged users who want direct access to the file on the storage medium.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Storage<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Storage<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the storage information for a specific file in a library item.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the parameter libraryItemId requires `ContentLibrary.ReadStorage`.
    ///
    /// `GET /api/content/library/item/{libraryItemId}/storage?file_name`
    ///
    /// Operation ID: `Content.Library.Item.Storage_get`
    ///
    /// ## Parameters:
    ///
    /// ### library_item_id
    /// Identifier of the library item whose storage information should be retrieved.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### file_name
    /// Name of the file for which the storage information should be listed.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of all the storage items for the given file within the given library item.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified library item does not exist.
    ///
    ///  if the specified file does not exist in the given library item.
    pub fn get(
        &self,
        library_item_id: &str,
        file_name: &str,
    ) -> C::Output<Vec<crate::api::content::library::item::storage::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/{libraryItemId}/storage")
                .path(&library_item_id)
                .query("file_name", &file_name)
                .json(),
        )
    }

    /// Lists all storage items for a given library item.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the parameter libraryItemId requires `ContentLibrary.ReadStorage`.
    ///
    /// `GET /api/content/library/item/{libraryItemId}/storage`
    ///
    /// Operation ID: `Content.Library.Item.Storage_list`
    ///
    /// ## Parameters:
    ///
    /// ### library_item_id
    /// Identifier of the library item whose storage information should be listed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of all storage items for a given library item.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified library item does not exist.
    pub fn list(&self, library_item_id: &str) -> C::Output<Vec<crate::api::content::library::item::storage::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/{libraryItemId}/storage")
                .path(&library_item_id)
                .json(),
        )
    }
}

/// The Content.Library.Item.UpdateSession resource manipulates sessions that are used to upload content into the Content Library Service, and/or to remove files from a library item. 
///
///  An update session is a resource which tracks changes to content. An update session is created with a set of files that are intended to be uploaded to a specific *Content.Library.ItemModel*, or removed from an item. The session object can be used to track the uploads and inspect the changes that are being made to the item by that upload. It can also serve as a channel to check on the result of the upload, and status messages such as errors and warnings for the upload. 
///
///  Modifications are not visible to other clients unless the session is completed and all necessary files have been received. 
///
///  The management of the files within the session is done through the *Content.Library.Item.Updatesession.File* resource.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct UpdateSession<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> UpdateSession<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Cancels the update session and sets its state to *Content.Library.Item.UpdateSessionModel.State.CANCELED*. This operation will free up any temporary resources currently associated with the session. 
    ///
    ///  This operation is not allowed if the session has been already completed. 
    ///
    ///  Cancelling an update session will cancel any in progress transfers (either uploaded by the client or pulled by the server). Any content that has been already received will be scheduled for deletion.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `POST /api/content/library/item/update-session/{updateSessionId}?action=cancel`
    ///
    /// Operation ID: `Content.Library.Item.UpdateSession_cancel`
    ///
    /// ## Parameters:
    ///
    /// ### update_session_id
    /// Identifier of the update session that should be canceled.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.UpdateSession`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the update session is not in the *Content.Library.Item.UpdateSessionModel.State.ACTIVE* state.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no update session with the given identifier exists.
    pub fn cancel(&self, update_session_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item/update-session/{updateSessionId}?action=cancel")
                .path(&update_session_id)
                .empty(),
        )
    }

    /// Completes the update session. This indicates that the client has finished making all the changes required to the underlying library item. If the client is pushing the content to the server, the library item will be updated once this call returns. If the server is pulling the content, the call may return before the changes become visible. In that case, the client can track the session to know when the server is done. 
    ///
    ///  This operation requires the session to be in the *Content.Library.Item.UpdateSessionModel.State.ACTIVE* state. 
    ///
    ///  Depending on the type of the library item associated with this session, a type adapter may be invoked to verify the validity of the files uploaded. The user can explicitly validate the session before completing the session by using the *POST /content/library/item/update-session/{updateSessionId}/file?action=validate* operation. 
    ///
    ///  Modifications are not visible to other clients unless the session is completed and all necessary files have been received.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `POST /api/content/library/item/update-session/{updateSessionId}?action=complete`
    ///
    /// Operation ID: `Content.Library.Item.UpdateSession_complete`
    ///
    /// ## Parameters:
    ///
    /// ### update_session_id
    /// Identifier of the update session that should be completed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.UpdateSession`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the update session is not in the *Content.Library.Item.UpdateSessionModel.State.ACTIVE* state, or if some of the files that will be uploaded by the client aren't received correctly.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no update session with the given identifier exists.
    pub fn complete(&self, update_session_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item/update-session/{updateSessionId}?action=complete")
                .path(&update_session_id)
                .empty(),
        )
    }

    /// Creates a new update session. An update session is used to make modifications to a library item. Modifications are not visible to other clients unless the session is completed and all necessary files have been received. 
    ///
    ///  Content Library Service allows only one single update session to be active for a specific library item.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.Item` referenced by the property *Content.Library.Item.UpdateSessionModel.library_item_id* requires `ContentLibrary.UpdateSession`.
    ///
    /// `POST /api/content/library/item/update-session`
    ///
    /// Operation ID: `Content.Library.Item.UpdateSession_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for the new update session to be created.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the new update session being created.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.content.library.item.UpdateSession`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// -  if the session specification is not valid.
    /// -  if the clientToken does not conform to the UUID format.
    ///
    /// ***Vapi.Std.Errors.InvalidElementType***  if the update session is being created on a subscribed library item.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the item targeted for update does not exist.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if there is another update session on the same library item.
    pub fn create(
        &self,
        body: &crate::api::content::library::item::UpdateSessionModel,
        options: &crate::api::content::library::item::update_session::CreateOptions,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item/update-session")
                .body(&body)
                .header("Client-Token", &options.client_token)
                .json(),
        )
    }

    /// Deletes an update session. This removes the session and all information associated with it. 
    ///
    ///  Removing an update session leaves any current transfers for that session in an indeterminate state (there is no guarantee that the server will terminate the transfers, or that the transfers can be completed). However there will no longer be a means of inspecting the status of those uploads except by seeing the effect on the library item. 
    ///
    ///  Update sessions for which there is no upload activity or which are complete will automatically be deleted after a period of time.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `DELETE /api/content/library/item/update-session/{updateSessionId}`
    ///
    /// Operation ID: `Content.Library.Item.UpdateSession_delete`
    ///
    /// ## Parameters:
    ///
    /// ### update_session_id
    /// Identifer of the update session to delete.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.UpdateSession`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the update session is in the *Content.Library.Item.UpdateSessionModel.State.ACTIVE* state.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the update session does not exist.
    pub fn delete(&self, update_session_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/content/library/item/update-session/{updateSessionId}")
                .path(&update_session_id)
                .empty(),
        )
    }

    /// Terminates the update session with a client specified error message. 
    ///
    ///  This is useful in transmitting client side failures (for example, not being able to access a file) to the server side.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `POST /api/content/library/item/update-session/{updateSessionId}?action=fail`
    ///
    /// Operation ID: `Content.Library.Item.UpdateSession_fail`
    ///
    /// ## Parameters:
    ///
    /// ### update_session_id
    /// Identifier of the update session to fail.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.UpdateSession`.
    ///
    /// ### client_error_message
    /// Client side error message. This can be useful in providing some extra details about the client side failure. Note that the message won't be translated to the user's locale.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the update session is not in the *Content.Library.Item.UpdateSessionModel.State.ACTIVE* state.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the update session does not exist.
    pub fn fail(
        &self,
        update_session_id: &str,
        client_error_message: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item/update-session/{updateSessionId}?action=fail")
                .path(&update_session_id)
                .field("client_error_message", &client_error_message)
                .empty(),
        )
    }

    /// Gets the update session with the specified identifier, including the most up-to-date status information for the session.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/content/library/item/update-session/{updateSessionId}`
    ///
    /// Operation ID: `Content.Library.Item.UpdateSession_get`
    ///
    /// ## Parameters:
    ///
    /// ### update_session_id
    /// Identifier of the update session to retrieve.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.UpdateSession`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Content.Library.Item.UpdateSessionModel* instance with the given updateSessionId.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no update session with the given identifier exists.
    pub fn get(&self, update_session_id: &str) -> C::Output<crate::api::content::library::item::UpdateSessionModel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/update-session/{updateSessionId}")
                .path(&update_session_id)
                .json(),
        )
    }

    /// Keeps an update session alive. 
    ///
    ///  If there is no activity for an update session after a period of time, the update session will expire, then be deleted. The update session expiration timeout is configurable in the Content Library Service system configuration. The default is five minutes. Invoking this operation enables a client to specifically extend the lifetime of the update session.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `POST /api/content/library/item/update-session/{updateSessionId}?action=keep-alive`
    ///
    /// Operation ID: `Content.Library.Item.UpdateSession_keepAlive`
    ///
    /// ## Parameters:
    ///
    /// ### update_session_id
    /// Identifier of the update session whose lifetime should be extended.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.UpdateSession`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the update session is not in the *Content.Library.Item.UpdateSessionModel.State.ACTIVE* state.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no update session with the given identifier exists.
    pub fn keep_alive(
        &self,
        update_session_id: &str,
        options: &crate::api::content::library::item::update_session::KeepAliveOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item/update-session/{updateSessionId}?action=keep-alive")
                .path(&update_session_id)
                .field("client_progress", &options.client_progress)
                .empty(),
        )
    }

    /// Lists the identifiers of the update session created by the calling user. Optionally may filter by library item.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.library.item.UpdateSession` referenced by the parameter libraryItemId requires `ContentLibrary.UpdateSession`.
    ///
    /// `GET /api/content/library/item/update-session`
    ///
    /// Operation ID: `Content.Library.Item.UpdateSession_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers of all update sessions created by the calling user.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.content.library.item.UpdateSession`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a library item identifier is given for an item which does not exist.
    pub fn list(&self, options: &crate::api::content::library::item::update_session::ListOptions) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/update-session")
                .query("library_item_id", &options.library_item_id)
                .json(),
        )
    }

    /// Updates the properties of an update session. 
    ///
    ///  This is an incremental update to the update session. Any property in the *Content.Library.Item.UpdateSessionModel* schema that is missing or `null` will not be modified. 
    ///
    ///  This operation will only update the property *Content.Library.Item.UpdateSessionModel.warning_behavior* of the update session. This will not, for example, update the *Content.Library.Item.UpdateSessionModel.library_item_id* or *Content.Library.Item.UpdateSessionModel.state* of an update session. 
    ///
    ///  This operation requires the session to be in the *Content.Library.Item.UpdateSessionModel.State.ACTIVE* state.
    ///
    /// This operation was added in __vSphere API 6.8__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `PATCH /api/content/library/item/update-session/{updateSessionId}`
    ///
    /// Operation ID: `Content.Library.Item.UpdateSession_update`
    ///
    /// ## Parameters:
    ///
    /// ### update_session_id
    /// Identifer of the update session that should be updated.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.UpdateSession`.
    ///
    /// ### body
    /// Specification for the new property values to be set on the update session.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the update session is not in the *Content.Library.Item.UpdateSessionModel.State.ACTIVE* state.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***  if the update session specification is not valid.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the update session does not exist.
    pub fn update(
        &self,
        update_session_id: &str,
        body: &crate::api::content::library::item::UpdateSessionModel,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/content/library/item/update-session/{updateSessionId}")
                .path(&update_session_id)
                .body(&body)
                .empty(),
        )
    }
}

