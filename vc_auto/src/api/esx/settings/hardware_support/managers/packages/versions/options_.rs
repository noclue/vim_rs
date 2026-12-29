// Auto-generated operation options

/// Optional inputs of [`Versions::get`].
#[derive(Debug, Default)]
pub struct GetOptions {
    /// Specification of detailed information to be returned
    ///
    /// If missing or `null`, the behavior is equivalent to a *Esx.Settings.HardwareSupport.Managers.Packages.Versions.FilterSpec* with all properties missing or `null`, which means all releases supported are returned but no component information for any particular release is included.
    pub filter: Option<crate::api::esx::settings::hardware_support::managers::packages::versions::FilterSpec>,
}

