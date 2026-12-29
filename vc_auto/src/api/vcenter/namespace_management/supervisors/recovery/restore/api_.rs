// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.Recovery.Restore.Jobs resource provides operations to create Supervisor restore jobs.
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Jobs<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Jobs<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Initiate Supervisor restore from a Backup archive. Use *Vcenter.NamespaceManagement.Supervisors.Recovery.Backup.Archives* resource to get the available Backup archives.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/supervisors/{supervisor}/recovery/restore/jobs/{archive}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Recovery.Restore.Jobs_create`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### archive
    /// Identifier for the Backup archive to restore from.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.backup.Archive`.
    ///
    ///
    /// ## Returns:
    ///
    /// The task identifier for the restore job. The task is cancelable.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.cis.task`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if specified Backup archive is not a backup of the Supervisor.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** if a restore job is already pending for the Supervisor.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if specified Backup archive *Vcenter.NamespaceManagement.Supervisors.Recovery.Backup.Archives.Info.usable* value is set to `false`.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if version of the specified Supervisor does not support restore.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the Namespaces.Manage privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given Supervisor or Backup archive cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        supervisor: &str,
        archive: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/supervisors/{supervisor}/recovery/restore/jobs/{archive}")
                .path(&supervisor)
                .path(&archive)
                .json(),
        )
    }
}

