// Auto-generated API structs

/// The Esx.Settings.Clusters.Software.Drafts.Software.AlternativeImages.DisplayName resource provides operations to manage the display name of the alternative image.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct DisplayName<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> DisplayName<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the display name of the alternative image.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images/{image}/display-name`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.AlternativeImages.DisplayName_get`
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
    /// Info Display name info of the alternative image.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft or no image associated with image in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        cluster: &str,
        draft: &str,
        image: &str,
    ) -> C::Output<crate::api::esx::settings::clusters::software::drafts::software::alternative_images::display_name::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images/{image}/display-name")
                .path(&cluster)
                .path(&draft)
                .path(&image)
                .json(),
        )
    }

    /// Sets the display name of the alternative image.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PUT /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images/{image}/display-name`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.AlternativeImages.DisplayName_set`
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
    /// ### body
    /// Display name spec of the alternative image.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with draft or no image associated with image in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        cluster: &str,
        draft: &str,
        image: &str,
        body: &crate::api::esx::settings::clusters::software::drafts::software::alternative_images::display_name::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images/{image}/display-name")
                .path(&cluster)
                .path(&draft)
                .path(&image)
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Clusters.Software.Drafts.Software.AlternativeImages.SelectionCriteria resource provides operations to configure the selection criteria of the alternative image.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SelectionCriteria<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SelectionCriteria<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the selection criteria of the alternative image.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images/{image}/selection-criteria`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.AlternativeImages.SelectionCriteria_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster identifier.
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
    /// Selection criteria of the alternative image.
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
    ) -> C::Output<crate::api::esx::settings::ImageSelectionInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images/{image}/selection-criteria")
                .path(&cluster)
                .path(&draft)
                .path(&image)
                .json(),
        )
    }

    /// Sets the selection criteria of the alternative image.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PUT /api/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images/{image}/selection-criteria`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Drafts.Software.AlternativeImages.SelectionCriteria_set`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster identifier.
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
    /// ### body
    /// Selection criteria that needs to be configured.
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
    pub fn set(
        &self,
        cluster: &str,
        draft: &str,
        image: &str,
        body: &crate::api::esx::settings::ImageSelectionSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/clusters/{cluster}/software/drafts/{draft}/software/alternative-images/{image}/selection-criteria")
                .path(&cluster)
                .path(&draft)
                .path(&image)
                .body(&body)
                .empty(),
        )
    }
}

