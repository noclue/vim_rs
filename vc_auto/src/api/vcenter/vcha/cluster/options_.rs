// Auto-generated operation options

/// Optional inputs of [`Cluster::get`].
#[derive(Debug, Default)]
pub struct GetOptions {
    /// The Vcenter.Vcha.CredentialsSpec schema contains information to connect to the vCenter server managing the VCHA nodes.
    ///
    /// This schema was added in __vSphere API 6.7.1__.
    pub vc_spec: Option<crate::api::vcenter::vcha::CredentialsSpec>,
    /// If true, then return only the information that does not require connecting to the Active vCenter Server.  
    ///  If false or unset, then return all the information.
    ///
    /// If missing or `null`, then return all the information.
    pub partial: Option<bool>,
}

