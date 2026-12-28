// Auto-generated operation options

/// Optional inputs of [`Components::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// The specification of matching components.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Esx.Settings.DepotContent.Components.FilterSpec* with all properties missing or `null`, which means ALL components match the filter.
    pub filter: Option<crate::api::esx::settings::depot_content::components::FilterSpec>,
    /// Vendors that a component must have to match the filter.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null` or empty, components with any vendor name match the filter.
    pub vendors: Vec<String>,
    /// Names that a component must have to match the filter.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null` or empty, components with any name will match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.esx.settings.component`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.esx.settings.component`.
    pub names: Vec<String>,
    /// Versions that a component must have to match the filter.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null` or empty, components with any version will match the filter.
    pub versions: Vec<String>,
    /// Component bundle types that a component must have to match the filter.
    ///
    /// Possible values:
    ///   - `INDEPENDENT`: Components not bundled in base-images or add-ons
    ///   - `BASE_IMAGE`: Components bundled in base-images
    ///   - `ADD_ON`: Components bundled in add-ons
    ///
    ///
    /// For more information see: *Esx.Settings.DepotContent.Components.ComponentBundleType*.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// If missing or `null` or empty, all components will match the filter.
    pub bundle_types: Vec<crate::api::esx::settings::depot_content::components::ComponentBundleType>,
}

