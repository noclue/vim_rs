// Auto-generated API structs

/// The Vcenter.Deployment.Install.RemotePsc resource provides operations to check if the deployed vCenter Server can register with the remote PSC.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct RemotePsc<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> RemotePsc<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Checks whether the remote PSC is reachable and the deployed vCenter Server can be registered with the remote PSC.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment/install/remote-psc?action=check`
    ///
    /// Operation ID: `Vcenter.Deployment.Install.RemotePsc_check`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Information to connect to the remote PSC.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the success or failure of the checks that were performed.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if passed arguments are invalid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the appliance is not in INITIALIZED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// if external PSC credentials are not valid when configuring a VCSA_EXTERNAL appliance.
    pub fn check(
        &self,
        body: &crate::api::vcenter::deployment::RemotePscSpec,
    ) -> C::Output<crate::api::vcenter::deployment::CheckInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/install/remote-psc?action=check")
                .body(&body)
                .json(),
        )
    }
}

