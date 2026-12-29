// Auto-generated operation options

/// Optional inputs of [`PrivilegeChecks::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Contains optional settings for pagination of the result.
    ///
    /// if unset, the oldest privilege checks recorded are returned, paged by the default page size. 
    ///
    ///  The default page size can be changed from config.vpxd.privilegeChecks.pageSize advanced option.
    pub iteration: Option<crate::api::vcenter::authorization::privilege_checks::IterationSpec>,
    /// The Vcenter.Authorization.PrivilegeChecks.FilterSpec schema contains properties based on which privilege checks can be filtered. Any privilege check matching at least one of the conditions is returned.
    ///
    /// This schema was added in __vSphere API 8.0.0.0__.
    pub filter: Option<crate::api::vcenter::authorization::privilege_checks::FilterSpec>,
}

