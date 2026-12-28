// Auto-generated API structs

/// The Vcenter.SystemConfig.DeploymentType resource provides operations to get/set the type of the appliance.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct DeploymentType<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> DeploymentType<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get the type of the vCenter appliance.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/system-config/deployment-type`
    ///
    /// Operation ID: `Vcenter.SystemConfig.DeploymentType_get`
    ///
    /// ## Returns:
    ///
    /// The type of the vCenter appliance.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if appliance is not in CONFIGURED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    pub fn get(&self) -> C::Output<crate::api::vcenter::system_config::deployment_type::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/system-config/deployment-type")
                .json(),
        )
    }

    /// Reconfigure the type of the vCenter appliance.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PUT /api/vcenter/system-config/deployment-type`
    ///
    /// Operation ID: `Vcenter.SystemConfig.DeploymentType_reconfigure`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// ReconfigureSpec to set the appliance type.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Unsupported*** if the appliance is in CONFIGURED state and if not changing the type from VCSA_EMBEDDED to VCSA_EXTERNAL.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if passed arguments are invalid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the appliance is not in INITIALIZED or CONFIGURED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// if external PSC credentials are not valid.
    pub fn reconfigure(
        &self,
        body: &crate::api::vcenter::system_config::deployment_type::ReconfigureSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/system-config/deployment-type")
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.SystemConfig.PscRegistration resource provides operations to get and set the PSC_EXTERNAL appliance a VCSA_EXTERNAL appliance is registered with.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct PscRegistration<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> PscRegistration<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get information of the PSC that this appliance is registered with.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/system-config/psc-registration`
    ///
    /// Operation ID: `Vcenter.SystemConfig.PscRegistration_get`
    ///
    /// ## Returns:
    ///
    /// Info structure containing information about the external PSC node this appliance is registered with.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the appliance is in NOT_INITIALIZED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    pub fn get(&self) -> C::Output<crate::api::vcenter::system_config::psc_registration::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/system-config/psc-registration")
                .json(),
        )
    }

    /// Repoint this vCenter Server appliance to a different external PSC.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/system-config/psc-registration?action=repoint`
    ///
    /// Operation ID: `Vcenter.SystemConfig.PscRegistration_repoint`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// RemotePscSpec structure containing information about the external PSC node to repoint this vCenter Server appliance to.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// - if the passed external PSC is not a replicating with the current PSC this appliance is registered with.
    /// - if passed arguments are invalid.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the current appliance is not of the type VCSA_EXTERNAL.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the appliance is NOT in CONFIGURED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// if the passed external PSC credentials is invalid.
    pub fn repoint(
        &self,
        body: &crate::api::vcenter::deployment::RemotePscSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/system-config/psc-registration?action=repoint")
                .body(&body)
                .empty(),
        )
    }
}

