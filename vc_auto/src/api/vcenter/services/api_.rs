// Auto-generated API structs

/// The Vcenter.Services.Service resource provides operations to manage a single/set of vCenter Server services.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Service<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Service<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the state of a service.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/services/{service}`
    ///
    /// Operation ID: `Vcenter.Services.Service_get`
    ///
    /// ## Parameters:
    ///
    /// ### service
    /// identifier of the service whose state is being queried.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.services.Service`.
    ///
    ///
    /// ## Returns:
    ///
    /// Service Info structure.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service associated with service does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any other error occurs during the execution of the operation.
    pub fn get(&self, service: &str) -> C::Output<crate::api::vcenter::services::service::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/services/{service}")
                .path(&service)
                .json(),
        )
    }

    /// Lists details of vCenter services.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/vcenter/services`
    ///
    /// Operation ID: `Vcenter.Services.Service_listDetails`
    ///
    /// ## Returns:
    ///
    /// Map of service identifiers to service Info structures.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.vcenter.services.Service`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any error occurs during the execution of the operation.
    pub fn list_details(&self) -> C::Output<::std::collections::BTreeMap<String, crate::api::vcenter::services::service::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/services")
                .json(),
        )
    }

    /// Restarts a service
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/services/{service}?action=restart`
    ///
    /// Operation ID: `Vcenter.Services.Service_restart`
    ///
    /// ## Parameters:
    ///
    /// ### service
    /// identifier of the service to restart
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.services.Service`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the operation is denied in the current state of the service. If a stop or start operation is in progress, issuing a restart operation will lead to this error.
    ///
    /// if a restart operation is issued on a service which has startup type *Vcenter.Services.Service.StartupType.DISABLED*
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service associated with service does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.TimedOut*** if any timeout occurs during the execution of the restart operation.
    ///
    /// ***Vapi.Std.Errors.Error*** if any other error occurs during the execution of the operation.
    pub fn restart(&self, service: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/services/{service}?action=restart")
                .path(&service)
                .empty(),
        )
    }

    /// Starts a service
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/services/{service}?action=start`
    ///
    /// Operation ID: `Vcenter.Services.Service_start`
    ///
    /// ## Parameters:
    ///
    /// ### service
    /// identifier of the service to start
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.services.Service`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the operation is denied in the current state of the service. If a stop or restart operation is in progress, the start operation will not be allowed.
    ///
    /// if start operation is issued on a service which has startup type *Vcenter.Services.Service.StartupType.DISABLED*.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service associated with service does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.TimedOut*** if any timeout occurs during the execution of the start operation. Timeout occurs when the service takes longer than StartTimeout to start.
    ///
    /// ***Vapi.Std.Errors.Error*** if any other error occurs during the execution of the operation.
    pub fn start(&self, service: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/services/{service}?action=start")
                .path(&service)
                .empty(),
        )
    }

    /// Stops a service
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `POST /api/vcenter/services/{service}?action=stop`
    ///
    /// Operation ID: `Vcenter.Services.Service_stop`
    ///
    /// ## Parameters:
    ///
    /// ### service
    /// identifier of the service to stop
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.services.Service`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the operation is denied in the current state of the service. If a stop operation is in progress, issuing another stop operation will lead to this error.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service associated with service does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any other error occurs during the execution of the operation.
    pub fn stop(&self, service: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/services/{service}?action=stop")
                .path(&service)
                .empty(),
        )
    }

    /// Updates the properties of a service.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PATCH /api/vcenter/services/{service}`
    ///
    /// Operation ID: `Vcenter.Services.Service_update`
    ///
    /// ## Parameters:
    ///
    /// ### service
    /// identifier of the service whose properties are being updated.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.services.Service`.
    ///
    /// ### body
    /// Service Update specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the operation is denied in the current state of the service. If a start, stop or restart operation is in progress, update operation will fail with this error.
    ///
    /// if a request to set the *Vcenter.Services.Service.UpdateSpec.startup_type* property of spec to *Vcenter.Services.Service.StartupType.DISABLED* comes in for a service that is not in *Vcenter.Services.Service.State.STOPPED* state.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the service associated with service does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if any other error occurs during the execution of the operation.
    pub fn update(
        &self,
        service: &str,
        body: &crate::api::vcenter::services::service::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/services/{service}")
                .path(&service)
                .body(&body)
                .empty(),
        )
    }
}

