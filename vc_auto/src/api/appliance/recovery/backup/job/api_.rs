// Auto-generated API structs

/// The Appliance.Recovery.Backup.Job.Details resource provides operations to get the details about backup jobs.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Details<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Details<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns detailed information about the current and historical backup jobs.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/recovery/backup/job/details`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.Job.Details_list`
    ///
    /// ## Returns:
    ///
    /// Map of backup job identifier to Info Structure.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.appliance.recovery.backup.job`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn list(&self, options: &crate::api::appliance::recovery::backup::job::details::ListOptions) -> C::Output<::std::collections::BTreeMap<String, crate::api::appliance::recovery::backup::job::details::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/recovery/backup/job/details")
                .query("jobs", &options.jobs)
                .json(),
        )
    }
}

