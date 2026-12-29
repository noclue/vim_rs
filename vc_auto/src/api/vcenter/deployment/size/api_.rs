// Auto-generated API structs

/// The Vcenter.Deployment.Size.Status resource provides the operations to query the status of resize operations performed on size.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Status<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Status<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gets the current status of a deployment resize operation. If there is no ongoing resize operation it returns the last completed resize operation's status.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// `GET /api/vcenter/deployment/size/status`
    ///
    /// Operation ID: `Vcenter.Deployment.Size.Status_get`
    ///
    /// ## Returns:
    ///
    /// returns a schema *Vcenter.Deployment.Size.Status.Info* containing the details about resize operation
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is any other error raised as part of this call.
    pub fn get(&self) -> C::Output<crate::api::vcenter::deployment::size::status::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/deployment/size/status")
                .json(),
        )
    }
}

