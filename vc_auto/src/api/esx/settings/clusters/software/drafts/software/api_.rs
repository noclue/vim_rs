// Auto-generated API structs

/// The Esx.Settings.Clusters.Software.Drafts.Software.AddOn resource provides operations to manage the OEM add-on specification in a software draft.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct AddOn<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> AddOn<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Deletes the desired OEM add-on specification in the software draft.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `DELETE /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/add-on`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.AddOn_delete`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/add-on")
                .path(&cluster)
                .path(&draft)
                .empty(),
        )
    }

    /// Returns the OEM add-on specification in a software draft.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/add-on`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.AddOn_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// OEM add-on specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system or no add-on specification is set.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<crate::api::esx::settings::AddOnInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/add-on")
                .path(&cluster)
                .path(&draft)
                .json(),
        )
    }

    /// Sets a new desired OEM add-on specification in the software draft. It will overwrite the existing desired OEM add-on specification if one already exists.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PUT /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/add-on`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.AddOn_set`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### body
    /// AddOn specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        cluster: &str,
        draft: &str,
        body: &crate::api::esx::settings::AddOnSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/add-on")
                .path(&cluster)
                .path(&draft)
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Clusters.Software.Drafts.Software.AlternativeImages resource provides operations to manage the alternative images of the draft.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct AlternativeImages<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> AlternativeImages<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a new alternative image for the given draft.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.AlternativeImages_create`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the draft.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### body
    /// Create spec of the alternative image.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the alternative image.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.esx.settings.image`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn create(
        &self,
        cluster: &str,
        draft: &str,
        body: &crate::api::esx::settings::clusters::software::drafts::software::alternative_images::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images")
                .path(&cluster)
                .path(&draft)
                .body(&body)
                .json(),
        )
    }

    /// Deletes the alternative image for the given draft.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `DELETE /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images/{image}`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.AlternativeImages_delete`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the draft.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### image
    /// Identifier of the alternative image.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.image`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft or no alternative image associated with image in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete(
        &self,
        cluster: &str,
        draft: &str,
        image: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images/{image}")
                .path(&cluster)
                .path(&draft)
                .path(&image)
                .empty(),
        )
    }

    /// Get the alternative image specification for the given draft.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images/{image}`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.AlternativeImages_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the draft.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### image
    /// Identifier of the alternative image.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.image`.
    ///
    ///
    /// ## Returns:
    ///
    /// Alternative Image specification for the given draft.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft or no alternative image associated with image in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        cluster: &str,
        draft: &str,
        image: &str,
    ) -> C::Output<crate::api::esx::settings::AlternativeImageInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images/{image}")
                .path(&cluster)
                .path(&draft)
                .path(&image)
                .json(),
        )
    }

    /// Returns a list of image info of the alternative images in the draft.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.AlternativeImages_list`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the draft.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// ListResult Map of Image ID and Image info of all the alternative images in the draft.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<crate::api::esx::settings::clusters::software::drafts::software::alternative_images::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images")
                .path(&cluster)
                .path(&draft)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.Software.Drafts.Software.BaseImage resource provides operations to manage the base-image specification in a software draft.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct BaseImage<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> BaseImage<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the base-image specification in a software draft.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/base-image`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.BaseImage_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// Base-image specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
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
    ) -> C::Output<crate::api::esx::settings::BaseImageInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/base-image")
                .path(&cluster)
                .path(&draft)
                .json(),
        )
    }

    /// Sets a new desired base-image specification in the software draft. It will overwrite the existing desired base-image specification if one already exists.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PUT /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/base-image`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.BaseImage_set`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### body
    /// Base-image specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        cluster: &str,
        draft: &str,
        body: &crate::api::esx::settings::BaseImageSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/base-image")
                .path(&cluster)
                .path(&draft)
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Clusters.Software.Drafts.Software.Components resource provides operations to manage component specification in a software draft.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Components<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Components<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Deletes the given component from the software draft.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `DELETE /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/components/{component}`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.Components_delete`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### component
    /// Identifier of the component.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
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
        component: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/components/{component}")
                .path(&cluster)
                .path(&draft)
                .path(&component)
                .empty(),
        )
    }

    /// Returns the component version for the given component in the software draft.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/components/{component}`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.Components_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### component
    /// Identifier of the component.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about component version.
    ///
    /// If missing or `null` then version will be chosen based on the constraints in the system.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft or no component associated with component in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        cluster: &str,
        draft: &str,
        component: &str,
    ) -> C::Output<Option<crate::api::esx::settings::ComponentInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/components/{component}")
                .path(&cluster)
                .path(&draft)
                .path(&component)
                .json(),
        )
    }

    /// Returns the components that comprise the software draft.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/components`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.Components_list`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// Map of component version information keyed by the component identifier.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<::std::collections::BTreeMap<String, Option<crate::api::esx::settings::ComponentInfo>>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/components")
                .path(&cluster)
                .path(&draft)
                .json(),
        )
    }

    /// Set the component version for a given component in the software draft. This will overwrite any existing version for the given component.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PUT /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/components/{component}`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.Components_set`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### component
    /// Identifier of the component.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    /// ### body
    /// Component version.
    ///
    /// This property is currently required. In the future,if this property is missing or `null` then version is chosen based on the constraints in the system.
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
    pub fn set(
        &self,
        cluster: &str,
        draft: &str,
        component: &str,
        body: Option<&str>,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/components/{component}")
                .path(&cluster)
                .path(&draft)
                .path(&component)
                .body(&body)
                .empty(),
        )
    }

    /// Updates the list of components in a given draft. This allows set and/or delete of multiple components in a batch operation.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PATCH /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/components`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.Components_update`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### body
    /// Update specification containing list of components to add and/or delete.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn update(
        &self,
        cluster: &str,
        draft: &str,
        body: &crate::api::esx::settings::clusters::software::drafts::software::components::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/components")
                .path(&cluster)
                .path(&draft)
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Clusters.Software.Drafts.Software.EffectiveComponents resource provides operations to manage effective list of components.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct EffectiveComponents<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> EffectiveComponents<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the components that comprise the desired software state of the cluster.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/effective-components`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.EffectiveComponents_list`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// Map of effective components keyed by their identifier.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.esx.settings.component`.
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
    pub fn list(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<::std::collections::BTreeMap<String, crate::api::esx::settings::EffectiveComponentInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/effective-components")
                .path(&cluster)
                .path(&draft)
                .json(),
        )
    }

    /// Returns the list of all the effective components. Pass the param "with-removed-components" to get even the removed components.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/effective-components?with-removed-components`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.EffectiveComponents_listWithRemovedComponents`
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
    ///
    /// ## Returns:
    ///
    /// Map of effective components keyed by their identifier.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: Error!
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no such cluster cluster in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list_with_removed_components(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<::std::collections::BTreeMap<String, crate::api::esx::settings::EffectiveComponentInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/effective-components?with-removed-components")
                .path(&cluster)
                .path(&draft)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.Software.Drafts.Software.HardwareSupport resource provides operations to manage a cluster's Hardware Support Package (HSP) configuration in working copy documents.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct HardwareSupport<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> HardwareSupport<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Deletes a given cluster's working copy document Hardware Support Package (HSP) configuration.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `DELETE /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/hardware-support`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.HardwareSupport_delete`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of image working copy document being updated
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster named cluster, no working copy document draft in the system, or no Hardware Support Package (HSP) configured as part of the working copy document.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/hardware-support")
                .path(&cluster)
                .path(&draft)
                .empty(),
        )
    }

    /// Returns a given cluster's working copy document Hardware Support Package (HSP) configuration.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/hardware-support`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.HardwareSupport_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of image working copy document being updated
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// Hardware Support Package (HSP) configured for use
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster named cluster, no working copy document draft in the system, or no Hardware Support Package (HSP) configured as part of the working copy document.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<crate::api::esx::settings::HardwareSupportInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/hardware-support")
                .path(&cluster)
                .path(&draft)
                .json(),
        )
    }

    /// Replaces a given cluster's working copy document Hardware Support Package (HSP) configuration.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PUT /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/hardware-support`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.HardwareSupport_set`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier for the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of image working copy document being updated
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### body
    /// new Hardware Support Package (HSP) configuration for the cluster
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: Error!
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster named cluster, no working copy document draft in the system, or no Hardware Support Package (HSP) configured as part of the working copy document.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        cluster: &str,
        draft: &str,
        body: &crate::api::esx::settings::HardwareSupportSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/hardware-support")
                .path(&cluster)
                .path(&draft)
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Clusters.Software.Drafts.Software.RemovedComponents resource provides operations to manage removal of components in a software draft.
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct RemovedComponents<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> RemovedComponents<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Deletes the given component from the removed components section of the software draft.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `DELETE /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/removed-components/{component}`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.RemovedComponents_delete`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### component
    /// Identifier of the component.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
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
        component: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/removed-components/{component}")
                .path(&cluster)
                .path(&draft)
                .path(&component)
                .empty(),
        )
    }

    /// Returns the component information for the given removed component in the software draft.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/removed-components/{component}`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.RemovedComponents_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### component
    /// Identifier of the component.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about component version.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft or no component associated with component in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        cluster: &str,
        draft: &str,
        component: &str,
    ) -> C::Output<Option<crate::api::esx::settings::ComponentInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/removed-components/{component}")
                .path(&cluster)
                .path(&draft)
                .path(&component)
                .json(),
        )
    }

    /// Returns the components that comprise the removed components section of the software draft.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/removed-components`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.RemovedComponents_list`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// Map of component information keyed by the component identifier.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(
        &self,
        cluster: &str,
        draft: &str,
    ) -> C::Output<::std::collections::BTreeMap<String, Option<crate::api::esx::settings::ComponentInfo>>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/removed-components")
                .path(&cluster)
                .path(&draft)
                .json(),
        )
    }

    /// Set the component to be removed in the software draft.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PUT /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/removed-components/{component}`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.RemovedComponents_set`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### component
    /// Identifier of the component.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.component`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        cluster: &str,
        draft: &str,
        component: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/removed-components/{component}")
                .path(&cluster)
                .path(&draft)
                .path(&component)
                .empty(),
        )
    }
}

