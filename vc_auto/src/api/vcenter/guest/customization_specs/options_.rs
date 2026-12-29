// Auto-generated operation options

/// Optional inputs of [`CustomizationSpecs::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Specification of matching guest customization specifications for which information should be returned.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.Guest.CustomizationSpecs.FilterSpec* with all properties missing or `null` which means all guest customization specifications match the filter.
    pub filter: Option<crate::api::vcenter::guest::customization_specs::FilterSpec>,
    /// Names that guest customization specifications must have to match the filter (see *Vcenter.Guest.CustomizationSpecs.Summary.name*).
    ///
    /// This property was added in __vSphere API 6.7.1__.
    ///
    /// If missing or `null` or empty, guest customization specifications with any name match the filter.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.guest.CustomizationSpec`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.guest.CustomizationSpec`.
    pub names: Vec<String>,
}

