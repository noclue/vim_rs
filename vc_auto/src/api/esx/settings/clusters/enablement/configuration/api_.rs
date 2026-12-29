// Auto-generated API structs

/// The Esx.Settings.Clusters.Enablement.Configuration.Transition resource provides operations to manage transition of an existing cluster to a desired configuration managed cluster.
///
/// This resource was added in __vSphere API 8.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Transition<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Transition<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This API cancels the workflow to transition the cluster to desired configuration platform. If the status of transition is *Esx.Settings.Clusters.Enablement.Configuration.Transition.Info.Status.STARTED*, the associated state information will be deleted. Otherwise, cancel will not be allowed and the API will throw an error.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=cancel`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Enablement.Configuration.Transition_cancel`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: If the status of transition process is not *Esx.Settings.Clusters.Enablement.Configuration.Transition.Info.Status.STARTED*.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn cancel(&self, cluster: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=cancel")
                .path(&cluster)
                .empty(),
        )
    }

    /// The API performs eligibility checks on the cluster to see if it can be transitioned to desired configuration management platform.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=checkEligibility&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Enablement.Configuration.Transition_checkEligibility$Task`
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
    /// Output structure describing errors from eligibility checks.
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
    pub fn check_eligibility_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=checkEligibility&vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }

    /// The API enables ConfigManager on the cluster. Before setting the desired configuration state, the API verifies the eligibility of the cluster to transition to desired configuration platform. The API then validates and sets the configuration draft as the desired configuration of the cluster, thus enabling ConfigManager. The API finally initiates remediation by invoking Apply. Apply is not invoked if the cluster is empty. The API does not wait for remediation to complete before returning. If any of the above step fails, the API will fail and result will contain descriptive error messages.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Remediate` and `Host.Inventory.ManageClusterLifecyle`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Remediate` and `Host.Inventory.ManageClusterLifecyle`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=enable&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Enablement.Configuration.Transition_enable$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// The Enable specification.
    ///
    /// This parameter was added in __vSphere API 9.1.0.0__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    ///
    ///
    /// ## Returns:
    ///
    /// Output structure of type *Esx.Settings.Clusters.Enablement.Configuration.Transition.EnableResult* containing the apply task ID.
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
    pub fn enable_task(
        &self,
        cluster: &str,
        body: Option<&crate::api::esx::settings::clusters::enablement::configuration::transition::EnableSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=enable&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// This API will export configuration associated with the cluster generated as part of the transition workflow. The API will throw an error if the transition state is not *Esx.Settings.Clusters.Enablement.Configuration.Transition.Info.Status.STARTED*.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Export`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Export`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=exportConfig`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Enablement.Configuration.Transition_exportConfig`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster on which operation should be performed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// This output structure of type *Esx.Settings.Clusters.Configuration.ExportResult* contains the configuration document encoded as JSON.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: If the status of transition process is not *Esx.Settings.Clusters.Enablement.Configuration.Transition.Info.Status.STARTED*.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the cluster is not found in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some other unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn export_config(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::configuration::ExportResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=exportConfig")
                .path(&cluster)
                .json(),
        )
    }

    /// This API will export schema associated with the cluster. The API will throw an error if the transition state is not *Esx.Settings.Clusters.Enablement.Configuration.Transition.Info.Status.STARTED*.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Export`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Export`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=exportSchema`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Enablement.Configuration.Transition_exportSchema`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster on which operation should be performed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// This output structure of type *Esx.Settings.Clusters.Configuration.SchemaResult* containing the schema document encoded as JSON.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: If the status of transition process is not *Esx.Settings.Clusters.Enablement.Configuration.Transition.Info.Status.STARTED*.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the cluster is not found in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some other unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn export_schema(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::configuration::SchemaResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=exportSchema")
                .path(&cluster)
                .json(),
        )
    }

    /// This API returns the current transition state of the cluster.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/enablement/configuration/transition`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Enablement.Configuration.Transition_get`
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
    /// The transition state of the cluster.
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
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::enablement::configuration::transition::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/enablement/configuration/transition")
                .path(&cluster)
                .json(),
        )
    }

    /// The API imports the desired configuration from a file. Import API does not validate the configuration against the schema. The result will specify if the configuration was imported successfully. The result will provide localized error message if the import operation failed.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=importFromFile`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Enablement.Configuration.Transition_importFromFile`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Input structure containing file information.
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
    pub fn import_from_file(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::enablement::configuration::transition::FileSpec,
    ) -> C::Output<crate::api::esx::settings::clusters::configuration::DraftImportResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=importFromFile")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// The API imports the desired configuration from a reference host in the cluster. The API also adds host-specific and host-overrides from the other hosts in the cluster. Import API does not validate the configuration against the schema. The result will specify if the configuration was imported successfully. The result will provide localized error message if the import operation failed.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=importFromHost&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Enablement.Configuration.Transition_importFromHost$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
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
        body: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=importFromHost&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// The API computes impact of transitioning the cluster to be managed by desired configuration platform. It also runs health checks to verify the cluster's health before transitioning. The API returns the impact on the hosts in the cluster and the result of health checks from the cluster and hosts. Health checks are run only if the host needs be rebooted or put in maintenanceMode.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=precheck&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Enablement.Configuration.Transition_precheck$Task`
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
    /// Output structure containing the status of the operation, host impact details, precheck results and notifications if any.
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
    pub fn precheck_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=precheck&vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }

    /// The API validates the imported desired configuration against the schema and on the hosts with validation plugins. If the document is valid, the API will check all the hosts for compliance with the desired configuration. The API returns validation errors if the configuration is not valid on any of the host. If the configuration is valid, the API returns compliance information.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=validateConfig&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Enablement.Configuration.Transition_validateConfig$Task`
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
    /// Output structure containing the validation errors or compliance information.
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
    pub fn validate_config_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/enablement/configuration/transition?action=validateConfig&vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }
}

