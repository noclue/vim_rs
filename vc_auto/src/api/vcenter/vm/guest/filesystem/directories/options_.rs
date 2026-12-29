// Auto-generated operation options

/// Optional inputs of [`Directories::create`].
#[derive(Debug, Default)]
pub struct CreateOptions {
    /// Whether any parent directories should be created. If any failure occurs, some parent directories could be left behind.
    ///
    /// If missing or `null` parent directories are not created.
    pub create_parents: Option<bool>,
}

/// Optional inputs of [`Directories::create_temporary`].
#[derive(Debug, Default)]
pub struct CreateTemporaryOptions {
    /// The complete path to the directory in which to create the new directory.
    ///
    /// Directory If missing or `null` a guest-specific default will be used.
    pub parent_path: Option<String>,
}

/// Optional inputs of [`Directories::delete`].
#[derive(Debug, Default)]
pub struct DeleteOptions {
    /// If true, all files and subdirectories are also deleted. If false, the directory must be empty for the operation to succeed.
    ///
    /// If missing or `null`, any directory content is not deleted.
    pub recursive: Option<bool>,
}

