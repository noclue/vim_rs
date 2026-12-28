// Auto-generated operation options

/// Optional inputs of [`Packages::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Specification of Hardware Support Packages (HSPs) to be returned
    ///
    /// If missing or `null`, the behavior is equivalent to a *Esx.Settings.HardwareSupport.Managers.Packages.FilterSpec* with all properties missing or `null`, which means all HSPs match the filter.
    pub filter: Option<crate::api::esx::settings::hardware_support::managers::packages::FilterSpec>,
}

