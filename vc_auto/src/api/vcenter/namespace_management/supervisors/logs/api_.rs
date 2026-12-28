// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Supervisors.Logs.AgentConfiguration resource provides operations to provide the log streaming configuration for the logging agent within the Supervisor.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct AgentConfiguration<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> AgentConfiguration<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the Supervisor log streaming configuration.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/supervisors/{supervisor}/logs/agent-configuration`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Logs.AgentConfiguration_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// identifier of the Supervisor whose log streaming configuration is being retrieved.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// An *Vcenter.NamespaceManagement.Supervisors.Logs.Info* representing the summary of log streaming configuration set in the Supervisor. It includes whether the log streaming is enabled, the logging agent configuration and its status for each *Vcenter.NamespaceManagement.Supervisors.Logs.ConfigurationCore.UnitType*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the given supervisor does not support logging agent configuration.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the System.Read privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::supervisors::logs::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/supervisors/{supervisor}/logs/agent-configuration")
                .path(&supervisor)
                .json(),
        )
    }

    /// Sets the Supervisor log streaming configuration.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Namespaces.Manage`.
    ///
    /// `PUT /api/vcenter/namespace-management/supervisors/{supervisor}/logs/agent-configuration`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Supervisors.Logs.AgentConfiguration_set`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// identifier of the Supervisor to which the log streaming configuration is being set.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// defines the log streaming configuration to set in the Supervisor.
    ///
    ///
    /// ## Returns:
    ///
    /// A *Vcenter.NamespaceManagement.Supervisors.Logs.SetResult* representing the summary of log streaming configuration set in the given Supervisor. It includes whether the log streaming is enabled, the logging agent configuration and its status for each *Vcenter.NamespaceManagement.Supervisors.Logs.ConfigurationCore.UnitType*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the given supervisor does not support logging agent configuration.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is missing the Namespaces.Manage privilege on the Supervisor.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the given supervisor cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn set(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::supervisors::logs::SetSpec,
    ) -> C::Output<crate::api::vcenter::namespace_management::supervisors::logs::SetResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/namespace-management/supervisors/{supervisor}/logs/agent-configuration")
                .path(&supervisor)
                .body(&body)
                .json(),
        )
    }
}

