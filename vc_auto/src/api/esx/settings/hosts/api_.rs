// Auto-generated API structs

/// The Esx.Settings.Hosts.Configuration resource provides operations to manage configuration of a ESX host.
///
/// This resource was added in __vSphere API 8.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Configuration<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Configuration<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Extracts the current configuration document from the ESXi host and returns it in a serialized JSON format.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `POST /api/esx/settings/hosts/{host}/configuration?action=extract`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Configuration_extract`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// The result contains the current configuration of the ESXi host encoded as JSON.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn extract(&self, host: &str) -> C::Output<crate::api::esx::settings::hosts::configuration::ExtractResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/hosts/{host}/configuration?action=extract")
                .path(&host)
                .json(),
        )
    }
}

/// The Esx.Settings.Hosts.DepotOverrides resource provides operations to manage software depots overridden for a given host. In general ESX servers reach out to vCenter (VUM) to fetch the metadata and payloads required for lifecycle operations. But in ROBO environments ESX hosts can't (or because of bandwidth requirements shouldn't) reach out to vCenter to fetch payloads and metadata. This resource allows setting host level overrides for depots. If any depots are provided for a host, then vCenter level depots are not used for that host's remediation. These are not synced periodically at vCenter and are only used by ESXs for lifecycle operations.
///
/// This resource was added in __vSphere API 8.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct DepotOverrides<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> DepotOverrides<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Adds a new depot override to the list of currently configured depot overrides for a given host. 
    ///
    ///  __Warning:__ Using HTTP is not secure. Please use HTTPS URLs instead.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `POST /api/esx/settings/hosts/{host}/depot-overrides?action=add`
    ///
    /// Operation ID: `Esx.Settings.Hosts.DepotOverrides_add`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier for the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### body
    /// Information of a depot override.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If an invalid location is provided.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** if depot override with given information already exists.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn add(
        &self,
        host: &str,
        body: &crate::api::esx::settings::hosts::depot_overrides::Depot,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/hosts/{host}/depot-overrides?action=add")
                .path(&host)
                .body(&body)
                .empty(),
        )
    }

    /// Returns the information about currently configured depot overrides for a given host.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/depot-overrides`
    ///
    /// Operation ID: `Esx.Settings.Hosts.DepotOverrides_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier for the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about currently configured depot overrides for a given host.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, host: &str) -> C::Output<crate::api::esx::settings::hosts::depot_overrides::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/depot-overrides")
                .path(&host)
                .json(),
        )
    }

    /// Removes a depot override from the list of currently configured depot overrides for a given host.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `POST /api/esx/settings/hosts/{host}/depot-overrides?action=remove`
    ///
    /// Operation ID: `Esx.Settings.Hosts.DepotOverrides_remove`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier for the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### body
    /// Information of the depot override to be removed.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no depot override with given information or no host associated with identifier {param.name host} in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn remove(
        &self,
        host: &str,
        body: &crate::api::esx::settings::hosts::depot_overrides::Depot,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/hosts/{host}/depot-overrides?action=remove")
                .path(&host)
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Hosts.Software resource provides operations to manage desired software specification of a standalone ESX host.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Software<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Software<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Applies the desired software document associated with the given host. 
    ///
    ///  If commit property is set, it implies the minimum commit that the *POST /esx/settings/hosts/{host}/software?action=apply* operation should use, however if subsequent commits have been made to the desired state document the apply operation will use the most recent desired state document. The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Write` and `VcIntegrity.lifecycleHealth.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareRemediation.Write` and `VcIntegrity.lifecycleHealth.Read`.
    ///
    /// `POST /api/esx/settings/hosts/{host}/software?action=apply&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software_apply$Task`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### body
    /// Apply specification.
    ///
    ///
    /// ## Returns:
    ///
    /// The result of the *POST /esx/settings/hosts/{host}/software?action=apply* operation.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** If the host is already at specified commit as described in the apply specification.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** If the commit property of spec specifies an invalid commit.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** If there is another operation in progress.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system or if desired software document is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If there is an unknown internal error or if the EULA has not been accepted. The accompanying error message will give more details about the failure.
    ///
    /// ***Vapi.Std.Errors.TimedOut*** If the operation times out.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn apply_task(
        &self,
        host: &str,
        body: &crate::api::esx::settings::hosts::software::ApplySpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/hosts/{host}/software?action=apply&vmw-task=true")
                .path(&host)
                .body(&body)
                .json(),
        )
    }

    /// Runs checks on the host before applying the desired software document. 
    ///
    ///  Checks if host is in a good state to be updated with the desired software document. If commit property is set it implies the minimum commit that the check operation should use, however if subsequent commits have been made to the desired state document the check operation will use the most recent desired state document. The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Read` and `VcIntegrity.lifecycleHealth.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareRemediation.Read` and `VcIntegrity.lifecycleHealth.Read`.
    ///
    /// `POST /api/esx/settings/hosts/{host}/software?action=check&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software_check$Task`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### body
    /// Check specification.
    ///
    ///
    /// ## Returns:
    ///
    /// The results of all checks performed.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the commit property of spec specifies an invalid commit.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** If there is another operation in progress or if the commit property of spec specifies a commit that has already been applied.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***Vapi.Std.Errors.TimedOut*** If the operation times out.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn check_task(
        &self,
        host: &str,
        body: &crate::api::esx::settings::hosts::software::CheckSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/hosts/{host}/software?action=check&vmw-task=true")
                .path(&host)
                .body(&body)
                .json(),
        )
    }

    /// Exports the desired software specification document and/or image. 
    ///
    ///  This API will not export the solution section of the desired software specification.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `POST /api/esx/settings/hosts/{host}/software?action=export`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software_export`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### body
    /// The export specification to specify data types to be exported.
    ///
    ///
    /// ## Returns:
    ///
    /// A map from export type to URL of the exported data for that type.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system or if desired software document is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is am unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn export(
        &self,
        host: &str,
        body: &crate::api::esx::settings::hosts::software::ExportSpec,
    ) -> C::Output<::std::collections::BTreeMap<String, String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/hosts/{host}/software?action=export")
                .path(&host)
                .body(&body)
                .json(),
        )
    }

    /// Returns the complete desired software specification. In case of Single Image Host, the specification will contain Default Image In case of Composite Image Host, the specification will contain Default Image + Alternative Images
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/software`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// Host software specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, host: &str) -> C::Output<crate::api::esx::settings::SoftwareInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/software")
                .path(&host)
                .json(),
        )
    }

    /// Returns the display name of the software specification in the repository that is assigned to the host.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/software/display-name`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software_getDisplayName`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// display name of the software specification in the repository that is assigned to the host.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get_display_name(&self, host: &str) -> C::Output<crate::api::esx::settings::hosts::software::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/software/display-name")
                .path(&host)
                .json(),
        )
    }

    /// Scans the host against the host's desired state.. The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `POST /api/esx/settings/hosts/{host}/software?action=scan&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software_scan$Task`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// Compliance result of the host.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system or if desired software document is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn scan_task(&self, host: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/hosts/{host}/software?action=scan&vmw-task=true")
                .path(&host)
                .json(),
        )
    }

    /// Stages the desired software document associated with the given host. 
    ///
    ///  If commit property is set, it implies the minimum commit that the *POST /esx/settings/hosts/{host}/software?action=stage* operation should use, however if subsequent commits have been made to the desired state document the stage operation will use the most recent desired state document. The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Write`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareRemediation.Write`.
    ///
    /// `POST /api/esx/settings/hosts/{host}/software?action=stage&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software_stage$Task`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### body
    /// stage specification.
    ///
    ///
    /// ## Returns:
    ///
    /// The result of the *POST /esx/settings/hosts/{host}/software?action=stage* operation.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the commit property of spec specifies an invalid commit, or the StageSpec#hosts property of spec specifies an invalid host or the host is not managed with a single software specification.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** If there is another operation in progress.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** If the host is not a vLCM managed standalone host
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system or if desired software document is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***Vapi.Std.Errors.TimedOut*** If the operation times out.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn stage_task(
        &self,
        host: &str,
        body: &crate::api::esx::settings::hosts::software::StageSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/hosts/{host}/software?action=stage&vmw-task=true")
                .path(&host)
                .body(&body)
                .json(),
        )
    }
}

