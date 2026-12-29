// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.Recovery.Backup.Archives resource provides operations to manage Supervisor Backup archives stored on vCenter Server Appliance file system.
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Archives<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Archives<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// List all Backup archives that are stored on vCenter Server Appliance file system. Optionally, apply the filter to Backup archives that match the criteria in the {#link FilterSpec}.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/recovery/backup/archives`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Recovery.Backup.Archives_list`
    ///
    /// ## Returns:
    ///
    /// Information about Backup archives stored on vCenter Server Appliance file system matching the {#link FilterSpec}.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, options: &crate::api::vcenter::namespace_management::supervisors::recovery::backup::archives::ListOptions) -> C::Output<Vec<crate::api::vcenter::namespace_management::supervisors::recovery::backup::archives::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/recovery/backup/archives")
                .query("filter", &options.filter)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Supervisors.Recovery.Backup.Jobs resource provides operations to create Supervisor backup jobs.
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Jobs<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Jobs<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Initiate a Supervisor Backup job. The Backup captures Supervisor Control plane state that includes a snapshot of etcd, required certificates and container images for infrastructure components. Once the job succeeds, corresponding Backup archive will be stored on vCenter Appliance file system. These Backup archives can be looked up and managed using operations provided by *Vcenter.NamespaceManagement.Supervisors.Recovery.Backup.Archives* resource and can be used to restore the Supervisor using *POST /vcenter/namespace-management/supervisors/{supervisor}/recovery/restore/jobs/{archive}*.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Backup`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{supervisor}/recovery/backup/jobs`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Recovery.Backup.Jobs_create`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Specifies input parameters for backup create job.
    ///
    ///
    /// ## Returns:
    ///
    /// The task identifier for the backup job. On success, the task's result property will be set to
    ///
    /// The response will be an identifier for the resource type: `com.vmware.cis.task`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a backup job is already pending for the Supervisor.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if Supervisor is not healthy and {#member CreateSpec.ignoreHealthCheckFailure} is not set to `true` or if Supervisor is not fully enabled yet.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if version of the specified Supervisor does not support backup.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the Namespaces.Backup privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given Supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::recovery::backup::jobs::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{supervisor}/recovery/backup/jobs")
                .path(&supervisor)
                .body(&body)
                .json(),
        )
    }
}

