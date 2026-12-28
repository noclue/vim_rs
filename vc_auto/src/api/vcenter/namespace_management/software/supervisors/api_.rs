// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Software.Supervisors.Prechecks resource provides operations to perform Supervisor upgrade pre-checks.
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Prechecks<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Prechecks<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about Supervisor upgrade pre-checks.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/software/supervisors/{supervisor}/prechecks`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Software.Supervisors.Prechecks_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Includes specification to fetch pre-check results for specific Supervisor upgrade version.
    ///
    /// If set returns the pre-check results only for the specified target version. If missing or `null` returns the pre-check results for all the versions against which pre-checks ran.
    ///
    ///
    /// ## Returns:
    ///
    /// Supervisor upgrade pre-check results.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor could not be located or pre-check results not found for *Vcenter.NamespaceManagement.Software.Supervisors.Prechecks.FilterSpec.target_version* or pre-check results not found for any available upgrade version(s).
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        supervisor: &str,
        body: Option<&crate::api::vcenter::namespace_management::software::supervisors::prechecks::FilterSpec>,
    ) -> C::Output<crate::api::vcenter::namespace_management::software::supervisors::prechecks::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/software/supervisors/{supervisor}/prechecks")
                .path(&supervisor)
                .body(&body)
                .json(),
        )
    }

    /// Run Supervisor upgrade pre-checks. This operation will initiate Supervisor upgrade pre-checks for a specific target version.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Upgrade`.
    ///
    /// `POST /api/vcenter/namespace-management/software/supervisors/{supervisor}/prechecks?action=run`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Software.Supervisors.Prechecks_run`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the supervisor on which upgraded pre-checks are run.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    /// ### body
    /// Specification for running Supervisor upgrade pre-checks.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Unsupported*** if upgrade is not available for the Supervisor.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if Supervisor upgrade is in progress.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the *Vcenter.NamespaceManagement.Software.Supervisors.Prechecks.PrecheckSpec* contains invalid details.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Upgrade privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn run(
        &self,
        supervisor: &str,
        body: &crate::api::vcenter::namespace_management::software::supervisors::prechecks::PrecheckSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/software/supervisors/{supervisor}/prechecks?action=run")
                .path(&supervisor)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Software.Supervisors.Upgrades resource provides operations to upgrade a vSphere Supervisor.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Upgrades<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Upgrades<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns upgrade-related information for a specific Supervisor.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespace_management.supervisor.Supervisor` referenced by the parameter supervisor requires `Namespaces.Upgrade`.
    ///
    /// `GET /api/vcenter/namespace-management/software/supervisors/upgrades/{supervisor}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Software.Supervisors.Upgrades_get`
    ///
    /// ## Parameters:
    ///
    /// ### supervisor
    /// Identifier for the Supervisor which will be upgraded.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespace_management.supervisor.Supervisor`.
    ///
    ///
    /// ## Returns:
    ///
    /// Upgrade information about the Supervisor.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the cluster is not WCP enabled.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Supervisor could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, supervisor: &str) -> C::Output<crate::api::vcenter::namespace_management::software::supervisors::upgrades::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/software/supervisors/upgrades/{supervisor}")
                .path(&supervisor)
                .json(),
        )
    }

    /// Returns upgrade related information about all Supervisors. If a `FilterSpec` is provided, the results will be limited to Supervisors matching the filter. If no filter is specified, the method returns summaries for all available Supervisors.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/vcenter/namespace-management/software/supervisors/upgrades`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Software.Supervisors.Upgrades_list`
    ///
    /// ## Returns:
    ///
    /// List of upgrade summary of all Supervisors.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, options: &crate::api::vcenter::namespace_management::software::supervisors::upgrades::ListOptions) -> C::Output<crate::api::vcenter::namespace_management::software::supervisors::upgrades::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/software/supervisors/upgrades")
                .query("supervisors", &options.supervisors)
                .json(),
        )
    }
}

/// The Vcenter.NamespaceManagement.Software.Supervisors.Versions resource provides operations to retrieve available Supervisor versions along with detailed information about each version. The list of Supervisor versions is computed from both the Supervisor images already bundled with the vCenter Server release and the Supervisor images available in the Content Library configured with vSphere Namespaces.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Versions<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Versions<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Evaluates the compatibility of the specified Supervisor version with the current infrastructure (vCenter, ESX, and NSX). If the Supervisor version is compatible, it checks the feature compatibility.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Namespaces.Upgrade`.
    ///
    /// `POST /api/vcenter/namespace-management/software/supervisors/versions/{version}?action=check-compatibility`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Software.Supervisors.Versions_checkCompatibility`
    ///
    /// ## Parameters:
    ///
    /// ### version
    /// Identifier of the Supervisor version.
    ///
    /// The parameter must be an identifier for the resource type: `SupervisorVersion`.
    ///
    ///
    /// ## Returns:
    ///
    /// Compatibility status of Supervisor version with provided ClusterID, SupervisorID or Zones along with the list of capabilities and their statuses.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if spec is populated with multiple fields(Cluster ID, Supervisor ID & Zones).
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if version does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn check_compatibility(
        &self,
        version: &str,
        options: &crate::api::vcenter::namespace_management::software::supervisors::versions::CheckCompatibilityOptions,
    ) -> C::Output<crate::api::vcenter::namespace_management::software::supervisors::versions::CompatibilityInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/software/supervisors/versions/{version}?action=check-compatibility")
                .path(&version)
                .query("spec", &options.spec)
                .query("zones", &options.zones)
                .json(),
        )
    }

    /// Retrieves detailed information about the requested Supervisor version.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/software/supervisors/versions/{version}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Software.Supervisors.Versions_get`
    ///
    /// ## Parameters:
    ///
    /// ### version
    /// Identifier of the Supervisor version.
    ///
    /// The parameter must be an identifier for the resource type: `SupervisorVersion`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the requested Supervisor version.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if version does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, version: &str) -> C::Output<crate::api::vcenter::namespace_management::software::supervisors::versions::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/software/supervisors/versions/{version}")
                .path(&version)
                .json(),
        )
    }

    /// Retrieves the list of all Supervisor versions.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/software/supervisors/versions`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Software.Supervisors.Versions_list`
    ///
    /// ## Returns:
    ///
    /// List of all Supervisor versions.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the filter provided is invalid.
    ///
    /// This error was added in __vSphere API 9.1.0.0__.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, options: &crate::api::vcenter::namespace_management::software::supervisors::versions::ListOptions) -> C::Output<crate::api::vcenter::namespace_management::software::supervisors::versions::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/software/supervisors/versions")
                .query("filter", &options.filter)
                .query("zones", &options.zones)
                .json(),
        )
    }
}

