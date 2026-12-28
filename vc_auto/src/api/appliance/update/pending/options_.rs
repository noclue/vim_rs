// Auto-generated operation options

/// Optional inputs of [`Pending::get`].
#[derive(Debug, Default)]
pub struct GetOptions {
    /// Name of the upgradeable component
    ///
    /// This parameter was added in __vSphere API 8.0.0.1__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    pub component: Option<String>,
}

/// Optional inputs of [`Pending::install`].
#[derive(Debug, Default)]
pub struct InstallOptions {
    /// Name of the upgradeable component
    ///
    /// This parameter was added in __vSphere API 8.0.0.1__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    pub component: Option<String>,
}

/// Optional inputs of [`Pending::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// specific URL to check at
    ///
    /// If missing or `null` then URL is taken from the policy settings
    pub url: Option<String>,
    /// checks and lists if there are eligible major version upgrades available. Possible values are true and false
    ///
    /// when set to true it allows listing of across version upgrade When not specified lists only minor updates available
    pub enable_list_major_upgrade_versions: Option<bool>,
}

/// Optional inputs of [`Pending::precheck`].
#[derive(Debug, Default)]
pub struct PrecheckOptions {
    /// Name of the upgradeable component
    ///
    /// This parameter was added in __vSphere API 8.0.0.1__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    pub component: Option<String>,
}

/// Optional inputs of [`Pending::stage`].
#[derive(Debug, Default)]
pub struct StageOptions {
    /// Name of the upgradeable component
    ///
    /// This parameter was added in __vSphere API 8.0.0.1__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    pub component: Option<String>,
}

/// Optional inputs of [`Pending::stage_and_install`].
#[derive(Debug, Default)]
pub struct StageAndInstallOptions {
    /// upgradeable component to be staged and installed
    ///
    /// This parameter was added in __vSphere API 8.0.0.1__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    pub component: Option<String>,
}

/// Optional inputs of [`Pending::validate`].
#[derive(Debug, Default)]
pub struct ValidateOptions {
    /// Name of the upgradeable component
    ///
    /// This parameter was added in __vSphere API 8.0.0.1__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    pub component: Option<String>,
}

