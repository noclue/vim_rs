// Auto-generated operation options

/// Optional inputs of [`AuditRecords::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// used to filter the audit records.
    ///
    /// If missing or `null` returns all available audit records associated with cluster
    pub filters: Option<crate::api::esx::settings::clusters::configuration::audit_records::FilterSpec>,
    /// List of audit records that match the given operations An operation in operations can be any of 
    ///    - Import
    ///    - Export
    ///    - Remediate
    ///    - Checkcompliance
    ///    - Precheck
    ///    - Transition-Enable
    ///    - Draft-List
    ///    - Draft-Create
    ///    - Draft-ImportFromHost
    ///    - Draft-Get
    ///    - Draft-ExportConfig
    ///    - Draft-Update
    ///    - Draft-ShowChanges
    ///    - Draft-CheckCompliance
    ///    - Draft-Precheck
    ///    - Draft-Delete
    ///    - Draft-Apply
    ///    - Draft-GetSchema
    ///
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// If missing or `null` or empty, records with any operation match the filter.
    pub operations: Vec<String>,
    /// List of audit records that match the given users
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    ///
    /// If missing or `null` or empty, records with any users match the filter.
    pub usernames: Vec<String>,
    /// List of audit records that match the given start time i.e. occurred after the DateTime start.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    pub start: Option<String>,
    /// List of audit records that match the given end time i.e. occurred before the DateTime end.
    ///
    /// This property was added in __vSphere API 8.0.2.0__.
    pub end: Option<String>,
}

