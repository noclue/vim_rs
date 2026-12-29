// Auto-generated API structs

/// The Vcenter.Lcm.Deployment.MigrationUpgrade.PlannedDowntime resource provides operations to get information about planned downtime during migration-based upgrade for the vCenter.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct PlannedDowntime<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> PlannedDowntime<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Shows expectations about planned downtime in the next "duration" minutes. If an upgrade is scheduled and the schedule falls within the requested timeframe, the answer is *Vcenter.Lcm.Deployment.MigrationUpgrade.PlannedDowntime.Expected.YES*. If no planned downtime is expected in the requested timeframe - the answer is *Vcenter.Lcm.Deployment.MigrationUpgrade.PlannedDowntime.Expected.NO*. If there is no schedule, but an upgrade is ongoing, it depends on what phase the upgrade has reached - up to *Vcenter.Lcm.Deployment.MigrationUpgrade.Status.State.STAGING* the service will compare against a predetermined amount of minutes to answer. If *Vcenter.Lcm.Deployment.MigrationUpgrade.Status.State.PREPARING* state has started, the answer would be *Vcenter.Lcm.Deployment.MigrationUpgrade.PlannedDowntime.Expected.UNKNOWN*, as switchover can happen anytime now.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// `GET /api/vcenter/lcm/deployment/migration-upgrade/planned-downtime`
    ///
    /// Operation ID: `Vcenter.Lcm.Deployment.MigrationUpgrade.PlannedDowntime_get`
    ///
    /// ## Parameters:
    ///
    /// ### duration
    /// number of minutes to check from current moment
    ///
    ///
    /// ## Returns:
    ///
    /// Info contains information about the planned downtime expectations.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is other error raised as part of the upgrade process. The accompanying error message will give more details about the failure.
    pub fn get(&self, duration: i64) -> C::Output<crate::api::vcenter::lcm::deployment::migration_upgrade::planned_downtime::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/lcm/deployment/migration-upgrade/planned-downtime")
                .query("duration", &duration)
                .json(),
        )
    }
}

/// The Vcenter.Lcm.Deployment.MigrationUpgrade.Status resource provides operations to retrieve the status information about the vCenter Appliance upgrade. 
///
///  The vCenter upgrade API is recommended to be used via the "/lcm/api" and "/lcm/rest" endpoints and not via the "/api" endpoint. The "/lcm/api" and "/lcm/rest" endpoints work correctly on any supported source version, allowing monitoring and controlling the upgrade even during the upgrade's switchover. In contrast, the "/api" endpoint has certain limitations and does not work on all of the older supported source vCenter versions and during the upgrade's switchover.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Status<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Status<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the current status of the vCenter migration upgrade.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.View`.
    ///
    /// `GET /api/vcenter/lcm/deployment/migration-upgrade/status`
    ///
    /// Operation ID: `Vcenter.Lcm.Deployment.MigrationUpgrade.Status_get`
    ///
    /// ## Returns:
    ///
    /// Info structure containing the status information about the vCenter upgrade.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is other error raised as part of the status call. The accompanying error message will give more details about the failure.
    pub fn get(&self) -> C::Output<crate::api::vcenter::lcm::deployment::migration_upgrade::status::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/lcm/deployment/migration-upgrade/status")
                .json(),
        )
    }
}

