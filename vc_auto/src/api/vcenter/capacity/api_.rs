// Auto-generated API structs

/// The Vcenter.Capacity.Usage resource provides operations to validate if certain configurations of a vCenter Server have exceeded the prescribed maximums.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Usage<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Usage<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Extracts the current vCenter configuration usage and provides information if the current configuration is compliant with the configuration recommendation.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// `GET /api/vcenter/capacity/usage`
    ///
    /// Operation ID: `Vcenter.Capacity.Usage_get`
    ///
    /// ## Returns:
    ///
    /// Information about the current configuration usage and its compliance with the configuration recommendation by Broadcom.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn get(&self) -> C::Output<crate::api::vcenter::capacity::usage::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/capacity/usage")
                .json(),
        )
    }
}

