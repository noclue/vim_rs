// Auto-generated operation options

/// Optional inputs of [`VpcConnectivityProfiles::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Specification of matching Profiles for which information should be returned.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.NamespaceManagement.Networks.Nsx.Projects.VpcConnectivityProfiles.FilterSpec* with all properties missing or `null` which means all VPC Connectivity Profiles will be returned.
    pub filter: Option<crate::api::vcenter::namespace_management::networks::nsx::projects::vpc_connectivity_profiles::FilterSpec>,
}

