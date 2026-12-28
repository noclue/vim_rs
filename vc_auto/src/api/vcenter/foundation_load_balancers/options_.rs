// Auto-generated operation options

/// Optional inputs of [`FoundationLoadBalancers::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// specification of matching load balancers for which information should be returned.
    ///
    /// if missing or `null`, all load balancers match the filter.
    pub filter: Option<crate::api::vcenter::foundation_load_balancers::FilterSpec>,
}

