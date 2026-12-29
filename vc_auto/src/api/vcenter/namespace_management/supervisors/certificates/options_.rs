// Auto-generated operation options

/// Optional inputs of [`Certificates::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// parameters on which to filter response contents.
    ///
    /// If missing or `null`,   leaf certificates and certificate chains of all Supervisor endpoints will be returned. 
    pub filter: Option<crate::api::vcenter::namespace_management::supervisors::certificates::FilterSpec>,
}

