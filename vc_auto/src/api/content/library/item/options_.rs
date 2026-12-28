// Auto-generated operation options

/// Optional inputs of [`Item::copy`].
#[derive(Debug, Default)]
pub struct CopyOptions {
    ///  A unique token generated on the client for each copy request. The token should be a universally unique identifier (UUID), for example: `b8a2a2e3-2314-43cd-a871-6ede0f429751`. This token can be used to guarantee idempotent copy.
    ///
    /// If not specified copy is not idempotent.
    pub client_token: Option<String>,
}

/// Optional inputs of [`Item::create`].
#[derive(Debug, Default)]
pub struct CreateOptions {
    ///  A unique token generated on the client for each creation request. The token should be a universally unique identifier (UUID), for example: `b8a2a2e3-2314-43cd-a871-6ede0f429751`. This token can be used to guarantee idempotent creation.
    ///
    /// If not specified creation is not idempotent.
    pub client_token: Option<String>,
}

/// Optional inputs of [`Item::publish`].
#[derive(Debug, Default)]
pub struct PublishOptions {
    /// The list of subscriptions to publish this library item to.
    pub subscriptions: Option<Vec<crate::api::content::library::item::DestinationSpec>>,
}

