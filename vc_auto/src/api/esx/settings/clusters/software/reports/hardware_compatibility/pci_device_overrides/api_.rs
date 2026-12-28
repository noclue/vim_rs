// Auto-generated API structs

/// This resource provides operations to store and return information about local host hardware provided by the user.
///
/// This resource was added in __vSphere API 7.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct VcgEntries<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> VcgEntries<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Updates a PCI Device's HCL treatment, either driving a particular BCG Proudct ID or overriding compliance status based on user specification
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.HardwareCompatibility.Write`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `VcIntegrity.HardwareCompatibility.Write`.
    ///
    /// `PATCH /api/esx/settings/clusters/{cluster}/software/reports/hardware-compatibility/pci-device-overrides/vcg-entries?vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Clusters.Software.Reports.HardwareCompatibility.PciDeviceOverrides.VcgEntries_update$Task`
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// identifier of the cluster for validity domain of this update
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    /// ### body
    /// Specification for the override(s) to be applied.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if an invalid override is specified
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no cluster with the given id.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** If there is some unknown error. The accompanying error message will give more details about the failure and any possible resolution(s).
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the vCenter this API is executed on is not part of the Customer Experience Improvement Program (CEIP).
    pub fn update_task(
        &self,
        cluster: &str,
        body: &crate::api::esx::settings::clusters::software::reports::hardware_compatibility::pci_device_overrides::vcg_entries::UpdateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/esx/settings/clusters/{cluster}/software/reports/hardware-compatibility/pci-device-overrides/vcg-entries?vmw-task=true")
                .path(&cluster)
                .body(&body)
                .json(),
        )
    }
}

