// Auto-generated API structs

/// This resource provides operations to update the local compatibility data residing on the vCenter Appliance or to get information about the said data. The information in the data is generic VMware compatibility information for servers and devices.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct CompatibilityData<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> CompatibilityData<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Provides information about the compatibility data located on the vCenter Appliance.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.HardwareCompatibility.Read`.
    ///
    /// `GET /api/esx/hcl/compatibility-data/status`
    ///
    /// Operation ID: `Esx.Hcl.CompatibilityData_get`
    ///
    /// ## Returns:
    ///
    /// Information about the compatibility data.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if there is no compatibility data on the vCenter executing the operation.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceInaccessible*** if the vCenter this API is executed on is not part of the Customer Experience Improvement Program (CEIP).
    ///
    /// ***Vapi.Std.Errors.Error*** If there is some unknown error. The accompanying error message will give more details about the failure.
    pub fn get(&self) -> C::Output<crate::api::esx::hcl::compatibility_data::Status> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/hcl/compatibility-data/status")
                .json(),
        )
    }

    /// Replaces the local compatibility data with the latest version found from VMware official source.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.HardwareCompatibility.Read`.
    ///
    /// `POST /api/esx/hcl/compatibility-data?action=download&vmw-task=true`
    ///
    /// Operation ID: `Esx.Hcl.CompatibilityData_update$Task`
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if there is compatibility data update in progress.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceInaccessible*** if the vCenter this API is executed on is not part of the Customer Experience Improvement Program (CEIP).
    ///
    /// ***Vapi.Std.Errors.Error*** If there is some unknown error. The accompanying error message will give more details about the failure.
    pub fn update_task(&self) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/hcl/compatibility-data?action=download&vmw-task=true")
                .json(),
        )
    }
}

/// This resource provides operations to download information generated from the hardware compatibility feature residing on the vCenter Appliance.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Reports<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Reports<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the location *Esx.Hcl.Reports.Location* information for downloading a compatibility report.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.HardwareCompatibility.Read`.
    ///
    /// `GET /api/esx/hcl/reports/{report}`
    ///
    /// Operation ID: `Esx.Hcl.Reports_get`
    ///
    /// ## Parameters:
    ///
    /// ### report
    /// identifier of hardware compatibility report to be downloaded.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.hcl.resources.CompatibilityReport`.
    ///
    ///
    /// ## Returns:
    ///
    /// Esx.Hcl.Reports.Location schema which includes the URI to file, short lived token and expiry of the token in the *Esx.Hcl.Reports.Location* object.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no report for the given id.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceInaccessible*** if the vCenter this API is executed on is not part of the Customer Experience Improvement Program (CEIP).
    ///
    /// ***Vapi.Std.Errors.Error*** If there is some unknown error. The accompanying error message will give more details about the failure.
    pub fn get(&self, report: &str) -> C::Output<crate::api::esx::hcl::reports::Location> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/hcl/reports/{report}")
                .path(&report)
                .json(),
        )
    }
}

