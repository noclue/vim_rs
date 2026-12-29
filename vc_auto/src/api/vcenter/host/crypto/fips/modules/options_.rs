// Auto-generated operation options

/// Optional inputs of [`Modules::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// MoId of the hosts whose modules shall be included in the result; Up to 100 hosts can be specified.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null` or empty, all hosts shall be included in the result.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub hosts: Vec<String>,
    /// Name of modules which shall be included in the result. Up to 10 names can be specified.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null` or empty, modules won't be filtered by name.
    pub names: Vec<String>,
    /// Version of modules which shall be included in the result. Up to 10 versions can be specified.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    ///
    /// If missing or `null` or empty, modules won't be filtered by version.
    pub versions: Vec<String>,
    /// optional specification for pagination of results.
    ///
    /// if missing or `null` or empty, the first page will be returned.
    pub iterate: Option<crate::api::vcenter::host::crypto::fips::modules::IterationSpec>,
}

