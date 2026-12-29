// Auto-generated API structs

/// The Appliance.Recovery.Reconciliation.Job resource provides operations to create and get the status of reconciliation job.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Job<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Job<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Initiate reconciliation.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/recovery/reconciliation/job`
    ///
    /// Operation ID: `Appliance.Recovery.Reconciliation.Job_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// CreateSpec Structure
    ///
    ///
    /// ## Returns:
    ///
    /// Info Structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.FeatureInUse*** A backup or restore is already in progress.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** Reconciliation is allowed only after restore has finished successfully.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn create(
        &self,
        body: &crate::api::appliance::recovery::reconciliation::job::CreateSpec,
    ) -> C::Output<crate::api::appliance::recovery::reconciliation::job::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/recovery/reconciliation/job")
                .body(&body)
                .json(),
        )
    }

    /// Get reconciliation job progress/result.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/recovery/reconciliation/job`
    ///
    /// Operation ID: `Appliance.Recovery.Reconciliation.Job_get`
    ///
    /// ## Returns:
    ///
    /// Info Structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no running reconciliation job.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn get(&self) -> C::Output<crate::api::appliance::recovery::reconciliation::job::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/recovery/reconciliation/job")
                .json(),
        )
    }
}

