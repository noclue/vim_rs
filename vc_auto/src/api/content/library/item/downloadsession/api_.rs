// Auto-generated API structs

/// The Content.Library.Item.Downloadsession.File resource provides operations for accessing files within a download session. 
///
///  After a download session is created against a library item, the Content.Library.Item.Downloadsession.File resource can be used to retrieve all downloadable content within the library item. Since the content may not be available immediately in a downloadable form on the server side, the client will have to prepare the file and wait for the file status to become *Content.Library.Item.Downloadsession.File.PrepareStatus.PREPARED*. 
///
///  See *Content.Library.Item.DownloadSession*.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct File<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> File<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves file download information for a specific file.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/content/library/item/download-session/{downloadSessionId}/file?file_name`
    ///
    /// Operation ID: `Content.Library.Item.Downloadsession.File_get`
    ///
    /// ## Parameters:
    ///
    /// ### download_session_id
    /// Identifier of the download session.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.DownloadSession`.
    ///
    /// ### file_name
    /// Name of the file requested.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Content.Library.Item.Downloadsession.File.Info* instance containing the status of the file and its download link if available.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if there is no file with the specified fileName.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the download session associated with downloadSessionId does not exist.
    pub fn get(
        &self,
        download_session_id: &str,
        file_name: &str,
    ) -> C::Output<crate::api::content::library::item::downloadsession::file::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/download-session/{downloadSessionId}/file")
                .path(&download_session_id)
                .query("file_name", &file_name)
                .json(),
        )
    }

    /// Lists the information of all the files in the library item associated with the download session.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/content/library/item/download-session/{downloadSessionId}/file`
    ///
    /// Operation ID: `Content.Library.Item.Downloadsession.File_list`
    ///
    /// ## Parameters:
    ///
    /// ### download_session_id
    /// Identifier of the download session.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.DownloadSession`.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of *Content.Library.Item.Downloadsession.File.Info* instances.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the download session associated with downloadSessionId doesn't exist.
    pub fn list(&self, download_session_id: &str) -> C::Output<Vec<crate::api::content::library::item::downloadsession::file::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/item/download-session/{downloadSessionId}/file")
                .path(&download_session_id)
                .json(),
        )
    }

    /// Requests a file to be prepared for download.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `POST /api/content/library/item/download-session/{downloadSessionId}/file?action=prepare`
    ///
    /// Operation ID: `Content.Library.Item.Downloadsession.File_prepare`
    ///
    /// ## Parameters:
    ///
    /// ### download_session_id
    /// Identifier of the download session.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.item.DownloadSession`.
    ///
    /// ### file_name
    /// Name of the file requested for download.
    ///
    ///
    /// ## Returns:
    ///
    /// File information containing the status of the request and the download link to the file.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if there is no file with the specified fileName.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the the download session wasn't created with the ContentLibrary.ReadStorage privilege and the caller requested a *Content.Library.Item.Downloadsession.File.EndpointType.DIRECT* endpoint type.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the download session does not exist.
    pub fn prepare(
        &self,
        download_session_id: &str,
        file_name: &str,
        options: &crate::api::content::library::item::downloadsession::file::PrepareOptions,
    ) -> C::Output<crate::api::content::library::item::downloadsession::file::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/item/download-session/{downloadSessionId}/file?action=prepare")
                .path(&download_session_id)
                .field("file_name", &file_name)
                .field("endpoint_type", &options.endpoint_type)
                .json(),
        )
    }
}

