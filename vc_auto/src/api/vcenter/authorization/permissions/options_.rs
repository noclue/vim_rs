// Auto-generated operation options

/// Optional inputs of [`Permissions::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// The Vcenter.Authorization.Permissions.FilterSpec schema contains properties based on which authorization permissions can be filtered. Any permission matching all of the conditions is returned.
    ///
    /// This schema was added in __vSphere API 9.0.0.0__.
    pub filter: Option<crate::api::vcenter::authorization::permissions::FilterSpec>,
    /// The Vcenter.Authorization.Permissions.IterationSpec schema contains properties used to break results into pages when listing permissions, see *POST /vcenter/authorization/permissions?action=list*).
    ///
    /// This schema was added in __vSphere API 9.0.0.0__.
    pub iterate: Option<crate::api::vcenter::authorization::permissions::IterationSpec>,
}

