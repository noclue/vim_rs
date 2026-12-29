// Auto-generated API structs

/// This resource provides operations to manage hardware hardware compatibility overrides for storage devices.
///
/// This resource was added in __vSphere API 7.0.2.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ComplianceStatus<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ComplianceStatus<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Updates the Compliance status overrides for storage devices in a cluster. This operation also updates the existing *Esx.Settings.Clusters.Software.Reports.CheckResult* if any, based on the device reclassification specified in *Esx.Settings.Clusters.Software.Reports.HardwareCompatibility.StorageDeviceOverrides.ComplianceStatus.UpdateSpec* The storage device categorization based on the compliance status from the last check result will remain the same until a *POST /esx/settings/clusters/{cluster}/software/reports/hardware-compatibility?action=check* operation is invoked.
    ///
    /// This operation was added in __vSphere API 7.0.2.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.HardwareCompatibility.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.HardwareCompatibility.Write`.
    ///
    /// `PATCH /api/esx/settings/clusters/{cluster}/software/reports/hardware-compatibility/storage-device-overrides/compliance-status?vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Reports.HardwareCompatibility.StorageDeviceOverrides.ComplianceStatus_update$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Specification for updating the compliance status overrides for storage devices in a cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if one of the values in the update specification is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no cluster associated with the cluster
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is an unknown error. The accompanying error message will give more details about the failure.
    pub fn update_task(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::software::reports::hardware_compatibility::storage_device_overrides::compliance_status::UpdateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/esx/settings/clusters/{cluster}/software/reports/hardware-compatibility/storage-device-overrides/compliance-status?vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }
}

/// This resource provides operations to manage Broadcom Compatibility Guide (BCG) product overrides for storage devices in a cluster.
///
/// This resource was added in __vSphere API 7.0.2.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct VcgEntries<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> VcgEntries<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Updates the storage device Broadcom Compatibility Guide (BCG) product overrides for a cluster. This operation also updates the existing *Esx.Settings.Clusters.Software.Reports.CheckResult* if any, based on the additional information provided by the vcg product overrides for the devices. The storage device categorization based on the compliance status from the last check result will remain the same until a *POST /esx/settings/clusters/{cluster}/software/reports/hardware-compatibility?action=check* operation is invoked.
    ///
    /// This operation was added in __vSphere API 7.0.2.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.HardwareCompatibility.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.HardwareCompatibility.Write`.
    ///
    /// `PATCH /api/esx/settings/clusters/{cluster}/software/reports/hardware-compatibility/storage-device-overrides/vcg-entries?vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Reports.HardwareCompatibility.StorageDeviceOverrides.VcgEntries_update$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Specification for updating the compatibility overrides for the cluster.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if one of the values in the update specification is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no cluster associated with the cluster
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is an unknown error. The accompanying error message will give more details about the failure.
    pub fn update_task(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::software::reports::hardware_compatibility::storage_device_overrides::vcg_entries::UpdateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/esx/settings/clusters/{cluster}/software/reports/hardware-compatibility/storage-device-overrides/vcg-entries?vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }
}

