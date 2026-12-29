// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Software.Supervisors.Upgrades.Jobs resource provides operations to upgrade a vSphere Supervisor(s).
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Jobs<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Jobs<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Initiates the Supervisor upgrade job for a Supervisor. This process upgrades components on both the control plane and worker hosts to the desired version. The operation performs a series of prechecks before proceeding, with results recorded in Info.Status.messages, using various Message.Severity levels. Depending on the severity of the precheck messages, the upgrade job may either continue or halt at the precheck phase. The behavior for each severity level is as follows: 
    ///    - __ERROR__: The upgrade does not proceed beyond the precheck phase.
    ///    - __WARNING__: The upgrade proceeds only if *Vcenter.NamespaceManagement.Software.Supervisors.Upgrades.Jobs.CreateSpec.ignore_precheck_warnings* is set to true.
    ///    - __INFO__: The upgrade proceeds without interruption.
    ///   The results of the prechecks, including severity levels, can be reviewed in the response of the *GET /vcenter/namespace-management/software/supervisors/upgrades/{supervisor}* API. This API also provides real-time updates on the status and progress of the upgrade job.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Upgrade`.
    ///
    /// `POST /api/vcenter/namespace-management/software/supervisors/upgrades/jobs/{supervisor}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Software.Supervisors.Upgrades.Jobs_create`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier of the Supervisor to be upgraded.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Specification for upgrading the Supervisor.
    ///
    ///
    /// ## Returns:
    ///
    /// The task identifier for the operation. The task is cancelable.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.cis.task`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if *Vcenter.NamespaceManagement.Software.Supervisors.Upgrades.Jobs.CreateSpec.desired_version* is not valid.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if Supervisor upgrade is Unsupported. For example, the upgrade may be disallowed if the Supervisor's capabilities do not permit upgrades.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Upgrade privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::software::supervisors::upgrades::jobs::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/software/supervisors/upgrades/jobs/{supervisor}")
                .path(&supervisor)
                .body(&body)
                .json(),
        )
    }
}

