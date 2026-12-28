// Auto-generated API structs

/// The Esx.Settings.Clusters.Configuration.AuditRecords resource provides operations to get the auditing records of the configuration actions performed on a cluster in vCenter Server.
///
/// This resource was added in __vSphere API 8.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct AuditRecords<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> AuditRecords<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves audit information about the configuration actions performed on the cluster.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/configuration/audit-records`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.AuditRecords_list`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// audit Information about the cluster associated with cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session id is missing from the request or the corresponding session object cannot be found.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't not have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no cluster associated with cluster in the system.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn list(
        &self,
        cluster: &str,
        options: &crate::api::esx::settings::clusters::configuration::audit_records::ListOptions,
    ) -> C::Output<Vec<crate::api::esx::settings::clusters::configuration::audit_records::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/configuration/audit-records")
                .path(&cluster)
                .query("filters", &options.filters)
                .query("operations", &options.operations)
                .query("usernames", &options.usernames)
                .query("start", &options.start)
                .query("end", &options.end)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.Configuration.Drafts resource provides operations to manage cluster configuration drafts.
///
/// This resource was added in __vSphere API 8.0.2.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Drafts<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Drafts<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Commit this draft and make it the new desired configuration for the cluster. The draft must be in the *Esx.Settings.Clusters.Configuration.Drafts.State.VALID* state for this method to succeed. A successful commit will result in the draft being deleted. If the cluster is not empty, the Apply API will be called with the new desired state.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Remediate`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Remediate`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=apply`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Drafts_apply`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy of the document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### body
    /// Additional arguments for the operation.
    ///
    ///
    /// ## Returns:
    ///
    /// A structure that contains the ID of the new commit and, if an ApplySpec was supplied, the ID of the Apply task.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: If the draft is not in the *Esx.Settings.Clusters.Configuration.Drafts.State.VALID* state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn apply(
        &self,
        cluster: &str,
        draft: &str,
        body: Option<&crate::api::esx::settings::clusters::configuration::drafts::ApplySpec>,
    ) -> C::Output<crate::api::esx::settings::clusters::configuration::drafts::ApplyResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=apply")
                .path(&cluster)
                .path(&draft)
                .body(&body)
                .json(),
        )
    }

    /// Check all the hosts in the cluster for compliance with the configuration specified in the draft.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=checkCompliance&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Drafts_checkCompliance$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy of the document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If API is called on a cluster that is not managed by desired configuration management platform.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If an internal error occurred. The accompanying error message will give more details about the failure.
    ///
    /// ***Vapi.Std.Errors.TimedOut*** If the API timed out before completion.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn check_compliance_task(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=checkCompliance&vmw-task=true")
                .path(&cluster)
                .path(&draft)
                .json(),
        )
    }

    /// Create a new draft with the given values. If a configuration is supplied in the spec, it will be used as the initial value. Otherwise, the current desired configuration will be used as the initial value. The *Esx.Settings.Clusters.Configuration.Drafts.Metadata.owner* field will be set to the caller's user ID and the *Esx.Settings.Clusters.Configuration.Drafts.Metadata.parent_id* will be set to the current commit ID for the cluster.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration/drafts`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Drafts_create`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Options used when creating the new draft.
    ///
    ///
    /// ## Returns:
    ///
    /// The response will be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** If there is already a draft by this author for this cluster.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** If the supplied configuration is not valid JSON.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn create(
        &self,
        cluster: &str,
        body: Option<&crate::api::esx::settings::clusters::configuration::drafts::CreateSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration/drafts")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// Delete this draft. Any changes will be abandoned.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `DELETE /api/esx/settings/clusters/{cluster}/configuration/drafts/{draft}`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Drafts_delete`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy of the document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/clusters/{cluster}/configuration/drafts/{draft}")
                .path(&cluster)
                .path(&draft)
                .empty(),
        )
    }

    /// This API will export the draft configuration associated with the cluster.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Export`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Export`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=exportConfig`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Drafts_exportConfig`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster on which operation should be performed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy of the document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// This output structure of type com.vmware.esx.settings.clusters.Configuration#ExportResult contains the configuration document encoded as JSON.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some other unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn export_config(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<crate::api::esx::settings::clusters::configuration::ExportResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=exportConfig")
                .path(&cluster)
                .path(&draft)
                .json(),
        )
    }

    /// Get the cluster configuration and related metadata from this draft.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/configuration/drafts/{draft}`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Drafts_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy of the document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<crate::api::esx::settings::clusters::configuration::drafts::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/configuration/drafts/{draft}")
                .path(&cluster)
                .path(&draft)
                .json(),
        )
    }

    /// The API computes the Available values for a given configuration identified by input path in given request.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=getAvailableValues&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Drafts_getAvailableValues$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy of the document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### body
    /// A structure that is of type RequestSpec
    ///
    ///
    /// ## Returns:
    ///
    /// A structure that is of type *Esx.Settings.Clusters.Configuration.Drafts.Info*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If API is called on a cluster that is not managed by desired configuration management platform. If request contains invalid host or host that doesn't belong to cluster.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure. Task shall fail only in this case.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get_available_values_task(
        &self,
        cluster: &str,
        draft: &str,
        body: &crate::api::esx::settings::clusters::configuration::available_values::RequestSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=getAvailableValues&vmw-task=true")
                .path(&cluster)
                .path(&draft)
                .body(&body)
                .json(),
        )
    }

    /// Returns the configuration schema associated with this draft.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=getSchema`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Drafts_getSchema`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster on which operation should be performed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy of the document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// This output structure of type *Esx.Settings.Clusters.Configuration.SchemaResult* containing the schema document encoded as JSON.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the cluster is not found in the system or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some other unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get_schema(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<crate::api::esx::settings::clusters::configuration::SchemaResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=getSchema")
                .path(&cluster)
                .path(&draft)
                .json(),
        )
    }

    /// This API creates a draft or updates an existing draft by extracting configurations from a cluster. 
    ///
    ///  The API will import ESX configuration in the draft from a reference host. The common configuration from the reference host will be put in the 'profile' section. The host-specific configuration from the reference host will be put in the 'host-specific' section. Existing host-specifics or host-overrides in desired state for reference host are not preserved. 
    ///
    ///  For the other hosts in the cluster, the API will preserve in the draft ESX host-specific and host-override configurations from the desired state. ESX host-specific configuration not relevant due to change in the common configuration for a host will be removed. ESX host-specific configuration required due to change in common configuration for a host but not available in the desired state will be fetched from the host if configured on the host. 
    ///
    ///  The API will import solution configurations (e.g., NSX, VSAN etc.) in the draft by calling solution extract operation. The solution host-specific configuration will be updated for all the hosts in the cluster (solutions are the source of truth). If the solution extract fails, the API will preserve in the draft solution configurations from the desired state, this includes solution host-specific configuration. 
    ///
    ///  The draft generated will be validated against the cluster schema and validation state is saved. The API does not perform dynamic validation of the draft on the host or solutions. The API result will not contain validation state of the draft. If the task fails, a new draft is not created or an existing draft is not updated.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=importConfig&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Drafts_importConfig$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy of the document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### body
    /// Additional input arguments needed for importing cluster configuration.
    ///
    ///
    /// ## Returns:
    ///
    /// Output structure containing the status of the operation and error if any.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn import_config_task(
        &self,
        cluster: &str,
        draft: &str,
        body: &crate::api::esx::settings::clusters::configuration::drafts::ImportSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=importConfig&vmw-task=true")
                .path(&cluster)
                .path(&draft)
                .body(&body)
                .json(),
        )
    }

    /// The API imports the desired configuration from a reference host in the cluster. The API also adds host-specific and host-overrides from the other hosts in the cluster. Import API does not validate the configuration against the schema. The result will specify if the configuration was imported successfully. The result will provide localized error message if the import operation failed.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=importFromHost&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Drafts_importFromHost$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### host
    /// Identifier of the reference host
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// Output structure containing the status of the operation and error if any.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn import_from_host_task(
        &self,
        cluster: &str,
        draft: &str,
        host: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=importFromHost&vmw-task=true")
                .path(&cluster)
                .path(&draft)
                .field("host", &host)
                .json(),
        )
    }

    /// Get the active drafts for this cluster.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/configuration/drafts`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Drafts_list`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Map of drafts keyed by their identifiers.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: Error!
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: Error!
    ///
    /// ***500 Vapi.Std.Errors.Error***: Error!
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: Error!
    pub fn list(&self, cluster: &str) -> C::Output<::std::collections::BTreeMap<String, crate::api::esx::settings::clusters::configuration::drafts::Metadata>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/configuration/drafts")
                .path(&cluster)
                .json(),
        )
    }

    /// This API will perform impact analysis of the configuration specified in the draft on each of the hosts in the cluster. The API will check against the desired image schema whether the desired configuration has added any requirements for the host to be put in maintenance mode or to be rebooted. The API will also invoke plugins which will validate the configuration on each hosts in the cluster. If the configuration is valid the API will also detect if the host needs to be maintenance mode or to be rebooted. If the hosts requires maintenance mode or reboot, then the API will run health checks to see the hosts can be put into the maintenance mode based on their current state. If any host cannot be put into maintenance mode due to health errors, then those errors will be reported in the result. The result will also list the configurations that will change on applying the configuration in the draft.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=precheck&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Drafts_precheck$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster on which to perform impact analysis.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy of the document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// This output structure of type com.vmware.esx.settings.clusters.Configuration#ClusterPrecheckResult represents results of the impact analysis executed on each of the hosts for the desired configuration. If the impact analysis could not be performed on a host, the com.vmware.esx.settings.clusters.Configuration.ClusterPrecheckResult#hostStatus map will contain the reason.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: Error!
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error***
    ///
    /// ***Vapi.Std.Errors.TimedOut***
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn precheck_task(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=precheck&vmw-task=true")
                .path(&cluster)
                .path(&draft)
                .json(),
        )
    }

    /// Get the differences between this draft and the current desired state for the cluster.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=showChanges`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Drafts_showChanges`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy of the document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn show_changes(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<crate::api::esx::settings::clusters::configuration::drafts::ChangesResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=showChanges")
                .path(&cluster)
                .path(&draft)
                .json(),
        )
    }

    /// Replace the current configuration in this draft with the supplied one. If the supplied configuration is different from the current value, the *Esx.Settings.Clusters.Configuration.Drafts.Metadata.precheck_task* fields will be cleared. If an expected revision number is provided, it must match the current revision of this draft or a ConcurrentChange exception will be raised. If no expected revision number is provided, this check will be skipped and the update will go through.
    ///
    /// This operation was added in __vSphere API 8.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=update`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Drafts_update`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy of the document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### body
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the supplied configuration is not valid JSON.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***409 Vapi.Std.Errors.ConcurrentChange***: If the expectedRevision in the spec differs from the draft's current revision.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn update(
        &self,
        cluster: &str,
        draft: &str,
        body: &crate::api::esx::settings::clusters::configuration::drafts::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration/drafts/{draft}?action=update")
                .path(&cluster)
                .path(&draft)
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Clusters.Configuration.Schema resource provides operations to manage the desired configuration schema of an ESX cluster.
///
/// This resource was added in __vSphere API 8.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Schema<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Schema<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the configuration schema associated with the cluster.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/configuration/schema`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration.Schema_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// The schema associated with the cluster
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If the cluster is invalid
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the session is unauthenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the schema associated with the cluster is not found
    ///
    /// ***500 Vapi.Std.Errors.Error***: In case of an unknown internal error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is unavailable.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::configuration::SchemaResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/configuration/schema")
                .path(&cluster)
                .json(),
        )
    }
}

