// Auto-generated operation options

/// Optional inputs of [`SubscribedLibrary::create`].
#[derive(Debug, Default)]
pub struct CreateOptions {
    ///  Unique token generated on the client for each creation request. The token should be a universally unique identifier (UUID), for example: `b8a2a2e3-2314-43cd-a871-6ede0f429751`. This token can be used to guarantee idempotent creation.
    ///
    /// If not specified creation is not idempotent.
    pub client_token: Option<String>,
}

