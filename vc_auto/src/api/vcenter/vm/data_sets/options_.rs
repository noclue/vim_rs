// Auto-generated operation options

/// Optional inputs of [`DataSets::delete`].
#[derive(Debug, Default)]
pub struct DeleteOptions {
    /// If true, delete the data set even if it is not empty.
    ///
    /// If missing or `null` a *Vapi.Std.Errors.ResourceInUse* error will be reported if the data set is not empty. This is the equivalent of passing the value false.
    pub force: Option<bool>,
}

