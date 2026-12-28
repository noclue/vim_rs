// Auto-generated operation options

/// Optional inputs of [`Files::create_temporary`].
#[derive(Debug, Default)]
pub struct CreateTemporaryOptions {
    /// The complete path to the directory in which to create the file.
    ///
    /// Directory to use if specified, otherwise a guest-specific default will be used.
    pub parent_path: Option<String>,
}

/// Optional inputs of [`Files::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// The Vcenter.Vm.Guest.Filesystem.Files.IterationSpec schema contains properties used to break results into pages when listing files. See *POST /vcenter/vm/{vm}/guest/filesystem/files?action=list*).
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    pub iteration: Option<crate::api::vcenter::vm::guest::filesystem::files::IterationSpec>,
    /// The Vcenter.Vm.Guest.Filesystem.Files.FilterSpec schema contains information used to filter the results when listing files (see *POST /vcenter/vm/{vm}/guest/filesystem/files?action=list*).
    ///
    /// This schema was added in __vSphere API 7.0.2.0__.
    pub filter: Option<crate::api::vcenter::vm::guest::filesystem::files::FilterSpec>,
}

/// Optional inputs of [`Files::r#move`].
#[derive(Debug, Default)]
pub struct MoveOptions {
    /// If true, the destination file is overwritten.
    ///
    /// If missing or `null`, the destination file is not overwritten.
    pub overwrite: Option<bool>,
}

