// Auto-generated operation options

/// Optional inputs of [`Configuration::get`].
#[derive(Debug, Default)]
pub struct GetOptions {
    /// Identifier of the commit to get.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    pub commit: Option<String>,
    /// Possible values:
    ///   - `HOST_ORIENTED`: The host-specific portions of the document are stored in the "host-specific" object at the top-level with entries for each host, organized by the host's BIOS UUID.
    ///   - `PROFILE_ORIENTED`: The host-specific portions of the document are distributed through the "profile" object hierarchy. Each property that is host-specific will be an object with entries for each host where the property is defined. The hosts in the object are organized by BIOS UUID.
    ///
    ///
    /// For more information see: *Esx.Settings.Clusters.Configuration.DocumentStructure*.
    pub doc_structure: Option<crate::api::esx::settings::clusters::configuration::DocumentStructure>,
}

