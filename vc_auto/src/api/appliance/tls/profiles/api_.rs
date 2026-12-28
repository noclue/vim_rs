// Auto-generated API structs

/// Appliance.Tls.Profiles.Global resource provides operations APIs to configure standard TLS profile. 
///
///  This is a profile based management for TLS usage on vCenter and the interface is for managing standard/built-in profiles globally in the appliance.
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Global<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Global<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gets the name of the current TLS Profile configured globally.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// `GET /api/appliance/tls/profiles/global`
    ///
    /// Operation ID: `Appliance.Tls.Profiles.Global_get`
    ///
    /// ## Returns:
    ///
    /// the name of the current global TLS Profile.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not authorized. User needs to have operator privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn get(&self) -> C::Output<crate::api::appliance::tls::profiles::global::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/tls/profiles/global")
                .json(),
        )
    }

    /// Sets any one of the standard profiles globally in the appliance. The result of this operation can be queried by calling the cis/tasks/{task-id} with the task-id in the response of this call. In case of a VCHA enabled cluster, setting a profile expects the VCHA cluster to be healthy and in maintenance or disabled mode before proceeding with the operation.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// `PUT /api/appliance/tls/profiles/global?vmw-task=true`
    ///
    /// Operation ID: `Appliance.Tls.Profiles.Global_set$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Defines the name of the standard profile to be configured.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not authorized. User needs to have superAdministrator privileges to perform this operation.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is some unknown internal error. appropriate error in case of VCHA enabled cluster if VCHA is not healthy or if it is in enabled state. The accompanying error message will give more details about the failure.
    pub fn set_task(
        &self,
        body: &crate::api::appliance::tls::profiles::global::SetSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/tls/profiles/global?vmw-task=true")
                .body(&body)
                .json(),
        )
    }
}

