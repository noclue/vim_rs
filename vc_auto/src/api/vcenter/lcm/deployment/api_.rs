// Auto-generated API structs

/// The Vcenter.Lcm.Deployment.MigrationUpgrade resource provides operations to configure and execute the migration upgrade of this vCenter Service appliance to a new version. 
///
///  The vCenter upgrade should be run directly via the endpoints of the upgrade service - "/lcm/api" and "/lcm/rest". It is not recommended to use the "/api" endpoint exposed by the vCenter's vAPI endpoint service. The "/lcm/api" and "/lcm/rest" endpoints work correctly on any supported source version allowing monitoring and controlling the upgrade even during the upgrade's switchover. In contrast, the "/api" endpoint does not work during the upgrade's switchover and on some of the older supported source vCenter versions.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct MigrationUpgrade<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> MigrationUpgrade<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Executes the migration based upgrade by applying the upgrade configuration(*Vcenter.Lcm.Deployment.MigrationUpgrade.InitSpec*) set via the *PUT /vcenter/lcm/deployment/migration-upgrade*. The apply can be called multiple times while the upgrade is ongoing. In that case, the apply will try to override the old spec with the newly given parameters and will fail with *Vapi.Std.Errors.InvalidArgument* if that is not possible. The upgrade process executes several operations to reach the desired state of upgraded vCenter. 
    ///    1.  The upgrade process runs prechecks to ensure that the source vCenter health and the information provide will allow successful upgrade. 
    ///    2.  The upgrade process deploys the new vCenter and configures it to be part of the upgrade. The services of the source vCenter are operational at that time and there is no disruption to the operations. 
    ///    3.  The upgrade process configures the source vCenter and replicates its data to the new vCenter, without stopping the source vCenter or preventing its use. The services of the source vCenter are operational at that time and there is no disruption to the operations. 
    ///    4.  The upgrade process executes the switchover which stops the service on the source vCenter, transfers the identity (network, certificates and passwords) to the new vCenter and starts the services on the new vCenter. This is the only phase of the upgrade which causes downtime to the vCenter operations. 
    ///    5.  The upgrade process checks that the new vCenter is healthy before continuing forward. 
    ///    6.  Finally the upgrade process performs any requested post-upgrade actions. The services of the source vCenter are operational at that time and there is no disruption to the operations. 
    ///
    ///
    ///  The *Vcenter.Lcm.Deployment.MigrationUpgrade.ApplySpec* allows the upgrade execution to be configured to stop before the switchover operation or to start the switchover phase of the upgrade at a specific time. The apply will verify the *Vcenter.Lcm.Deployment.MigrationUpgrade.InitSpec* provided and if it is unset or incorrect the operation will fail. The *Vcenter.Lcm.Deployment.MigrationUpgrade.InitSpec* can be validated before that using the *POST /vcenter/lcm/deployment/migration-upgrade?action=check*. 
    ///
    ///  The upgrade progress can be monitored via *GET /vcenter/lcm/deployment/migration-upgrade/status*. More information about the progress of the upgrade can be found in *Vcenter.Lcm.Deployment.MigrationUpgrade.Status.Info.upgrade_info* and *Vcenter.Lcm.Deployment.MigrationUpgrade.Status.Info.subtasks*. 
    ///
    ///  The upgrade process can be manually cancelled by invoking the *POST /vcenter/lcm/deployment/migration-upgrade?action=cancel* or can be configured to automatically cancel on error by *Vcenter.Lcm.Deployment.MigrationUpgrade.CancellationPolicy.automatic*. 
    ///
    ///  If the upgrade process fails and the upgrade does not use *Vcenter.Lcm.Deployment.MigrationUpgrade.CancellationPolicy.automatic* it can be resumed again after fixing the problem and calling the same *POST /vcenter/lcm/deployment/migration-upgrade?action=apply*. If the process cannot be fixed use *POST /vcenter/lcm/deployment/migration-upgrade?action=cancel* to cancel the upgrade and start from the beginning.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.Upgrade`.
    ///
    /// `POST /api/vcenter/lcm/deployment/migration-upgrade?action=apply`
    ///
    /// Operation ID: `Vcenter.Lcm.Deployment.MigrationUpgrade_apply`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// *Vcenter.Lcm.Deployment.MigrationUpgrade.ApplySpec* allows the upgrade execution to be configured to stop before the switchover operation or to configure a switchover for a specific time window.
    ///
    /// The upgrade will be started and executed immediately.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if passed arguments are invalid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if there is no upgrade set on the system or the upgrade process is running cancellation.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is other error raised as part of the upgrade process. The accompanying error message will give more details about the failure.
    pub fn apply(
        &self,
        body: Option<&crate::api::vcenter::lcm::deployment::migration_upgrade::ApplySpec>,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/lcm/deployment/migration-upgrade?action=apply")
                .body(&body)
                .empty(),
        )
    }

    /// Cancels running vCenter upgrade. The cancellation cleans any actions done by the upgrade on the source vCenter without removing any production data generated during the upgrade. A new upgrade can be started after successful cancellation. The upgrade can be canceled explicitly at all points except in post-upgrade actions using this API. 
    ///
    ///  The cancellation process described above requires the *Vcenter.Lcm.Deployment.MigrationUpgrade.CancellationPolicy.source_connection* to complete successfully, depending when it is called. However, if the upgrade's cancellation policy cannot be used due to resource constraints, KB Article needs to be followed to ensure the vCenter is reverted to previous stable and consistent state. 
    ///
    ///  If the vCenter being canceled is part of the Enhanced Linked Mode (ELM) environment, ensure the ELM is healthy after the cancellation. If not, take the necessary actions to restore the environment to its correct state following KB Article. 
    ///
    ///  The cancellation progress can be monitored via *GET /vcenter/lcm/deployment/migration-upgrade/status*. More information about the progress of the upgrade can be found in *Vcenter.Lcm.Deployment.MigrationUpgrade.Status.Info.upgrade_info* and *Vcenter.Lcm.Deployment.MigrationUpgrade.Status.Info.subtasks*. 
    ///
    ///  If the cancellation process fails, check what the problem is and fix it. After that, call the API again to ensure the removal of any information generated by the upgrade process and future upgradability of the vCenter.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.Upgrade`.
    ///
    /// `POST /api/vcenter/lcm/deployment/migration-upgrade?action=cancel`
    ///
    /// Operation ID: `Vcenter.Lcm.Deployment.MigrationUpgrade_cancel`
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if there is no upgrade process running or the upgrade is in post-upgrade actions.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is other error raised as part of the upgrade process. The accompanying error message will give more details about the failure.
    pub fn cancel(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/lcm/deployment/migration-upgrade?action=cancel")
                .empty(),
        )
    }

    /// Runs sanity checks using the provided InitSpec or against running upgrade.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.Upgrade`.
    ///
    /// `POST /api/vcenter/lcm/deployment/migration-upgrade?action=check&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Lcm.Deployment.MigrationUpgrade_check$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// InitSpec parameters to run sanity check on.
    ///
    /// If not provided will run sanity checks against the initialized upgrade process parameters. In that situation if there is no upgrade precheck will fail.
    ///
    ///
    /// ## Returns:
    ///
    /// CheckInfo containing the check results.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if passed arguments are invalid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if there is no upgrade process initialized and there is no InitSpec passed as input or if the upgrade process is in switchover or cancellation phase.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is other error raised as part of the upgrade process. The accompanying error message will give more details about the failure.
    pub fn check_task(
        &self,
        body: Option<&crate::api::vcenter::lcm::deployment::migration_upgrade::InitSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/lcm/deployment/migration-upgrade?action=check&vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// Gets the *Vcenter.Lcm.Deployment.MigrationUpgrade.InitSpec* parameters used to configure the ongoing appliance upgrade. The *Vcenter.Lcm.Deployment.MigrationUpgrade.InitSpec* will have its password masked. Returns the *Vcenter.Lcm.Deployment.MigrationUpgrade.InitSpec* if there is an upgrade process initialized, otherwise returns NotFound error.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.Upgrade`.
    ///
    /// `GET /api/vcenter/lcm/deployment/migration-upgrade`
    ///
    /// Operation ID: `Vcenter.Lcm.Deployment.MigrationUpgrade_get`
    ///
    /// ## Returns:
    ///
    /// Parameters being used to configure appliance upgrade.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no configured upgrade.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is other error raised. The accompanying error message will give more details about the failure.
    pub fn get(&self) -> C::Output<crate::api::vcenter::lcm::deployment::migration_upgrade::InitSpec> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/lcm/deployment/migration-upgrade")
                .json(),
        )
    }

    /// Initializes the upgrade workflow with upgrade parameters
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.Upgrade`.
    ///
    /// `PUT /api/vcenter/lcm/deployment/migration-upgrade`
    ///
    /// Operation ID: `Vcenter.Lcm.Deployment.MigrationUpgrade_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// InitSpec parameters for the initialization of the upgrade.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the appliance upgrade has started i.e it is in different state than INITIALIZED, CANCELED or UPGRADED
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if passed arguments are invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is other error raised as part of the upgrade process. The accompanying error message will give more details about the failure.
    pub fn set(
        &self,
        body: &crate::api::vcenter::lcm::deployment::migration_upgrade::InitSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/lcm/deployment/migration-upgrade")
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Lcm.Deployment.Repository resource provides operations to configure repository for the upgrade of the vCenter.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Repository<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Repository<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gets the currently configured repository for upgrade.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.Upgrade`.
    ///
    /// `GET /api/vcenter/lcm/deployment/repository`
    ///
    /// Operation ID: `Vcenter.Lcm.Deployment.Repository_get`
    ///
    /// ## Returns:
    ///
    /// The upgrade repository configuration.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is other error raised as part of the getting of the repository. The accompanying error message will give more details about the failure.
    pub fn get(&self) -> C::Output<crate::api::vcenter::lcm::deployment::repository::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/lcm/deployment/repository")
                .json(),
        )
    }

    /// Configures the upgrade repository. If the upgrade repository requires credentials they will be validated.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.Upgrade`.
    ///
    /// `PUT /api/vcenter/lcm/deployment/repository`
    ///
    /// Operation ID: `Vcenter.Lcm.Deployment.Repository_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Set repository to be used by the lifecycle service.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if passed arguments are invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is other error raised as part of the setting of the repository. The accompanying error message will give more details about the failure.
    pub fn set(
        &self,
        body: &crate::api::vcenter::lcm::deployment::repository::Spec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/lcm/deployment/repository")
                .body(&body)
                .empty(),
        )
    }
}

