// Auto-generated API structs

/// The Esx.Settings.Clusters.Vms.LifecycleHooks resource provides operations to read and process VM lifecycle hooks in an ESXi cluster. See *Esx.Settings.Clusters.Vms.LifecycleHookInfo* and *Esx.Settings.Clusters.Vms.LifecycleHookConfig*. 
///
///  VM lifecycle hook workflow: 
///    1. A System VM solution configures hooks for the different lifecycle states of its VMs as part of a desired specification.
///    2. The system starts a deployment of a VM for that solution.
///    3. The VM reaches a lifecycle state for which a hook is configured in the desired specification of the solution.
///    4. The system activates a hook that matches the lifecycle state of the VM and starts waiting for the solution to process this hook. Until the hook is not processed the system does not work actively to reach the desired state of the VM.
///    5. The solution makes the necessary configurations related to the VM.
///    6. The solution marks the hook as processed.
///    7. The system continues working actively to reach the desired specification of the deployment
///
///
///
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LifecycleHooks<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LifecycleHooks<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// All activated hooks that the system is waiting to be processed for a given solution.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.systemVM.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/vms/lifecycle-hooks/{solution}`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Vms.LifecycleHooks_list`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### solution
    /// Identifier of the solution.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.vms.SystemVmSolution`.
    ///
    ///
    /// ## Returns:
    ///
    /// *Esx.Settings.Clusters.Vms.LifecycleHooks.ListResult* that describes the hooks that the system is waiting to be processed by a given solution.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the cluster associated with cluster is not managed by vLCM.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or no solution associated with solution in the cluster.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(
        &self,
        cluster: &str,
        solution: &str,
    ) -> C::Output<crate::api::esx::settings::clusters::vms::lifecycle_hooks::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/vms/lifecycle-hooks/{solution}")
                .path(&cluster)
                .path(&solution)
                .json(),
        )
    }

    /// Marks an activated hook as processed.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.systemVM.Write`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/vms/lifecycle-hooks?action=mark-as-processed`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Vms.LifecycleHooks_markAsProcessed`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Specification for hook processing.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the spec specifies an invalid argument. For example thrown if a VM that is specified within the spec is not present in the system.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** If the cluster associated with cluster is not managed by vLCM.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** If 1) the lifecycleState property of the spec does not match the current lifecycle state of the VM or 2) System VMs are disabled on the cluster via internal ESX Agent Manager (EAM) API (eam.EsxtAgentManager#disable).
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn mark_as_processed(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::vms::lifecycle_hooks::ProcessedHookSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/vms/lifecycle-hooks?action=mark-as-processed")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }

    /// Updates dynamically the desired state specification and applies it for the solution. Dynamically updating the desired state is not supported for ongoing remediation operations that are using ClusterSolutionsApplyFilterSpec#deploymentUnits. 
    ///
    ///  The given *Esx.Settings.Clusters.Vms.LifecycleHooks.DynamicUpdateSpec.vm* is reconfigured by the system to match the selection criteria specified in the given *Esx.Settings.Clusters.Vms.LifecycleHooks.DynamicUpdateSpec.alternative_vm_spec*. 
    ///
    ///  This method can be invoked only when the *Esx.Settings.Clusters.Vms.LifecycleHooks.DynamicUpdateSpec.vm* is in the given *Esx.Settings.Clusters.Vms.LifecycleHooks.DynamicUpdateSpec.lifecycle_state*. 
    ///
    ///  This operation is part of the ongoing remediation operation. Any failures of the dynamic apply will result in failure of the ongoing remediation operation task. 
    ///
    ///  Any failure to apply the given *Esx.Settings.Clusters.Vms.LifecycleHooks.DynamicUpdateSpec* will result in failure of the ongoing remediation with Status#ISSUE and IssueType#VM_LIFECYCLE_HOOK_DYNAMIC_UPDATE_FAILED for the given *Esx.Settings.Clusters.Vms.LifecycleHooks.DynamicUpdateSpec.vm*. 
    ///
    ///  To monitor the outcome use *POST /esx/settings/clusters/{cluster}/vms/solutions?action=check-compliance* method. When the dynamic update is completed, the property *Esx.Settings.Clusters.Vms.LifecycleHookInfo.dynamic_update_processed* is updated to True, for the given *Esx.Settings.Clusters.Vms.LifecycleHooks.DynamicUpdateSpec.lifecycle_state* of the given *Esx.Settings.Clusters.Vms.LifecycleHooks.DynamicUpdateSpec.vm*. 
    ///
    ///  This method does not process the hook for a given Esx.Settings.Clusters.Vms.LifecycleState. Use *POST /esx/settings/clusters/{cluster}/vms/lifecycle-hooks?action=mark-as-processed* method to process the hook. 
    ///
    ///  This method is skipped if the client invokes *POST /esx/settings/clusters/{cluster}/vms/lifecycle-hooks?action=mark-as-processed* method for a given Esx.Settings.Clusters.Vms.LifecycleState. 
    ///
    ///
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/vms/lifecycle-hooks?action=process-dynamic-update`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Vms.LifecycleHooks_processDynamicUpdate`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Specification for dynamic update processing.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the spec specifies an invalid argument. For example thrown if a VM that is specified within the spec is not present in the system.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** If the cluster associated with cluster is not managed by vLCM.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** If there is no ongoing remediation operation for the given cluster and solution.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or no solution associated with solution in the cluster.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn process_dynamic_update(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::vms::lifecycle_hooks::DynamicUpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/vms/lifecycle-hooks?action=process-dynamic-update")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Clusters.Vms.Solutions resource provides operations to manage the desired System VM solution specification of an ESXi cluster.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Solutions<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Solutions<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Applies the current desired solution specification to a given cluster as specified by the *Esx.Settings.Clusters.Vms.Solutions.ApplySpec*. 
    ///
    ///  The runtime state of the applied desired solution specification can be observed using *POST /esx/settings/clusters/{cluster}/vms/solutions?action=check-compliance* operation. 
    ///
    ///  If a solution that is specified within the spec is uninstalled/not present (not present in the cluster's desired state and runtime state) it is omitted from the result. 
    ///
    ///  If a deployment unit that is specified within the spec is uninstalled/not present (not present for any of the solutions specified within the spec) it is omitted from the result.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.systemVM.Write`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/vms/solutions?action=apply&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Vms.Solutions_apply$Task`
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
    /// The result of the apply operation.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***  If the spec specifies an invalid argument. For example thrown if a host that is specified within the spec is not present in the system , or if an apply call is made for a solution in a cluster transition workflow on the source cluster. 
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** If 1) there is another operation in progress for any of the solutions specified within the spec or 2) System VMs are disabled on the cluster via internal ESX Agent Manager (EAM) API (eam.EsxtAgentManager#disable).
    ///
    /// ***Vapi.Std.Errors.Unsupported***  If the cluster associated with cluster is not managed by vLCM.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with the cluster parameter.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn apply_task(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::vms::solutions::ApplySpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/vms/solutions?action=apply&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// Checks compliance of solutions in the cluster against the current desired state. 
    ///
    ///  If a solution that is specified within the filterSpec is uninstalled/not present (not present in the cluster's desired state and runtime state) it is omitted from the result. 
    ///
    ///  If a deployment unit that is specified within the filterSpec is uninstalled/not present (not present for any of the solutions specified within the filterSpec) it is omitted from the result.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.systemVM.Read`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/vms/solutions?action=check-compliance&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Vms.Solutions_checkCompliance$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Filter for checking the compliance status in a cluster.
    ///
    ///
    /// ## Returns:
    ///
    /// The requested compliance status.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***  If the filterSpec specifies an invalid argument. For example thrown if a host that is specified within the filterSpec is not present in the system.
    ///
    /// ***Vapi.Std.Errors.Unsupported***  If the cluster associated with cluster is not managed by vLCM.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with the cluster parameter.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If an internal error occurred. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn check_compliance_task(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::vms::solutions::CheckComplianceFilterSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/vms/solutions?action=check-compliance&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// Deletes the current desired specification of a solution for a given cluster. 
    ///
    ///  The actual uninstallation of the solution is executed after an apply operation that implicitly or explicitly contains the identifier of the deleted solution. Examples: 
    ///    - Explicit: The apply operation is triggered with *Esx.Settings.Clusters.Vms.Solutions.ApplySpec* that contains the identifier of the deleted solution.
    ///    - Implicit: The apply operation is triggered with *Esx.Settings.Clusters.Vms.Solutions.ApplySpec* whose hostSolutions property is missing or `null` or empty. solution.
    ///
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.systemVM.Write`.
    ///
    /// `DELETE /api/esx/settings/clusters/{cluster}/vms/solutions/{solution}?vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Vms.Solutions_delete$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### solution
    /// Identifier of the VM solution.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.vms.SystemVmSolution`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***  If the validation of the cluster desired specification fails. The value of the data property of *Vapi.Std.Errors.Error* contains more information. It is a schema that contains all the properties defined in *Esx.Settings.Clusters.Vms.Solutions.ValidateResult*.
    ///
    /// ***Vapi.Std.Errors.Unsupported***  If the cluster associated with cluster is not managed by vLCM.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or no solution associated with solution in the cluster.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete_task(
        &self,
        cluster: &str,
        solution: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/clusters/{cluster}/vms/solutions/{solution}?vmw-task=true")
                .path(&cluster)
                .path(&solution)
                .json(),
        )
    }

    /// Returns the desired specification of a solution in a given cluster.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.systemVM.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/vms/solutions/{solution}`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Vms.Solutions_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### solution
    /// Identifier of the solution.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.vms.SystemVmSolution`.
    ///
    ///
    /// ## Returns:
    ///
    /// The desired specification of the solution in the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the cluster associated with cluster is not managed by vLCM.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or no solution associated with solution in the cluster.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        cluster: &str,
        solution: &str,
    ) -> C::Output<crate::api::esx::settings::clusters::vms::solutions::SolutionInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/vms/solutions/{solution}")
                .path(&cluster)
                .path(&solution)
                .json(),
        )
    }

    /// Returns the desired specification of given solutions in a given cluster.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.systemVM.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/vms/solutions`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Vms.Solutions_list`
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
    /// The desired specification of solutions in the cluster specified by the filterSpec.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the cluster associated with cluster is not managed by vLCM.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or the filterSpec specifies one or more solutions that are not associated with the cluster.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(
        &self,
        cluster: &str,
        options: &crate::api::esx::settings::clusters::vms::solutions::ListOptions,
    ) -> C::Output<crate::api::esx::settings::clusters::vms::solutions::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/vms/solutions")
                .path(&cluster)
                .query("solutions", &options.solutions)
                .json(),
        )
    }

    /// Sets and overrides the current desired specification for a given solution and cluster. The provided desired specification is validated before that.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.systemVM.Write`.
    ///
    /// `PUT /api/esx/settings/clusters/{cluster}/vms/solutions/{solution}?vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Vms.Solutions_set$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### solution
    /// Identifier of the solution.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.vms.SystemVmSolution`.
    ///
    /// ### body
    /// Solution specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***  If the validation of the solution specification fails. The value of the data property of *Vapi.Std.Errors.Error* contains more information. It is a schema that contains all the properties defined in *Esx.Settings.Clusters.Vms.Solutions.ValidateResult*.
    ///
    /// ***Vapi.Std.Errors.Unsupported***  If the cluster associated with cluster is not managed by vLCM.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set_task(
        &self,
        cluster: &str,
        solution: &str,
        body: &crate::api::esx::settings::clusters::vms::SolutionSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/clusters/{cluster}/vms/solutions/{solution}?vmw-task=true")
                .path(&cluster)
                .path(&solution)
                .body(&body)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.Vms.Transition resource provides operations to manage the transition of a System VM solution desired solution specification.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Transition<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Transition<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Enables an EAM managed solution in vLCM. The solution specification is validated before the enablement is started. 
    ///
    ///  The enablement only transfers ownership of the solution from EAM to LCCM and sets the desired state in LCCM. The new desired state is not applied, the solution system VMs are untouched.  The following happens once the operation is started: 
    ///    - A removal of the corresponding agency in EAM is triggered.
    ///   The following happens once the operation is completed: 
    ///    - The corresponding agency in EAM can no longer be controlled through the EAM API.
    ///    - The management of the desired solution specification can be done only trough vLCM. See *Esx.Settings.Clusters.Vms.Solutions*
    ///
    ///
    ///  Supported only for solutions with deployment type *Esx.Settings.Clusters.Vms.DeploymentType.EVERY_HOST_PINNED*. 
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.systemVM.Write`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/vms/transition/{solution}?action=enable&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Vms.Transition_enable$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### solution
    /// Identifier of the solution.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.vms.SystemVmSolution`.
    ///
    /// ### body
    /// Enablement specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If: 
    ///    - the validation of the cluster desired specification fails. 
    ///    - the solution associated with solution already exists in vLCM for the cluster.
    ///    - the agency associated with the eamAgencyID property exists, but is not in the scope of the cluster. 
    ///   The value of the data property of *Vapi.Std.Errors.Error* contains more information. It is a schema that contains all the properties defined in *Esx.Settings.Clusters.Vms.Transition.ValidationResult*.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** If System VMs are disabled on the cluster via internal ESX Agent Manager (EAM) API (eam.EsxtAgentManager#disable).
    ///
    /// ***Vapi.Std.Errors.Unsupported*** If the cluster associated with cluster is not managed by vLCM.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with the cluster or if there is no EAM agency associated with the eamAgencyID property of the spec in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn enable_task(
        &self,
        cluster: &str,
        solution: &str,
        body: &crate::api::esx::settings::clusters::vms::transition::EnableSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/vms/transition/{solution}?action=enable&vmw-task=true")
                .path(&cluster)
                .path(&solution)
                .body(&body)
                .json(),
        )
    }

    /// Enables multiple EAM managed solutions in vLCM as a single solution. The solution specification is validated before the enablement is started. 
    ///
    ///  The enablement only transfers ownership of the solutions from EAM to LCCM and sets the desired state in LCCM. The new desired state is not applied, the solution system VMs are untouched.  The following happens once the operation is started: 
    ///    - A removal of the corresponding agencies in EAM is triggered.
    ///
    ///
    ///  The following happens once the operation is completed: 
    ///    - The corresponding agencies in EAM can no longer be controlled through the EAM API.
    ///    - The management of the desired solution specification can be done only trough vLCM. See *Esx.Settings.Clusters.Vms.Solutions*
    ///
    ///
    ///
    ///
    ///  Supported only for solutions with deployment type *Esx.Settings.Clusters.Vms.DeploymentType.CLUSTER_VM_SET*. 
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.systemVM.Write`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/vms/transition/{solution}?action=multi-source-enable&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Vms.Transition_multiSourceEnable$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### solution
    /// Identifier of the solution.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.vms.SystemVmSolution`.
    ///
    /// ### body
    /// Enablement specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If: 
    ///    - the validation of the cluster desired specification fails. 
    ///    - the solution associated with solution already exist in vLCM for the cluster.
    ///    - the agencies associated with the eamAgencyIds property exist, but is not in the scope of the cluster. 
    ///   The value of the data property of *Vapi.Std.Errors.Error* contains more information. It is a schema that contains all the properties defined in *Esx.Settings.Clusters.Vms.Transition.ValidationResult*.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** If System VMs are disabled on the cluster via internal ESX Agent Manager (EAM) API (eam.EsxtAgentManager#disable).
    ///
    /// ***Vapi.Std.Errors.Unsupported*** If the cluster associated with cluster is not managed by vLCM.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with the cluster or if there is no EAM agency associated with any of the IDs in eamAgencyIDs property of the spec in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn multi_source_enable_task(
        &self,
        cluster: &str,
        solution: &str,
        body: &crate::api::esx::settings::clusters::vms::transition::MultiSourceEnableSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/vms/transition/{solution}?action=multi-source-enable&vmw-task=true")
                .path(&cluster)
                .path(&solution)
                .body(&body)
                .json(),
        )
    }

    /// Transition a System VM Solution desired state to a target cluster. The solution specification is validated before the transition is started. 
    ///
    ///  The operation only initiates the transition. The target desired state is not applied and the solution system VMs remain untouched. A consecutive *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* operation is needed to complete the transition.  
    ///
    ///  Once the operation is completed: 
    ///    - The desired state for the solution is set to the target cluster.
    ///    - The solution can be managed only on the target cluster.
    ///
    ///
    ///
    ///
    ///  Supported only for solutions with deployment type *Esx.Settings.Clusters.Vms.DeploymentType.CLUSTER_VM_SET*. 
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.systemVM.Write`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/vms/transition/{solution}?action=transition&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Vms.Transition_transition$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the target cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### solution
    /// Identifier of the solution.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.vms.SystemVmSolution`.
    ///
    /// ### body
    /// Transition specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***  If: 
    ///    - the validation of the cluster desired specification fails. 
    ///    - the solution associated with solution does not exists in vLCM for sourceCluster property.
    ///    - the solution associated with solution already exists in vLCM for the new target cluster associated with cluster.
    ///    - the target cluster is not DRS enabled.
    ///   The value of the data property of *Vapi.Std.Errors.Error* contains more information. It is a schema that contains all the properties defined in *Esx.Settings.Clusters.Vms.Transition.ValidationResult*.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  If System VMs are disabled on the cluster via internal ESX Agent Manager (EAM) API (eam.EsxAgentManager#disable).
    ///
    /// ***Vapi.Std.Errors.Unsupported***  If the cluster associated with cluster is not managed by vLCM.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with the cluster or with the *Esx.Settings.Clusters.Vms.Transition.TransitionSpec.source_cluster* part of spec.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is an internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn transition_task(
        &self,
        cluster: &str,
        solution: &str,
        body: &crate::api::esx::settings::clusters::vms::transition::TransitionSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/vms/transition/{solution}?action=transition&vmw-task=true")
                .path(&cluster)
                .path(&solution)
                .body(&body)
                .json(),
        )
    }
}

