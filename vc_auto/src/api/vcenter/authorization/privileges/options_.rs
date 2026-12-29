// Auto-generated operation options

/// Optional inputs of [`Privileges::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Return only privileges matching the specified filters.
    ///
    /// If missing or `null` return all privileges.
    pub filter: Option<crate::api::vcenter::authorization::privileges::FilterSpec>,
    /// Names of the privileges. The name of a privilege matches completely with its ID.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` all privileges match.
    pub names: Vec<String>,
    /// The versions of the privileges.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` all privileges match.
    pub versions: Vec<i64>,
    /// allows to iterate over the set of privileges.
    ///
    /// if missing or `null`, only the first privileges that fit in a size defined by the service will be returned.
    pub iterate: Option<crate::api::vcenter::authorization::privileges::IterationSpec>,
}

