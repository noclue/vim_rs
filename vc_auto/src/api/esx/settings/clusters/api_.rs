// Auto-generated API structs

/// The Esx.Settings.Clusters.Configuration resource provides operations to manage desired configuration of an ESX cluster.
///
/// This resource was added in __vSphere API 8.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Configuration<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Configuration<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Applies the cluster configuration associated with the cluster on the hosts associated with the cluster.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Remediate`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Remediate`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration?action=apply&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration_apply$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// The Apply specification.
    ///
    ///
    /// ## Returns:
    ///
    /// The output structure of type *Esx.Settings.Clusters.Configuration.ApplyResult* containing the result of this operation.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** If the cluster is already at the specified commit as described in the apply specification.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** If the *Esx.Settings.Clusters.Configuration.ApplySpec.commit* property of spec specifies an invalid commit, or the *Esx.Settings.Clusters.Configuration.ApplySpec.hosts* property of spec specifies an invalid host or a host that is not part of the cluster, or the cluster is not managed with a configuration specification. Also thrown if the specified cluster is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster found in the inventory or no *Esx.Settings.Clusters.Configuration.ApplySpec.commit* associated with cluster.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***Vapi.Std.Errors.TimedOut*** If the API timed out before completion.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn apply_task(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::configuration::ApplySpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration?action=apply&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// Check all the hosts in the cluster for compliance with the desired document.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration?action=checkCompliance&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration_checkCompliance$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If API is called on a cluster that is not managed by desired configuration management platform.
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
    pub fn check_compliance_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration?action=checkCompliance&vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }

    /// This API will export the configuration associated with the cluster.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Export`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Export`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration?action=exportConfig`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration_exportConfig`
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
    /// This output structure of type com.vmware.esx.settings.clusters.Configuration#ExportResult contains the configuration document encoded as JSON.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the cluster is not found in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If there is some other unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***Vapi.Std.Errors.TimedOut***
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn export_config(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::configuration::ExportResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration?action=exportConfig")
                .path(&cluster)
                .json(),
        )
    }

    /// Get the cluster configuration and related metadata. The configuration returned by this API only contains the user-visible configuration properties available for a the cluster.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/configuration`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no commit associated with commit in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        cluster: &str,
        options: &crate::api::esx::settings::clusters::configuration::GetOptions,
    ) -> C::Output<crate::api::esx::settings::clusters::configuration::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/configuration")
                .path(&cluster)
                .query("commit", &options.commit)
                .query("doc_structure", &options.doc_structure)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.2.0__.  Use com.vmware.esx.settings.clusters.configuration.Drafts#Create instead. 
    ///
    /// This API replaces the existing desired configuration of the cluster with the configuration provided in the input parameter document. The API will internally validate the input configuration against the configuration schema derived from the cluster software specification associated with the cluster. If the input configuration document passes validation, then it will be the desired configuration of the cluster. The result will specify whether the input document was import successfully. The result will also list the validation errors in case the import operation failed.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.Modify`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.Modify`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration?action=importConfig&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration_importConfig$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster on which this operation must be performed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// An Esx.Settings.Clusters.Configuration.ImportSpec that contains the new desired configuration for the cluster.
    ///
    ///
    /// ## Returns:
    ///
    /// This output structure of type com.vmware.esx.settings.clusters.Configuration#ImportResult contains the result of this operation.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the cluster is not found in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some other unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn import_config_task(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::configuration::ImportSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration?action=importConfig&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// This API will perform precheck of the desired cluster configuration on each of the hosts in the cluster. The API will check against the desired image schema whether the desired configuration has added any requirements for the host to be put in maintenance mode or to be rebooted. The API will also invoke plugins provided by the configuration owner to detect if the host needs to be put in maintenance mode or to be rebooted. If any host needs to be put in maintenance mode or rebooted, prechecks will be performed at the cluster and host level. The result will specify the validation errors if the desired configuration is not valid on the host. If valid, the result will specify host impact of the desired configuration, and list the configurations that will change on applying the desired configuration. If host impact is maintenance mode or reboot, precheck results will also be specified in the result.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration?action=precheck&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration_precheck$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster on which to perform precheck.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// This output structure of type com.vmware.esx.settings.clusters.Configuration#ClusterPrecheckResult represents results of the impact analysis and precheck executed on each of the hosts for the desired configuration. If the precheck could not be performed on a host, the com.vmware.esx.settings.clusters.Configuration.ClusterPrecheckResult#hostStatus map will contain the reason.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If API is called on a cluster that is not managed by desired configuration management platform.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the cluster is not found in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error***
    ///
    /// ***Vapi.Std.Errors.TimedOut*** If the API timed out before completion.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn precheck_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration?action=precheck&vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.2.0__.  The desired cluster configuration is validated as part of *POST /esx/settings/clusters/{cluster}/configuration?action=checkCompliance* *POST /esx/settings/clusters/{cluster}/configuration?action=precheck* APIs. 
    ///
    /// Check whether the desired cluster configuration is valid.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.ClusterConfiguration.View`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.ClusterConfiguration.View`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/configuration?action=validate&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Configuration_validate$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If API is called on a cluster that is not managed by desired configuration management platform.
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
    pub fn validate_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/configuration?action=validate&vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.DepotOverrides resource provides operations to manage software depots overridden for a given cluster. In general ESX servers reach out to vCenter (VUM) to fetch the metadata and payloads required for lifecycle operations. But in ROBO environments ESX clusters can't (or because of bandwidth requirements shouldn't) reach out to vCenter to fetch payloads and metadata. This resource allows setting cluster level overrides for depots. If any depots are provided for a cluster, then vCenter level depots are not used for that cluster's remediation. These are not synced periodically at vCenter and are only used by ESXs for lifecycle operations.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct DepotOverrides<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> DepotOverrides<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Adds a new depot override to the list of currently configured depot overrides for a given cluster. 
    ///
    ///  __Warning:__ Using HTTP is not secure. Please use HTTPS URLs instead.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/depot-overrides?action=add`
    ///
    /// Operation ID: `Esx.Settings.Clusters.DepotOverrides_add`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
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
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn add(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::depot_overrides::Depot,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/depot-overrides?action=add")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }

    /// Returns the information about currently configured depot overrides for a given cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/depot-overrides`
    ///
    /// Operation ID: `Esx.Settings.Clusters.DepotOverrides_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about currently configured depot overrides for a given cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::depot_overrides::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/depot-overrides")
                .path(&cluster)
                .json(),
        )
    }

    /// Removes a depot override from the list of currently configured depot overrides for a given cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/depot-overrides?action=remove`
    ///
    /// Operation ID: `Esx.Settings.Clusters.DepotOverrides_remove`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Information of the depot override to be removed.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no depot override with given information or no cluster associated with identifier {param.name cluster} in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn remove(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::depot_overrides::Depot,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/depot-overrides?action=remove")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Clusters.InstalledImages resource provides operations to examine the software bundle running on group of ESXi hosts in a cluster
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct InstalledImages<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> InstalledImages<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Extract installed images on all the hosts in the cluster. The API will work irrespective of whether a cluster is managed by single software image or not. If the cluster is not managed by single software image, it will first check the possibility to manage with single software image and if this check is successful then only it will extract the installed images on all the hosts. If the cluster is managed by single software image, it will skip eligibility check and directly extract the installed images on all the hosts.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/installed-images?action=extract&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.InstalledImages_extract$Task`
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
    /// Installed images for the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if the host does not meet the vLCM transition eligibility criteria
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown error. The accompanying error message will give more details about the failure
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn extract_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/installed-images?action=extract&vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }

    /// Returns the last extracted installed Image info.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/installed-images`
    ///
    /// Operation ID: `Esx.Settings.Clusters.InstalledImages_get`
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
    /// last extracted installed images for the cluster
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller is not authorized.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::installed_images::InstalledImageInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/installed-images")
                .path(&cluster)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.Software resource provides operations to manage desired software specification of an ESX cluster.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Software<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Software<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Applies the desired software document associated with the given cluster to hosts within the cluster. 
    ///
    ///  If commit property is set, it implies the minimum commit that the *POST /esx/settings/clusters/{cluster}/software?action=apply* operation should use, however if subsequent commits have been made to the desired state document the apply operation will use the most recent desired state document. The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Write` and `VcIntegrity.lifecycleHealth.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareRemediation.Write` and `VcIntegrity.lifecycleHealth.Read`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/software?action=apply&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software_apply$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Apply specification.
    ///
    ///
    /// ## Returns:
    ///
    /// The result of the *POST /esx/settings/clusters/{cluster}/software?action=apply* operation.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyInDesiredState*** If the cluster is already at specified commit as described in the apply specification.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** If the commit property of spec specifies an invalid commit, or the hosts property of spec specifies an invalid host or a host not part of the cluster, or the cluster is not managed with a single software specification.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** If there is another operation in progress.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or if desired software document is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If there is an unknown internal error or if the EULA has not been accepted. The accompanying error message will give more details about the failure.
    ///
    /// ***Vapi.Std.Errors.TimedOut*** If the operation times out.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn apply_task(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::software::ApplySpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/software?action=apply&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// Runs checks on the cluster before applying the desired software document across all hosts in the cluster. 
    ///
    ///  Checks if all hosts in the cluster are in a good state to be updated with the desired software document. If commit property is set it implies the minimum commit that the check operation should use, however if subsequent commits have been made to the desired state document the check operation will use the most recent desired state document. The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Read` and `VcIntegrity.lifecycleHealth.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareRemediation.Read` and `VcIntegrity.lifecycleHealth.Read`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/software?action=check&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software_check$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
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
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the commit property of spec specifies an invalid commit, or the hosts property of spec specifies an invalid host or a host not part of the cluster.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** If there is another operation in progress or if the commit property of spec specifies a commit that has already been applied.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***Vapi.Std.Errors.TimedOut*** If the operation times out.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn check_task(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::software::CheckSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/software?action=check&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// Exports the desired software specification document and/or image. 
    ///
    ///  This API will not export the solution section of the desired software specification.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/software?action=export`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software_export`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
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
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or if desired software document is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is am unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn export(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::software::ExportSpec,
    ) -> C::Output<::std::collections::BTreeMap<String, String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/software?action=export")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// Returns the complete desired software specification. In case of Single Image Cluster, the specification will contain Default Image In case of Composite Image Cluster, the specification will contain Default Image + Alternative Images
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software_get`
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
    /// Cluster software specification.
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
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::esx::settings::SoftwareInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software")
                .path(&cluster)
                .json(),
        )
    }

    /// Returns the default image. In case of Single Image Cluster, get API result == getDefaultImage API result In case of Composite Image Cluster, this API could be used to get only the Default Image
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software?image=default`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software_getDefaultImage`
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
    /// Cluster software specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get_default_image(&self, cluster: &str) -> C::Output<crate::api::esx::settings::SoftwareInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software?image=default")
                .path(&cluster)
                .json(),
        )
    }

    /// Returns the display name of the software specification in the repository that is assigned to the cluster.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/display-name`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software_getDisplayName`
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
    /// display name of the software specification in the repository that is assigned to cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get_display_name(&self, cluster: &str) -> C::Output<crate::api::esx::settings::clusters::software::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/display-name")
                .path(&cluster)
                .json(),
        )
    }

    /// Scans all the hosts in the cluster against the cluster's desired state. The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/software?action=scan&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software_scan$Task`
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
    /// Compliance result for the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or if desired software document is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn scan_task(&self, cluster: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/software?action=scan&vmw-task=true")
                .path(&cluster)
                .json(),
        )
    }

    /// Stages the desired software document associated with the given cluster to hosts within the cluster. 
    ///
    ///  If commit property is set, it implies the minimum commit that the *POST /esx/settings/clusters/{cluster}/software?action=stage* operation should use, however if subsequent commits have been made to the desired state document the stage operation will use the most recent desired state document. The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareRemediation.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareRemediation.Write`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/software?action=stage&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software_stage$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// stage specification.
    ///
    ///
    /// ## Returns:
    ///
    /// The result of the *POST /esx/settings/clusters/{cluster}/software?action=stage* operation.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the commit property of spec specifies an invalid commit, or the hosts property of spec specifies an invalid host or a host not part of the cluster, or the cluster is not managed with a single software specification.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** If there is another operation in progress.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or if desired software document is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***Vapi.Std.Errors.TimedOut*** If the operation times out.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn stage_task(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::software::StageSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/software?action=stage&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }
}

