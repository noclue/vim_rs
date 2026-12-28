// Auto-generated API structs

/// The Vcenter.Lcm.Depot.Services resource provides operations to configure external services in a vCenter appliance.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Services<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Services<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gets the *Vcenter.Lcm.Depot.Services.SetSpec* configuration of the external services registered with vCenter appliance. Returns the *Vcenter.Lcm.Depot.Services.SetSpec* containing configuration of external services registered with vCenter appliance.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.View`.
    ///
    /// `GET /api/vcenter/lcm/depot/services`
    ///
    /// Operation ID: `Vcenter.Lcm.Depot.Services_get`
    ///
    /// ## Returns:
    ///
    /// Configuration containing connection and certificate details of external services.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is other error raised. The accompanying error message will give more details about the failure.
    pub fn get(&self) -> C::Output<crate::api::vcenter::lcm::depot::services::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/lcm/depot/services")
                .json(),
        )
    }

    /// Gets the *Vcenter.Lcm.Depot.Services.Service* configuration of the specific external service registered with vCenter appliance. Returns the *Vcenter.Lcm.Depot.Services.Service* if the specific FDS service is configured, otherwise returns NotFound error.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.View`.
    ///
    /// `GET /api/vcenter/lcm/depot/services/{serviceType}`
    ///
    /// Operation ID: `Vcenter.Lcm.Depot.Services_getServiceSpec`
    ///
    /// ## Parameters:
    ///
    /// ### service_type
    /// specific external service type.
    ///
    /// The parameter must be an identifier for the resource type: `SERVICEID`.
    ///
    ///
    /// ## Returns:
    ///
    /// configuration of specific external service registered with vCenter appliance.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: session is not authorized to perform this operation
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: source is not found
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error
    pub fn get_service_spec(&self, service_type: &str) -> C::Output<crate::api::vcenter::lcm::depot::services::Service> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/lcm/depot/services/{serviceType}")
                .path(&service_type)
                .json(),
        )
    }

    /// Configure the external services connection details with vCenter appliance.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcLifecycle.Upgrade`.
    ///
    /// `PUT /api/vcenter/lcm/depot/services`
    ///
    /// Operation ID: `Vcenter.Lcm.Depot.Services_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// SetSpec containing connection and certificate details of external services.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if passed arguments are invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the caller is not authorized.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn set(
        &self,
        body: &crate::api::vcenter::lcm::depot::services::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/lcm/depot/services")
                .body(&body)
                .empty(),
        )
    }
}

