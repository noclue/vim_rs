// Auto-generated operation options

/// Optional inputs of [`Roles::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Return only roles matching the specified filters.
    ///
    /// If missing or `null` return all roles.
    pub filter: Option<crate::api::vcenter::authorization::roles::FilterSpec>,
    /// Names of the roles.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` all roles match.
    pub names: Vec<String>,
    /// The *Vcenter.Authorization.Privileges* part of the role.
    ///
    /// This property was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null` all roles match.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `com.vmware.vcenter.authorization.Privilege`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `com.vmware.vcenter.authorization.Privilege`.
    pub privileges: Vec<String>,
    /// allows to iterate over the set of roles.
    ///
    /// if missing or `null`, only the first roles that fit in a size defined by the service will be returned.
    pub iterate: Option<crate::api::vcenter::authorization::roles::IterationSpec>,
}

