// Auto-generated API structs

/// The Appliance.Update.Pending resource provides operations to manipulate pending updates.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Pending<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Pending<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gets update information
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/update/pending/{version}`
    ///
    /// Operation ID: `Appliance.Update.Pending_get`
    ///
    /// ## Parameters:
    ///
    /// ### version
    /// Update version
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.update.pending`.
    ///
    ///
    /// ## Returns:
    ///
    /// Update
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.AlreadyInDesiredState***: if the update of this version is already installed
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: the update is not found
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(
        &self,
        version: &str,
        options: &crate::api::appliance::update::pending::GetOptions,
    ) -> C::Output<crate::api::appliance::update::pending::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/update/pending/{version}")
                .path(&version)
                .query("component", &options.component)
                .json(),
        )
    }

    /// Starts operation of installing the appliance update. Will fail is the update is not staged
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/update/pending/{version}?action=install`
    ///
    /// Operation ID: `Appliance.Update.Pending_install`
    ///
    /// ## Parameters:
    ///
    /// ### version
    /// Update version
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.update.pending`.
    ///
    /// ### user_data
    /// map of user provided data with IDs
    ///
    /// The key in the parameter map must be an identifier for the resource type: `com.vmware.applicance.update.pending.dataitem`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the update of this version is already installed
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if appliance update state prevents running an update or not staged
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the update is not found
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    ///
    /// Generic error
    pub fn install(
        &self,
        version: &str,
        user_data: &::std::collections::BTreeMap<String, String>,
        options: &crate::api::appliance::update::pending::InstallOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/update/pending/{version}?action=install")
                .path(&version)
                .field("user_data", &user_data)
                .field("component", &options.component)
                .empty(),
        )
    }

    /// Checks if there are any eligible updates.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/update/pending`
    ///
    /// Operation ID: `Appliance.Update.Pending_list`
    ///
    /// ## Parameters:
    ///
    /// ### source_type
    /// type of the source
    ///
    /// Possible values:
    ///   - `LAST_CHECK`: Do not perform a new check, return the previous result
    ///   - `LOCAL`: Check the local sources, ISO devices, staged area
    ///   - `LOCAL_AND_ONLINE`: Check the local sources, ISO devices, staged area, then online repository as stated in update policy
    ///
    ///
    /// For more information see: *Appliance.Update.Pending.SourceType*.
    ///
    ///
    /// ## Returns:
    ///
    /// List of the update summaries
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: source is not found
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn list(
        &self,
        source_type: &crate::api::appliance::update::pending::SourceType,
        options: &crate::api::appliance::update::pending::ListOptions,
    ) -> C::Output<Vec<crate::api::appliance::update::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/update/pending")
                .query("source_type", &source_type)
                .query("url", &options.url)
                .query("enable_list_major_upgrade_versions", &options.enable_list_major_upgrade_versions)
                .json(),
        )
    }

    /// List of all upgradeable components eligible for update within specified version. An upgradeable component can be upgraded to new version individually without upgrading the whole vCenter to it.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// `GET /api/appliance/update/pending/{version}/components`
    ///
    /// Operation ID: `Appliance.Update.Pending_listUpgradeableComponents`
    ///
    /// ## Parameters:
    ///
    /// ### version
    /// specific version to check eligible updates
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.update.pending`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of the upgradeable component info
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: source is not found
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn list_upgradeable_components(&self, version: &str) -> C::Output<Vec<crate::api::appliance::update::pending::UpgradeableComponent>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/update/pending/{version}/components")
                .path(&version)
                .json(),
        )
    }

    /// Runs update precheck
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/update/pending/{version}?action=precheck`
    ///
    /// Operation ID: `Appliance.Update.Pending_precheck`
    ///
    /// ## Parameters:
    ///
    /// ### version
    /// Update version
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.update.pending`.
    ///
    ///
    /// ## Returns:
    ///
    /// PrecheckResult
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if this version is already installed
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if another operation is in progress
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: the update is not found
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn precheck(
        &self,
        version: &str,
        options: &crate::api::appliance::update::pending::PrecheckOptions,
    ) -> C::Output<crate::api::appliance::update::pending::PrecheckResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/update/pending/{version}?action=precheck")
                .path(&version)
                .field("component", &options.component)
                .json(),
        )
    }

    /// Starts the update rollback operation such that the vCenter is reverted to a state before update installation. It will remove any changes done by update-install operation on the vCenter. 
    ///
    /// __Caution:__ This operation will perform a reboot of appliance.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/update/pending?action=rollback`
    ///
    /// Operation ID: `Appliance.Update.Pending_rollback`
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if appliance update state prevents running a rollback operation
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no valid snapshot present on the vCenter
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn rollback(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/update/pending?action=rollback")
                .empty(),
        )
    }

    /// Starts staging the appliance update. The updates are searched for in the following order: staged, CDROM, URL
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/update/pending/{version}?action=stage`
    ///
    /// Operation ID: `Appliance.Update.Pending_stage`
    ///
    /// ## Parameters:
    ///
    /// ### version
    /// Update version
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.update.pending`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the update of this version is already installed
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** the update is already staged
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if appliance update state prevents staging
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: the update is not found
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn stage(
        &self,
        version: &str,
        options: &crate::api::appliance::update::pending::StageOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/update/pending/{version}?action=stage")
                .path(&version)
                .field("component", &options.component)
                .empty(),
        )
    }

    /// Starts operation of installing the appliance update. Will stage update if not already staged The updates are searched for in the following order: staged, CDROM, URL
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/update/pending/{version}?action=stage-and-install`
    ///
    /// Operation ID: `Appliance.Update.Pending_stageAndInstall`
    ///
    /// ## Parameters:
    ///
    /// ### version
    /// Update version
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.update.pending`.
    ///
    /// ### user_data
    /// map of user provided data with IDs
    ///
    /// The key in the parameter map must be an identifier for the resource type: `com.vmware.applicance.update.pending.dataitem`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the update of this version is already installed
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if appliance update state prevents running an update
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the update is not found
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    ///
    /// Generic error
    pub fn stage_and_install(
        &self,
        version: &str,
        user_data: &::std::collections::BTreeMap<String, String>,
        options: &crate::api::appliance::update::pending::StageAndInstallOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/update/pending/{version}?action=stage-and-install")
                .path(&version)
                .field("user_data", &user_data)
                .field("component", &options.component)
                .empty(),
        )
    }

    /// Validates the user provided data before the update installation.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/update/pending/{version}?action=validate`
    ///
    /// Operation ID: `Appliance.Update.Pending_validate`
    ///
    /// ## Parameters:
    ///
    /// ### version
    /// Update version
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.update.pending`.
    ///
    /// ### user_data
    /// map of user provided data with IDs
    ///
    /// The key in the parameter map must be an identifier for the resource type: `com.vmware.applicance.update.pending.dataitem`.
    ///
    ///
    /// ## Returns:
    ///
    /// Issues struct with the issues found during the validation
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** if the update of this version is already installed
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if appliance update state prevents running an check
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the update is not found
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn validate(
        &self,
        version: &str,
        user_data: &::std::collections::BTreeMap<String, String>,
        options: &crate::api::appliance::update::pending::ValidateOptions,
    ) -> C::Output<crate::api::appliance::Notifications> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/update/pending/{version}?action=validate")
                .path(&version)
                .field("user_data", &user_data)
                .field("component", &options.component)
                .json(),
        )
    }
}

/// The Appliance.Update.Policy resource provides operations to set/get background check for the new updates.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Policy<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Policy<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gets the automatic update checking and staging policy.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/update/policy`
    ///
    /// Operation ID: `Appliance.Update.Policy_get`
    ///
    /// ## Returns:
    ///
    /// Structure containing the policy for the appliance update.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::update::policy::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/update/policy")
                .json(),
        )
    }

    /// Sets the automatic update checking and staging policy.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PUT /api/appliance/update/policy`
    ///
    /// Operation ID: `Appliance.Update.Policy_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Info structure containing the policy for the appliance update.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn set(
        &self,
        body: &crate::api::appliance::update::policy::Config,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/update/policy")
                .body(&body)
                .empty(),
        )
    }
}

/// The Appliance.Update.Staged resource provides operations to get the status of the staged update.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Staged<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Staged<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Deletes the staged update
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `DELETE /api/appliance/update/staged`
    ///
    /// Operation ID: `Appliance.Update.Staged_delete`
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn delete(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/appliance/update/staged")
                .empty(),
        )
    }

    /// Gets the current status of the staged update
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/update/staged`
    ///
    /// Operation ID: `Appliance.Update.Staged_get`
    ///
    /// ## Returns:
    ///
    /// Info structure with information about staged update
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if nothing is staged
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get(&self) -> C::Output<crate::api::appliance::update::staged::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/update/staged")
                .json(),
        )
    }
}

