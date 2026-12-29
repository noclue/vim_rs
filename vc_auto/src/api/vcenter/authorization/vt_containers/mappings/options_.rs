// Auto-generated operation options

/// Optional inputs of [`Mappings::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// A set of vTContainers.
    ///
    /// This property was added in __vSphere API 8.0.3.0__.
    ///
    /// If missing or `null` or empty, the result will not be filtered by vTContainer instance.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.authorization.VtContainer`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.authorization.VtContainer`.
    pub vtcontainers: Vec<String>,
    /// A set of object resource types.
    ///
    /// This property was added in __vSphere API 8.0.3.0__.
    ///
    /// If missing or `null` or empty, the result will not be filtered by object resource type.
    pub types: Vec<String>,
    /// The specification of a page to be retrieved.
    ///
    /// if missing or `null` the first set of items will be returned.
    pub iterate: Option<crate::api::vcenter::authorization::vt_containers::mappings::IterationSpec>,
}

