// Auto-generated operation options

/// Optional inputs of [`AddOns::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// The specification of matching OEM add-ons.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Esx.Settings.DepotContent.AddOns.FilterSpec* with all properties missing or `null`, which means all OEM add-ons match the filter.
    pub filter: Option<crate::api::esx::settings::depot_content::add_ons::FilterSpec>,
    /// Vendors that an add-on must have to match the filter.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null` or empty, add-ons from any vendor will match the filter.
    pub vendors: Vec<String>,
    /// Names that an add-on must have to match the filter.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null` or empty, add-ons with any name will match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.esx.settings.add_on`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.esx.settings.add_on`.
    pub names: Vec<String>,
    /// Versions that an add-on must have to match the filter.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null` or empty, add-ons with any version will match the filter.
    pub versions: Vec<String>,
}

