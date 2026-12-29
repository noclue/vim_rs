// Auto-generated operation options

/// Optional inputs of [`Tls::renew`].
#[derive(Debug, Default)]
pub struct RenewOptions {
    /// The duration (in days) of the new TLS certificate. The duration should be less than or equal to 730 days.
    ///
    /// If missing or `null`, the duration will be 730 days (two years).
    pub duration: Option<i64>,
}

