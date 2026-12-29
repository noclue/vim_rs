// Auto-generated API structs

/// Appliance.Tls.ManualParameters.Global resource provides operations APIs to configure manual/custom TLS parameters.
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Global<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Global<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gets the current custom/manual global TLS parameters configured in the appliance.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// `GET /api/appliance/tls/manual-parameters/global`
    ///
    /// Operation ID: `Appliance.Tls.ManualParameters.Global_get`
    ///
    /// ## Returns:
    ///
    /// The current protocol version, ciphers, and other TLS parameters.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not authorized. User needs to have operator privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn get(&self) -> C::Output<crate::api::appliance::tls::manual_parameters::global::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/tls/manual-parameters/global")
                .json(),
        )
    }

    /// Sets manual/custom TLS parameters globally in the appliance. The result of this operation can be queried by calling the cis/tasks/{task-id} with the task-id in the response of this call. In case of a VCHA enabled cluster, setting a profile expects the VCHA cluster to be healthy and in maintenance or disabled mode before proceeding with the operation.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `PUT /api/appliance/tls/manual-parameters/global?vmw-task=true`
    ///
    /// Operation ID: `Appliance.Tls.ManualParameters.Global_set$Task`
    ///
    /// ## Parameters:
    ///
    /// ### spec
    /// The Appliance.Tls.ManualParameters.Global.SetSpecEx schema contains the parameters for the custom TLS Profile which shall be applied to the appliance.
    ///
    /// This schema was added in __vSphere API 9.0.0.0__.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the passed ciphers, curves and protocol version is either empty or not valid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not authorized. User needs to have superAdministrator privileges to perform this operation.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn set_task(
        &self,
        spec: &crate::api::appliance::tls::manual_parameters::global::SetSpecEx,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/tls/manual-parameters/global?vmw-task=true")
                .field("spec", &spec)
                .json(),
        )
    }
}

/// Appliance.Tls.ManualParameters.Services resource provides operations APIs to configure manual/custom TLS parameters for a specific service.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Services<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Services<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Deletes manual/custom TLS parameters for a specific service. In case of a VCHA enabled cluster, deleting a profile expects the VCHA cluster to be healthy and in maintenance or disabled mode before proceeding with the operation.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `DELETE /api/appliance/tls/manual-parameters/services/{service}?vmw-task=true`
    ///
    /// Operation ID: `Appliance.Tls.ManualParameters.Services_delete$Task`
    ///
    /// ## Parameters:
    ///
    /// ### service
    /// for which the configured TLS parameters has to be deleted.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.tls.manual_parameters.services`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not authorized. User needs to have superAdministrator privileges to perform this operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the service is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn delete_task(&self, service: &str) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/appliance/tls/manual-parameters/services/{service}?vmw-task=true")
                .path(&service)
                .json(),
        )
    }

    /// Gets the current TLS parameters configured for a specific service.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `GET /api/appliance/tls/manual-parameters/services/{service}`
    ///
    /// Operation ID: `Appliance.Tls.ManualParameters.Services_get`
    ///
    /// ## Parameters:
    ///
    /// ### service
    /// for which the current TLS parameters has to be fetched.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.tls.manual_parameters.services`.
    ///
    ///
    /// ## Returns:
    ///
    /// the current TLS parameters configured for the passed service.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not authorized. User needs to have operator privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the service is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn get(&self, service: &str) -> C::Output<crate::api::appliance::tls::manual_parameters::services::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/tls/manual-parameters/services/{service}")
                .path(&service)
                .json(),
        )
    }

    /// Gets the list of all the available services integrated with TLS Profiles and its configurations.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `GET /api/appliance/tls/manual-parameters/services`
    ///
    /// Operation ID: `Appliance.Tls.ManualParameters.Services_list`
    ///
    /// ## Returns:
    ///
    /// The list of all services integrated with TLS Profiles and its configurations.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not authorized. User needs to have operator privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn list(&self) -> C::Output<crate::api::appliance::tls::manual_parameters::services::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/tls/manual-parameters/services")
                .json(),
        )
    }

    /// Sets manual/custom TLS parameters for a specific service. In case of a VCHA enabled cluster, setting a profile expects the VCHA cluster to be healthy and in maintenance or disabled mode before proceeding with the operation.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `PUT /api/appliance/tls/manual-parameters/services/{service}?vmw-task=true`
    ///
    /// Operation ID: `Appliance.Tls.ManualParameters.Services_set$Task`
    ///
    /// ## Parameters:
    ///
    /// ### service
    /// for which the configured TLS parameters has to be set.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.tls.manual_parameters.services`.
    ///
    /// ### spec
    /// The Appliance.Tls.ManualParameters.Services.SetSpec schema contains the information about the TLS parameters.
    ///
    /// This schema was added in __vSphere API 9.0.0.0__.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the passed ciphers, curves and protocol version is either empty or not valid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not authorized. User needs to have superAdministrator privileges to perform this operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the service is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn set_task(
        &self,
        service: &str,
        spec: &crate::api::appliance::tls::manual_parameters::services::SetSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/tls/manual-parameters/services/{service}?vmw-task=true")
                .path(&service)
                .field("spec", &spec)
                .json(),
        )
    }
}

