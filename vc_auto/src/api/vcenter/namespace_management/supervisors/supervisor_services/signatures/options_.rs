// Auto-generated operation options

/// Optional inputs of [`Signatures::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Specification of filtering criteria used to match Supervisor Services for which signature information should be returned.
    ///
    /// If missing or `null`, the operation returns Signatures across all Supervisors that the user has the `System.Read` privilege.
    pub filter: Option<crate::api::vcenter::namespace_management::supervisors::supervisor_services::signatures::FilterSpec>,
}

