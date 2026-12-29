// Auto-generated operation options

/// Optional inputs of [`ApplyImpact::get`].
#[derive(Debug, Default)]
pub struct GetOptions {
    /// The specific hosts for which an impact is to be generated.
    ///
    /// This property was added in __vSphere API 7.0.0.0__.
    ///
    /// if missing or `null` or empty impact is generated for all hosts within the cluster.
    ///
    /// When clients pass a value of this schema as a parameter, the property must contain identifiers for the resource type: `HostSystem`. When operations return a value of this schema as a response, the property will contain identifiers for the resource type: `HostSystem`.
    pub hosts: Vec<String>,
}

