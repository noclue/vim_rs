// Auto-generated API structs

/// The Vcenter.Deployment.ImportHistory resource provides operations for managing the import of vCenter historical data, e.g. Tasks, Events and Statistics, when it is imported separately from the upgrade.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ImportHistory<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ImportHistory<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Cancels the task for importing vCenter historical data.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment/history?action=cancel`
    ///
    /// Operation ID: `Vcenter.Deployment.ImportHistory_cancel`
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if vCenter historical data import task cannot be canceled at this state. This can happen in the following cases: 
    ///    - If historical data import has not been started yet because a not running task cannot be canceled 
    ///    - If historical data import has already been completed because a completed task cannot be canceled 
    ///
    ///
    /// ***Vapi.Std.Errors.AlreadyInDesiredState*** if vCenter historical data import task is already canceled.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized to perform the operation.
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn cancel(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/history?action=cancel")
                .empty(),
        )
    }

    /// Get the current status of the vCenter historical data import.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/deployment/history`
    ///
    /// Operation ID: `Vcenter.Deployment.ImportHistory_get`
    ///
    /// ## Returns:
    ///
    /// Info structure containing the status information about the historical data import status.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized to perform the operation.
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::vcenter::deployment::import_history::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/deployment/history")
                .json(),
        )
    }

    /// Pauses the task for importing vCenter historical data.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment/history?action=pause`
    ///
    /// Operation ID: `Vcenter.Deployment.ImportHistory_pause`
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if vCenter historical data import task cannot be paused at this time. Pause can be accepted only in *Cis.Task.Status.RUNNING* state.
    ///
    /// ***Vapi.Std.Errors.AlreadyInDesiredState*** if vCenter historical data import task is already paused
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized to perform the operation.
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn pause(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/history?action=pause")
                .empty(),
        )
    }

    /// Resumes the task for importing vCenter historical data.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment/history?action=resume`
    ///
    /// Operation ID: `Vcenter.Deployment.ImportHistory_resume`
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if vCenter historical data import task cannot be resumed at this state. Resume can be accepted only in *Cis.Task.Status.BLOCKED* state
    ///
    /// ***Vapi.Std.Errors.AlreadyInDesiredState*** if vCenter historical data import task is already resumed.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized to perform the operation.
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn resume(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/history?action=resume")
                .empty(),
        )
    }

    /// Creates and starts task for importing vCenter historical data.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment/history?action=start`
    ///
    /// Operation ID: `Vcenter.Deployment.ImportHistory_start`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// An optional Vcenter.Deployment.ImportHistory.CreateSpec info that can be passed for creating a new historical data import task and starts it.
    ///
    /// If missing or `null`, default value will be: 
    ///    - name : vcenter.deployment.history.import
    ///    - description : vCenter Server history import
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if vCenter historical data import task cannot be started at this time. This can happen in the following cases: 
    ///    - If historical data import has already been canceled because a canceled task cannot be re-started 
    ///    - If historical data import has already been completed because a completed task cannot be re-started 
    ///    - If historical data import has already been paused because a paused task can only be resumed or canceled 
    ///
    ///
    /// ***Vapi.Std.Errors.AlreadyInDesiredState*** if vCenter historical data import task has already being started.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized to perform the operation.
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn start(
        &self,
        body: Option<&crate::api::vcenter::deployment::import_history::CreateSpec>,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/history?action=start")
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Deployment.Install resource provides operations to configure the installation of the appliance
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Install<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Install<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Cancel the appliance installation that is in progress.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment/install?action=cancel`
    ///
    /// Operation ID: `Vcenter.Deployment.Install_cancel`
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the appliance is not in CONFIG_IN_PROGRESS state and if the operation is not INSTALL.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    pub fn cancel(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/install?action=cancel")
                .empty(),
        )
    }

    /// Run sanity checks using the InstallSpec parameters passed.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment/install?action=check`
    ///
    /// Operation ID: `Vcenter.Deployment.Install_check`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// InstallSpec parameters to run sanity check with.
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
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the appliance is not in INITIALIZED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// if external PSC credentials are not valid when configuring PSC to replicate with an external existing PSC.
    ///
    /// if external PSC credentials are not valid when configuring a VCSA_EXTERNAL appliance.
    pub fn check(
        &self,
        body: &crate::api::vcenter::deployment::install::InstallSpec,
    ) -> C::Output<crate::api::vcenter::deployment::CheckInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/install?action=check")
                .body(&body)
                .json(),
        )
    }

    /// Get the parameters used to configure the ongoing appliance installation.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/deployment/install`
    ///
    /// Operation ID: `Vcenter.Deployment.Install_get`
    ///
    /// ## Returns:
    ///
    /// InstallSpec parameters being used to configure appliance install.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if appliance is not in INSTALL_PROGRESS state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    pub fn get(&self) -> C::Output<crate::api::vcenter::deployment::install::InstallSpec> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/deployment/install")
                .json(),
        )
    }

    /// Start the appliance installation.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment/install?action=start`
    ///
    /// Operation ID: `Vcenter.Deployment.Install_start`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// InstallSpec parameters to configure the appliance install.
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
    /// if the partner PSC credentials are not valid when configuring PSC to replicate with partner PSC.
    ///
    /// if external PSC credentials are not valid when configuring a VCSA_EXTERNAL appliance.
    pub fn start(
        &self,
        body: &crate::api::vcenter::deployment::install::InstallSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/install?action=start")
                .body(&body)
                .empty(),
        )
    }
}

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vCenter Migration Assistant. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.Deployment.Migrate resource provides operations to configure the migration of this appliance from an existing vCenter for Windows.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Migrate<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Migrate<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Cancel the appliance migration that is in progress.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `POST /api/vcenter/deployment/migrate?action=cancel`
    ///
    /// Operation ID: `Vcenter.Deployment.Migrate_cancel`
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the appliance is not in CONFIG_IN_PROGRESS state and if the operation is not INSTALL.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    #[deprecated]
    pub fn cancel(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/migrate?action=cancel")
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Run sanity checks using the MigrateSpec parameters passed.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `POST /api/vcenter/deployment/migrate?action=check`
    ///
    /// Operation ID: `Vcenter.Deployment.Migrate_check`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// MigrateSpec parameters to run sanity check on.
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
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the appliance is not in INITIALIZED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// if migration assistant credentials are not valid.
    #[deprecated]
    pub fn check(
        &self,
        body: &crate::api::vcenter::deployment::migrate::MigrateSpec,
    ) -> C::Output<crate::api::vcenter::deployment::CheckInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/migrate?action=check")
                .body(&body)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Get the MigrateSpec parameters used to configure the ongoing appliance migration.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `GET /api/vcenter/deployment/migrate`
    ///
    /// Operation ID: `Vcenter.Deployment.Migrate_get`
    ///
    /// ## Returns:
    ///
    /// MigrateSpec parameters being used to configure appliance migration.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if appliance is not in MIGRATE_PROGRESS state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    #[deprecated]
    pub fn get(&self) -> C::Output<crate::api::vcenter::deployment::migrate::MigrateSpec> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/deployment/migrate")
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Start the appliance migration.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// `POST /api/vcenter/deployment/migrate?action=start`
    ///
    /// Operation ID: `Vcenter.Deployment.Migrate_start`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// MigrateSpec parameters to configure the appliance migration.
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
    /// if migration assistant credentials are not valid.
    #[deprecated]
    pub fn start(
        &self,
        body: &crate::api::vcenter::deployment::migrate::MigrateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/migrate?action=start")
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Deployment.Question resource provides operations to get the question raised during deployment and to answer them.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Question<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Question<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Supply answer to the raised question.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment/question?action=answer`
    ///
    /// Operation ID: `Vcenter.Deployment.Question_answer`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// AnswerSpec with the answer to the raised question.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if passed arguments are invalid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the appliance is NOT in QUESTION_RAISED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.InternalServerError***: if answer file could not be created.
    pub fn answer(
        &self,
        body: &crate::api::vcenter::deployment::question::AnswerSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/question?action=answer")
                .body(&body)
                .empty(),
        )
    }

    /// Get the question that was raised during the configuration.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/deployment/question`
    ///
    /// Operation ID: `Vcenter.Deployment.Question_get`
    ///
    /// ## Returns:
    ///
    /// Info structure containing the question.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the appliance is not in QUESTION_RAISED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.InternalServerError***: if questions could not be retrieved although the appliance is in QUESTION_RAISED state.
    pub fn get(&self) -> C::Output<crate::api::vcenter::deployment::question::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/deployment/question")
                .json(),
        )
    }
}

/// The Vcenter.Deployment.Size resource provides operations and schemas needed for managing the size of vCenter deployment.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Size<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Size<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gets the information about the current deployment size of vCenter
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// `GET /api/vcenter/deployment/size`
    ///
    /// Operation ID: `Vcenter.Deployment.Size_get`
    ///
    /// ## Returns:
    ///
    /// returns a schema *Vcenter.Deployment.DeploymentInfo* containing the details about the vCenter deployment type
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is other error raised as part of this call.
    pub fn get(&self) -> C::Output<crate::api::vcenter::deployment::DeploymentInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/deployment/size")
                .json(),
        )
    }

    /// Updates the vcenter deployment size to a specified size. It can only scale up the size and not scale it down. It is a long running operation and the execution happens in a non blocking fashion. It immediately returns 'accepted'/'ok' if the request is valid and proceeds with the execution asynchronously. To query the status of this resize operation, invoke *GET /vcenter/deployment/size/status* Note: Please ensure that the underlying host on which vCenter is deployed has sufficient resources to avoid any performance issues.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// `PATCH /api/vcenter/deployment/size`
    ///
    /// Operation ID: `Vcenter.Deployment.Size_update`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// contains necessary information for deployment size patching
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the input to this method is invalid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if there is an already running patch operation.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is other error raised as part of the patch call.
    pub fn update(
        &self,
        body: &crate::api::vcenter::deployment::size::Spec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/deployment/size")
                .body(&body)
                .empty(),
        )
    }
}

/// This resource is deprecated as of __vSphere API 9.0.0.0__. Deprecated since the Reduced Downtime Upgrade (RDU) will be used for upgrading vCenter Server. The RDU endpoint for vCenter Server upgrade is the following vcenter/lcm/deployment/migration-upgrade.
///
/// The Vcenter.Deployment.Upgrade resource provides operations to configure the upgrade of this appliance from an existing vCenter appliance.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Upgrade<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Upgrade<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// Cancel the appliance upgrade that is in progress.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment/upgrade?action=cancel`
    ///
    /// Operation ID: `Vcenter.Deployment.Upgrade_cancel`
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the appliance is not in CONFIG_IN_PROGRESS state and if the operation is not INSTALL.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    #[deprecated]
    pub fn cancel(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/upgrade?action=cancel")
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// Run sanity checks using the UpgradeSpec parameters passed.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment/upgrade?action=check`
    ///
    /// Operation ID: `Vcenter.Deployment.Upgrade_check`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// UpgradeSpec parameters to run sanity check on.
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
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the appliance is not in INITIALIZED state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// if source credentials are not valid.
    ///
    /// if source container credentials are not valid.
    #[deprecated]
    pub fn check(
        &self,
        body: &crate::api::vcenter::deployment::upgrade::UpgradeSpec,
    ) -> C::Output<crate::api::vcenter::deployment::CheckInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/upgrade?action=check")
                .body(&body)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// Get the UpgradeSpec parameters used to configure the ongoing appliance upgrade.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/deployment/upgrade`
    ///
    /// Operation ID: `Vcenter.Deployment.Upgrade_get`
    ///
    /// ## Returns:
    ///
    /// UpgradeSpec parameters being used to configure appliance upgrade.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if appliance is not in UPGRADE_PROGRESS state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    #[deprecated]
    pub fn get(&self) -> C::Output<crate::api::vcenter::deployment::upgrade::UpgradeSpec> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/deployment/upgrade")
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// Start the appliance installation.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/deployment/upgrade?action=start`
    ///
    /// Operation ID: `Vcenter.Deployment.Upgrade_start`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// UpgradeSpec parameters to configure the appliance upgrade.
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
    /// if source credentials are not valid.
    ///
    /// if source container credentials are not valid.
    #[deprecated]
    pub fn start(
        &self,
        body: &crate::api::vcenter::deployment::upgrade::UpgradeSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/deployment/upgrade?action=start")
                .body(&body)
                .empty(),
        )
    }
}

