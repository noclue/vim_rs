// Auto-generated operation options

/// Optional inputs of [`File::prepare`].
#[derive(Debug, Default)]
pub struct PrepareOptions {
    ///  Endpoint type request, one of EndpointType. This will determine the type of the *Content.Library.Item.Downloadsession.File.Info.download_endpoint* that is generated when the file is prepared. The *Content.Library.Item.Downloadsession.File.EndpointType.DIRECT* is only available to users who have the ContentLibrary.ReadStorage privilege.
    ///
    /// Possible values:
    ///   - `HTTPS`: An https download endpoint.
    ///   - `DIRECT`: A direct download endpoint indicating the location of the file on storage. The caller is responsible for retrieving the file from the storage location directly.
    ///
    ///
    /// For more information see: *Content.Library.Item.Downloadsession.File.EndpointType*.
    ///
    /// If not specified the default is *Content.Library.Item.Downloadsession.File.EndpointType.HTTPS*.
    pub endpoint_type: Option<crate::api::content::library::item::downloadsession::file::EndpointType>,
}

