// Auto-generated API structs

/// The Esx.Settings.Clusters.Software.AlternativeImages.DisplayName resource provides operations to manage the display name of the alternative image.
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
    /// `GET /api/esx/settings/clusters/{cluster}/software/alternative-images/{image}/display-name`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.AlternativeImages.DisplayName_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### image
    /// Identifier of the alternative image.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.image`.
    ///
    ///
    /// ## Returns:
    ///
    /// Display name of the alternative image.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no image associated with image in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        cluster: &str,
        image: &str,
    ) -> C::Output<crate::api::esx::settings::clusters::software::alternative_images::display_name::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/alternative-images/{image}/display-name")
                .path(&cluster)
                .path(&image)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.Software.AlternativeImages.SelectionCriteria resource provides operations to manage the selection criteria of the alternative image.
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
    /// `GET /api/esx/settings/clusters/{cluster}/software/alternative-images/{image}/selection-criteria`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.AlternativeImages.SelectionCriteria_get`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The cluster identifier.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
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
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster or no draft associated with image in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        cluster: &str,
        image: &str,
    ) -> C::Output<crate::api::esx::settings::ImageSelectionInfo> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/clusters/{cluster}/software/alternative-images/{image}/selection-criteria")
                .path(&cluster)
                .path(&image)
                .json(),
        )
    }
}

/// The Esx.Settings.Clusters.Software.AlternativeImages.Software resource provides operations to manage the desired software specification of the alternative image.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Software<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Software<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Exports the desired software specification document and/or offline bundle and/or iso for the given alternative image. 
    ///
    ///  This API will not export the solution section of the desired software specification.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `POST /api/esx/settings/clusters/{cluster}/software/alternative-images/{image}/software?action=export`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.AlternativeImages.Software_export`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### image
    /// Identifier of the alternative image.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.image`.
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
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no cluster associated with cluster in the system or if desired software document is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is am unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn export(
        &self,
        cluster: &str,
        image: &str,
        body: &crate::api::esx::settings::clusters::software::alternative_images::software::ExportSpec,
    ) -> C::Output<::std::collections::BTreeMap<String, String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/clusters/{cluster}/software/alternative-images/{image}/software?action=export")
                .path(&cluster)
                .path(&image)
                .body(&body)
                .json(),
        )
    }
}

