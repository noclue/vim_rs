// Auto-generated API structs

/// The Appliance.Recovery.Backup.Job resource provides operations to be performed on a backup job.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Job<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Job<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Cancel the backup job.
    ///
    /// `POST /api/appliance/recovery/backup/job/{id}?action=cancel`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.Job_cancel`
    ///
    /// ## Parameters:
    ///
    /// ### id
    /// ID (ID of job)
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.recovery.backup.job`.
    ///
    ///
    /// ## Returns:
    ///
    /// BackupJobStatus Structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if backup associated with id does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn cancel(&self, id: &str) -> C::Output<crate::api::appliance::recovery::backup::job::ReturnResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/recovery/backup/job/{id}?action=cancel")
                .path(&id)
                .json(),
        )
    }

    /// Initiate backup.
    ///
    /// `POST /api/appliance/recovery/backup/job`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.Job_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// BackupRequest Structure
    ///
    ///
    /// ## Returns:
    ///
    /// BackupJobStatus Structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.FeatureInUse*** A backup or restore is already in progress.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if server_identity is not a certificate or an SSH host key the appliance can read.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn create(
        &self,
        body: &crate::api::appliance::recovery::backup::job::BackupRequest,
    ) -> C::Output<crate::api::appliance::recovery::backup::job::BackupJobStatus> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/recovery/backup/job")
                .body(&body)
                .json(),
        )
    }

    /// See backup job progress/result.
    ///
    /// `GET /api/appliance/recovery/backup/job/{id}`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.Job_get`
    ///
    /// ## Parameters:
    ///
    /// ### id
    /// ID (ID of job)
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.recovery.backup.job`.
    ///
    ///
    /// ## Returns:
    ///
    /// BackupJobStatus Structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if backup associated with id does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn get(&self, id: &str) -> C::Output<crate::api::appliance::recovery::backup::job::BackupJobStatus> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/recovery/backup/job/{id}")
                .path(&id)
                .json(),
        )
    }

    /// Get list of backup jobs
    ///
    /// `GET /api/appliance/recovery/backup/job`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.Job_list`
    ///
    /// ## Returns:
    ///
    /// list of BackupJob IDs
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.appliance.recovery.backup.job`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/recovery/backup/job")
                .json(),
        )
    }
}

/// Appliance.Recovery.Backup.Parts resource provides operations Provides list of parts optional for the backup
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Parts<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Parts<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gets the size (in MB) of the part.
    ///
    /// `GET /api/appliance/recovery/backup/parts/{id}`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.Parts_get`
    ///
    /// ## Parameters:
    ///
    /// ### id
    /// Identifier of the part.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.recovery.backup.parts`.
    ///
    ///
    /// ## Returns:
    ///
    /// long Size of the part in megabytes.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn get(&self, id: &str) -> C::Output<i64> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/recovery/backup/parts/{id}")
                .path(&id)
                .json(),
        )
    }

    /// Gets a list of the backup parts.
    ///
    /// `GET /api/appliance/recovery/backup/parts`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.Parts_list`
    ///
    /// ## Returns:
    ///
    /// Information about each of the backup parts.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn list(&self) -> C::Output<Vec<crate::api::appliance::recovery::backup::parts::Part>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/recovery/backup/parts")
                .json(),
        )
    }
}

/// The Appliance.Recovery.Backup.Schedules resource provides operations to be performed to manage backup schedules.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Schedules<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Schedules<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a schedule
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/recovery/backup/schedules`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.Schedules_create`
    ///
    /// ## Parameters:
    ///
    /// ### schedule
    /// Identifier of the schedule
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.recovery.backup.schedule`.
    ///
    /// ### spec
    /// The Appliance.Recovery.Backup.Schedules.CreateSpec schema contains fields to be specified for creating a new schedule. The structure includes parts, location information, encryption password and enable flag.
    ///
    /// This schema was added in __vSphere API 6.7__.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if provided with invalid schedule specification.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** if the schedule with the given id already exists.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn create(
        &self,
        schedule: &str,
        spec: &crate::api::appliance::recovery::backup::schedules::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/recovery/backup/schedules")
                .field("schedule", &schedule)
                .field("spec", &spec)
                .empty(),
        )
    }

    /// Deletes an existing schedule
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `DELETE /api/appliance/recovery/backup/schedules/{schedule}`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.Schedules_delete`
    ///
    /// ## Parameters:
    ///
    /// ### schedule
    /// Identifier of the schedule
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.recovery.backup.schedule`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if schedule associated with id does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn delete(&self, schedule: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/appliance/recovery/backup/schedules/{schedule}")
                .path(&schedule)
                .empty(),
        )
    }

    /// Returns an existing schedule information based on id
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/recovery/backup/schedules/{schedule}`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.Schedules_get`
    ///
    /// ## Parameters:
    ///
    /// ### schedule
    /// Identifier of the schedule
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.recovery.backup.schedule`.
    ///
    ///
    /// ## Returns:
    ///
    /// Info Structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if schedule associated with id does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn get(&self, schedule: &str) -> C::Output<crate::api::appliance::recovery::backup::schedules::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/recovery/backup/schedules/{schedule}")
                .path(&schedule)
                .json(),
        )
    }

    /// Returns a list of existing schedules with details
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/recovery/backup/schedules`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.Schedules_list`
    ///
    /// ## Returns:
    ///
    /// Map of schedule id to Info Structure
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.appliance.recovery.backup.schedule`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn list(&self) -> C::Output<::std::collections::BTreeMap<String, crate::api::appliance::recovery::backup::schedules::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/recovery/backup/schedules")
                .json(),
        )
    }

    /// Initiate backup with the specified schedule
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/recovery/backup/schedules/{schedule}?action=run`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.Schedules_run`
    ///
    /// ## Parameters:
    ///
    /// ### schedule
    /// Identifier of the schedule
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.recovery.backup.schedule`.
    ///
    ///
    /// ## Returns:
    ///
    /// BackupJobStatus Structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.FeatureInUse***: if a backup or restore is already in progress.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if schedule associated with id does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn run(
        &self,
        schedule: &str,
        options: &crate::api::appliance::recovery::backup::schedules::RunOptions,
    ) -> C::Output<crate::api::appliance::recovery::backup::job::BackupJobStatus> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/recovery/backup/schedules/{schedule}?action=run")
                .path(&schedule)
                .field("comment", &options.comment)
                .json(),
        )
    }

    /// Updates a schedule
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PATCH /api/appliance/recovery/backup/schedules/{schedule}`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.Schedules_update`
    ///
    /// ## Parameters:
    ///
    /// ### schedule
    /// Identifier of the schedule
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.recovery.backup.schedule`.
    ///
    /// ### body
    /// UpdateSpec Structure
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if provided with invalid schedule specification.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if schedule associated with id does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn update(
        &self,
        schedule: &str,
        body: &crate::api::appliance::recovery::backup::schedules::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/appliance/recovery/backup/schedules/{schedule}")
                .path(&schedule)
                .body(&body)
                .empty(),
        )
    }
}

/// The Appliance.Recovery.Backup.SystemName resource provides operations to enumerate system names of appliance backups.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SystemName<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SystemName<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns a list of system names for which backup archives exist under locSpec.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/appliance/recovery/backup/system-name?action=list`
    ///
    /// Operation ID: `Appliance.Recovery.Backup.SystemName_list`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// LocationSpec Structure
    ///
    ///
    /// ## Returns:
    ///
    /// list of system names
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.appliance.recovery.backup.system_name`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if server_identity is not a certificate or an SSH host key the appliance can read.
    ///
    /// This error was added in __vSphere API 9.1.2.0__.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if locSpec doesn't refer to an existing location on the backup server.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn list(
        &self,
        body: &crate::api::appliance::recovery::backup::LocationSpec,
    ) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/recovery/backup/system-name?action=list")
                .body(&body)
                .json(),
        )
    }
}

