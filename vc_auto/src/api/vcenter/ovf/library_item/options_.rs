// Auto-generated operation options

/// Optional inputs of [`LibraryItem::create`].
#[derive(Debug, Default)]
pub struct CreateOptions {
    ///  Client-generated token used to retry a request if the client fails to get a response from the server. If the original request succeeded, the result of that request will be returned, otherwise the operation will be retried.
    ///
    /// If missing or `null`, the server will create a token.
    pub client_token: Option<String>,
}

/// Optional inputs of [`LibraryItem::deploy`].
#[derive(Debug, Default)]
pub struct DeployOptions {
    ///  Client-generated token used to retry a request if the client fails to get a response from the server. If the original request succeeded, the result of that request will be returned, otherwise the operation will be retried.
    ///
    /// If missing or `null`, the server will create a token.
    pub client_token: Option<String>,
}

