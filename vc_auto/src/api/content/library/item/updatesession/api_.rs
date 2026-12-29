// Auto-generated API structs

/// The Content.Library.Item.Updatesession.File resource provides operations for accessing files within an update session. 
///
///  After an update session is created against a library item, the Content.Library.Item.Updatesession.File resource can be used to make changes to the underlying library item metadata as well as the content of the files. The following changes can be made: 
///    - deleting an existing file within the library item. This deletes both the metadata and the content.
///    - updating an existing file with new content.
///    - adding a new file to the library item.
///
///
///  The above changes are not applied or visible until the session is completed. See *Content.Library.Item.UpdateSession*.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct File<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> File<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Requests file content to be changed (either created, or updated). 
    ///
    ///  Depending on the source type of the file, this operation will either return an upload endpoint where the client can push the content, or the server will pull from the provided source endpoint. If a file with the same name already exists in this session, this operation will be used to update the content of the existing file. 
    ///
    ///  When importing a file directly from storage, where the source endpoint is a file or datastore URI, you will need to have the ContentLibrary.ReadStorage privilege on the library item. If the file is located in the same directory as the library storage backing folder, the server will move the file instead of copying it, thereby allowing instantaneous import of files for efficient backup and restore scenarios. In all other cases, a copy is performed rather than a move.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `POST /api/content/library/item/update-session/{updateSessionId}/file`
    ///
    /// Operation ID: `Content.Library.Item.Updatesession.File_add`
    ///
    /// ## Parameters:
    ///
    /// ### update_session_id
    /// Identifier of the update session to be modified.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.UpdateSession`.
    ///
    /// ### body
    /// Specification for the file that needs to be added or updated. This includes whether the client wants to push the content or have the server pull it.
    ///
    ///
    /// ## Returns:
    ///
    /// An *Content.Library.Item.Updatesession.File.Info* schema containing upload links as well as server side state tracking the transfer of the file.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***  if the fileSpec is invalid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***:
    /// -  if the content of the library item associated with the update session has been deleted from the storage backings (see LibraryModel#storageBackings) associated with it.
    /// -  if metadata files such as manifest and certificate file are added after the OVF descriptor file. This is applicable to update sessions with library item type OVF only. This error was added in vSphere 6.8.0.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller doesn't have ContentLibrary.ReadStorage privilege on the library item of the update session and source type *Content.Library.Item.Updatesession.File.SourceType.PULL* is requested for a file or datastore source endpoint (that is, not HTTP or HTTPs based endpoint).
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the update session doesn't exist.
    pub fn add(
        &self,
        update_session_id: &str,
        body: &crate::api::content::library::item::updatesession::file::AddSpec,
    ) -> C::Output<crate::api::content::library::item::updatesession::file::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item/update-session/{updateSessionId}/file")
                .path(&update_session_id)
                .body(&body)
                .json(),
        )
    }

    /// Retrieves information about a specific file in the snapshot of the library item at the time when the update session was created.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/content/library/item/update-session/{updateSessionId}/file/{fileName}`
    ///
    /// Operation ID: `Content.Library.Item.Updatesession.File_get`
    ///
    /// ## Parameters:
    ///
    /// ### update_session_id
    /// Identifier of the update session.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.UpdateSession`.
    ///
    /// ### file_name
    /// Name of the file.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the file.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the file doesn't exist in the library item associated with the update session.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the update session doesn't exist.
    pub fn get(
        &self,
        update_session_id: &str,
        file_name: &str,
    ) -> C::Output<crate::api::content::library::item::updatesession::file::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/update-session/{updateSessionId}/file/{fileName}")
                .path(&update_session_id)
                .path(&file_name)
                .json(),
        )
    }

    /// Lists all files in the library item associated with the update session.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/content/library/item/update-session/{updateSessionId}/file`
    ///
    /// Operation ID: `Content.Library.Item.Updatesession.File_list`
    ///
    /// ## Parameters:
    ///
    /// ### update_session_id
    /// Identifier of the update session.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.UpdateSession`.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of the files in the library item associated with the update session. This list may be empty if the caller has removed all the files as part of this session (in which case completing the update session will result in an empty library item).
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the update session doesn't exist.
    pub fn list(&self, update_session_id: &str) -> C::Output<Vec<crate::api::content::library::item::updatesession::file::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/update-session/{updateSessionId}/file")
                .path(&update_session_id)
                .json(),
        )
    }

    /// Requests a file to be removed. 
    ///
    ///  The file will only be effectively removed when the update session is completed.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `DELETE /api/content/library/item/update-session/{updateSessionId}/file/{fileName}`
    ///
    /// Operation ID: `Content.Library.Item.Updatesession.File_remove`
    ///
    /// ## Parameters:
    ///
    /// ### update_session_id
    /// Identifier of the update session.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.UpdateSession`.
    ///
    /// ### file_name
    /// Name of the file to be removed.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the file doesn't exist in the library item associated with the update session.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the update session doesn't exist.
    pub fn remove(
        &self,
        update_session_id: &str,
        file_name: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/content/library/item/update-session/{updateSessionId}/file/{fileName}")
                .path(&update_session_id)
                .path(&file_name)
                .empty(),
        )
    }

    /// Validates the files in the update session with the referenced identifier and ensures all necessary files are received. 
    ///
    ///  In the case where a file is missing, this operation will return its name in the *Content.Library.Item.Updatesession.File.ValidationResult.missing_files* set. The user can add the missing files and try re-validating. For other type of errors, *Content.Library.Item.Updatesession.File.ValidationResult.invalid_files* will contain the list of invalid files.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `POST /api/content/library/item/update-session/{updateSessionId}/file?action=validate`
    ///
    /// Operation ID: `Content.Library.Item.Updatesession.File_validate`
    ///
    /// ## Parameters:
    ///
    /// ### update_session_id
    /// Identifier of the update session to validate.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.UpdateSession`.
    ///
    ///
    /// ## Returns:
    ///
    /// A validation result containing missing files or invalid files and the reason why they are invalid.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the update session is not in the *Content.Library.Item.UpdateSessionModel.State.ACTIVE* state, or if some of the files that will be uploaded by the client aren't received correctly.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no update session with the given identifier exists.
    pub fn validate(&self, update_session_id: &str) -> C::Output<crate::api::content::library::item::updatesession::file::ValidationResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item/update-session/{updateSessionId}/file?action=validate")
                .path(&update_session_id)
                .json(),
        )
    }
}

