// Auto-generated API structs

/// The Vcenter.Lcm.Update.Pending resource provides operation for listing pending minor or major updates of vCenter Server.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Pending<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Pending<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gets detailed update information.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.View`.
    ///
    /// `GET /api/vcenter/lcm/update/pending/{version}`
    ///
    /// Operation ID: `Vcenter.Lcm.Update.Pending_get`
    ///
    /// ## Parameters:
    ///
    /// ### version
    /// A version identified the update
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.lcm.update.pending`.
    ///
    ///
    /// ## Returns:
    ///
    /// A detailed information about the particular vCenter patch/update
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no pending update assosiated with the version in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is some unknown internal error. The accompanying error message will give more details about the error.
    pub fn get(&self, version: &str) -> C::Output<crate::api::vcenter::lcm::update::pending::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/lcm/update/pending/{version}")
                .path(&version)
                .json(),
        )
    }

    /// Lists all available minor and major updates.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.View`.
    ///
    /// `GET /api/vcenter/lcm/update/pending`
    ///
    /// Operation ID: `Vcenter.Lcm.Update.Pending_list`
    ///
    /// ## Returns:
    ///
    /// Information about the pending patch/updates for the given vCenter server
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is some unknown internal error. The accompanying error message will give more details about the error.
    pub fn list(&self) -> C::Output<crate::api::vcenter::lcm::update::pending::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/lcm/update/pending")
                .json(),
        )
    }
}

/// The Vcenter.Lcm.Update.PrecheckReport resource generates precheck report for a vCenter Server instance against a target update version.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct PrecheckReport<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> PrecheckReport<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a vCenter Server pre-update compatibility check report for the pending update version. The report can be exported and downloaded in CSV format. 
    ///
    ///  The result of this operation can be queried by calling the *GET /cis/tasks/{task}* operation where task is the response of this operation.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.View`.
    ///
    /// `POST /api/vcenter/lcm/update/pending/{version}/precheck-report?vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Lcm.Update.PrecheckReport_create$Task`
    ///
    /// ## Parameters:
    ///
    /// ### version
    /// Pending update version for which pre-update compatibility check will be executed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.lcm.update.pending`.
    ///
    ///
    /// ## Returns:
    ///
    /// The precheck report, which contains a link to download the CSV report as well
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if a precheck is already in progress.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no pending update assosiated with the version in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is some unknown internal error. The accompanying error message will give more details about the error.
    pub fn create_task(&self, version: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/lcm/update/pending/{version}/precheck-report?vmw-task=true")
                .path(&version)
                .json(),
        )
    }
}

