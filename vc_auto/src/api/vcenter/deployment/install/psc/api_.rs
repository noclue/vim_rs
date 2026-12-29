// Auto-generated API structs

/// The Vcenter.Deployment.Install.Psc.Replicated resource provides operations to check if the configuring vCenter Server can be replicated to the remote PSC.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Replicated<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Replicated<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Checks whether the provided remote PSC is reachable and can be replicated.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment/install/psc/replicated?action=check`
    ///
    /// Operation ID: `Vcenter.Deployment.Install.Psc.Replicated_check`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Information to configure a replicated PSC.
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
    /// if external PSC credentials are not valid when configuring PSC to replicate with an external existing PSC.
    pub fn check(
        &self,
        body: &crate::api::vcenter::deployment::ReplicatedPscSpec,
    ) -> C::Output<crate::api::vcenter::deployment::CheckInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/install/psc/replicated?action=check")
                .body(&body)
                .json(),
        )
    }
}

/// The Vcenter.Deployment.Install.Psc.Standalone resource provides operations to check if the values provided for the standalone PSC satisfies the requirements.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Standalone<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Standalone<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Checks that the information to configure a non-replicated PSC satisfies the requirements.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment/install/psc/standalone?action=check`
    ///
    /// Operation ID: `Vcenter.Deployment.Install.Psc.Standalone_check`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Information to configure a non-replicated PSC.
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
    pub fn check(
        &self,
        body: &crate::api::vcenter::deployment::StandalonePscSpec,
    ) -> C::Output<crate::api::vcenter::deployment::CheckInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/install/psc/standalone?action=check")
                .body(&body)
                .json(),
        )
    }
}

