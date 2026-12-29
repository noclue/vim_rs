// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vcenter trusted infrastructure. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Os.Esx.BaseImages resource provides operations to manage trusted instances of ESX software on a cluster level.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct BaseImages<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> BaseImages<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Remove a trusted ESX base image of each ESX in the cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ConfigureHostMetadata`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `DELETE /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/os/esx/base-images/{version}?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Os.Esx.BaseImages_delete$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The id of the cluster on which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### version
    /// The ESX base image version.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.trust_authority_clusters.attestation.os.esx.BaseImage`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the version is invalid or the cluster id is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the version or cluster is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn delete_task(
        &self,
        cluster: &str,
        version: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/os/esx/base-images/{version}?vmw-task=true")
                .path(&cluster)
                .path(&version)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Get the trusted ESX base version details.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.RetrieveHostMetadata`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/os/esx/base-images/{version}?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Os.Esx.BaseImages_get$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The id of the cluster on which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### version
    /// The ESX base image version.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.trust_authority_clusters.attestation.os.esx.BaseImage`.
    ///
    ///
    /// ## Returns:
    ///
    /// The version info
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the version is invalid or the cluster id is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the version or cluster is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn get_task(
        &self,
        cluster: &str,
        version: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/os/esx/base-images/{version}?vmw-task=true")
                .path(&cluster)
                .path(&version)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Import ESX metadata as a new trusted base image to each host in the cluster. 
    ///
    ///  Import a boot_imgdb.tgz file which contains metadata that describes a trusted ESX base image. A boot_imgdb.tgz file can be downloaded from a representative host.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ConfigureHostMetadata`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `POST /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/os/esx/base-images?action=import-from-imgdb&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Os.Esx.BaseImages_importFromImgdb$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The id of the cluster on which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// ESX metadata on a cluster level.
    ///
    ///
    /// ## Returns:
    ///
    /// The imported imgdb version identifier.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.trust_authority_clusters.attestation.os.esx.BaseImage`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if ESX metadata for the same version has already been added.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the imgdb is invalid or cluster id is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the cluster is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn import_from_imgdb_task(
        &self,
        cluster: &str,
        body: &crate::api::support_::Base64Bytes,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/os/esx/base-images?action=import-from-imgdb&vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Return a list of trusted ESX base images.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.RetrieveHostMetadata`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `System.View`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/os/esx/base-images?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.TrustAuthorityClusters.Attestation.Os.Esx.BaseImages_list$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The id of the cluster on which the operation will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// A list of configured trusted ESX base images.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the cluster id is empty.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the cluster is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn list_task(
        &self,
        cluster: &str,
        options: &crate::api::vcenter::trusted_infrastructure::trust_authority_clusters::attestation::os::esx::base_images::ListTaskOptions,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/trust-authority-clusters/{cluster}/attestation/os/esx/base-images?vmw-task=true")
                .path(&cluster)
                .query("version", &options.version)
                .query("display_name", &options.display_name)
                .query("health", &options.health)
                .json(),
        )
    }
}

