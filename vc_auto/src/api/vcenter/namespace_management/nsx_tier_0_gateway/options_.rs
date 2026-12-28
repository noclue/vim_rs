// Auto-generated operation options

/// Optional inputs of [`NsxTier0Gateway::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Additional specification of matching NSXTier0Gateway for which information should be returned.
    ///
    /// This parameter was added in __vSphere API 9.0.0.0__.
    ///
    /// If missing or `null`, the behavior is equivalent to a *Vcenter.NamespaceManagement.NSXTier0Gateway.FilterSpec* with all properties missing or `null` which means Tier0-VRF gateways won't be returned.
    pub filter: Option<crate::api::vcenter::namespace_management::nsx_tier_0_gateway::FilterSpec>,
}

