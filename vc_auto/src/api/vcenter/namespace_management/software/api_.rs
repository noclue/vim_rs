// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 9.1.0.0__.  Use the *Vcenter.NamespaceManagement.Software.Supervisors.Upgrades* service instead. 
///
/// The Vcenter.NamespaceManagement.Software.Clusters resource provides operations to upgrade the vSphere clusters.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Clusters<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Clusters<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Returns upgrade related information of a specific cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/software/clusters/{cluster}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Software.Clusters_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster which will be upgraded.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the upgrade of the specified WCP enabled cluster.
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
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn get(&self, cluster: &str) -> C::Output<crate::api::vcenter::namespace_management::software::clusters::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/software/clusters/{cluster}")
                .path(&cluster)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Returns upgrade related information about all WCP enabled clusters.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `GET /api/vcenter/namespace-management/software/clusters`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Software.Clusters_list`
    ///
    /// ## Returns:
    ///
    /// List of upgrade summary of all WCP enabled clusters.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::namespace_management::software::clusters::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/software/clusters")
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Upgrade the cluster to a specific version. This operation upgrades the components on control plane VMs and worker plane hosts based on the selected version. Before upgrading, this operation performs pre-checks and sets the evaluation response in Info.UpgradeStatus.messages with various Message.Severity levels. Depending on the severity, the upgrade may or may not proceed beyond prechecks. Here is a list of severities and corresponding behavior: - ERROR: Upgrade does not proceed beyond precheck operation - WARNING: Upgrade proceeds beyond precheck operation only if UpgradeSpec.ignorePrecheckWarnings is set to true - INFO: Upgrade proceeds beyond precheck operation uninterrupted
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Namespaces.Upgrade`.
    ///
    /// `POST /api/vcenter/namespace-management/software/clusters/{cluster}?action=upgrade`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Software.Clusters_upgrade`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster which will be upgraded.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Specification for upgrading the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: if pre-check failed of the cluster.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Upgrade privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if cluster could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn upgrade(
        &self,
        cluster: &str,
        body: &crate::api::vcenter::namespace_management::software::clusters::UpgradeSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/software/clusters/{cluster}?action=upgrade")
                .path(&cluster)
                .body(&body)
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.1.0.0__.
    ///
    /// Upgrade a set of clusters to its corresponding specific version.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Anonymous`.
    ///
    /// `POST /api/vcenter/namespace-management/software/clusters?action=upgradeMultiple`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Software.Clusters_upgradeMultiple`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specifications for upgrading selected clusters.
    ///
    /// The key in the parameter map must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Pre-check result when invoking upgrade for each cluster.
    ///
    /// The key in the response map will be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Upgrade privilege on all specified clusters.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    #[deprecated]
    pub fn upgrade_multiple(
        &self,
        body: &::std::collections::BTreeMap<String, crate::api::vcenter::namespace_management::software::clusters::UpgradeSpec>,
    ) -> C::Output<::std::collections::BTreeMap<String, crate::api::vcenter::namespace_management::software::clusters::Result>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/software/clusters?action=upgradeMultiple")
                .body(&body)
                .json(),
        )
    }
}

