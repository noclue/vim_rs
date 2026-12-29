// Auto-generated API structs

/// Appliance.Tls.Profiles resource provides operations APIs to list the details of available standard TLS Profiles.
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Profiles<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Profiles<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Gets the TLS parameters of a particular profile.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// `GET /api/appliance/tls/profiles/{profile}`
    ///
    /// Operation ID: `Appliance.Tls.Profiles_get`
    ///
    /// ## Parameters:
    ///
    /// ### profile
    /// Name of the TLS Profile for which the info is needed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.tls.profiles`.
    ///
    ///
    /// ## Returns:
    ///
    /// The TLS parameters of the passed profile.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not authorized. User needs to have operator privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn get(&self, profile: &str) -> C::Output<crate::api::appliance::tls::profiles::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/tls/profiles/{profile}")
                .path(&profile)
                .json(),
        )
    }

    /// Gets the list of all the available standard TLS Profiles and their configuration.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// `GET /api/appliance/tls/profiles`
    ///
    /// Operation ID: `Appliance.Tls.Profiles_list`
    ///
    /// ## Returns:
    ///
    /// The list of all standard TLS Profiles and their configuration.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the session is not authenticated
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user is not authorized. User needs to have operator privileges.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is some unknown internal error. The accompanying error message will give more details about the failure.
    pub fn list(&self) -> C::Output<crate::api::appliance::tls::profiles::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/tls/profiles")
                .json(),
        )
    }
}

