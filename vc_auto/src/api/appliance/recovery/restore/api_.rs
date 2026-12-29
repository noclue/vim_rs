// Auto-generated API structs

/// Appliance.Recovery.Restore.Job resource provides operations Performs restore operations
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Job<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Job<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Cancel the restore job
    ///
    /// `POST /api/appliance/recovery/restore/job?action=cancel`
    ///
    /// Operation ID: `Appliance.Recovery.Restore.Job_cancel`
    ///
    /// ## Returns:
    ///
    /// RestoreJobStatus Structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn cancel(&self) -> C::Output<crate::api::appliance::recovery::restore::job::ReturnResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/recovery/restore/job?action=cancel")
                .json(),
        )
    }

    /// Initiate restore. If parts field is set in RestoreRequest, only specified parts will be restored instead of entire VCSA.
    ///
    /// `POST /api/appliance/recovery/restore/job`
    ///
    /// Operation ID: `Appliance.Recovery.Restore.Job_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// RestoreRequest Structure
    ///
    ///
    /// ## Returns:
    ///
    /// RestoreJobStatus Structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if RestoreRequest includes a part that isn't marked as standalone
    ///
    /// ***Vapi.Std.Errors.FeatureInUse*** A backup or restore is already in progress
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** Restore is allowed only after deployment and before firstboot
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if RestoreRequest includes a part that isn't in the backup
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn create(
        &self,
        body: &crate::api::appliance::recovery::restore::job::RestoreRequest,
    ) -> C::Output<crate::api::appliance::recovery::restore::job::RestoreJobStatus> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/recovery/restore/job")
                .body(&body)
                .json(),
        )
    }

    /// See restore job progress/result.
    ///
    /// `GET /api/appliance/recovery/restore/job`
    ///
    /// Operation ID: `Appliance.Recovery.Restore.Job_get`
    ///
    /// ## Returns:
    ///
    /// RestoreJobStatus Structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::recovery::restore::job::RestoreJobStatus> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/recovery/restore/job")
                .json(),
        )
    }
}

