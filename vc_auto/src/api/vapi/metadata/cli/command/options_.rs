// Auto-generated operation options

/// Optional inputs of [`Command::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// The dot-separated path of the namespace for which command identifiers should be returned.
    ///
    /// If missing or `null` identifiers of all commands registered with the infrastructure will be returned.
    pub path: Option<String>,
}

