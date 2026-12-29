// Auto-generated operation options

/// Optional inputs of [`SigningCertificate::refresh`].
#[derive(Debug, Default)]
pub struct RefreshOptions {
    /// Will force refresh in environments that would otherwise prevent refresh from occurring, such as a mixed-version environment. Force refresh may leave systems in the local vCenter domain in a non-functional state until they are restarted.
    ///
    /// If missing or `null`, then refresh will not be forced.
    pub force: Option<bool>,
}

