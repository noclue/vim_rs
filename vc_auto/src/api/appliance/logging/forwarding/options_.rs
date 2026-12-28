// Auto-generated operation options

/// Optional inputs of [`Forwarding::test`].
#[derive(Debug, Default)]
pub struct TestOptions {
    /// Flag specifying whether a default test message should be sent to the configured logging servers.
    ///
    /// If missing or `null`, no test message will be sent to the configured remote logging servers.
    pub send_test_message: Option<bool>,
}

