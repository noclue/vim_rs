// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 9.0.0.0__.
///
/// Appliance.Infraprofile.Configs resource provides operations to manage desired configuration specification of an appliance.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Configs<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Configs<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// Exports the desired profile specification.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Infraprofile.Read`.
    ///
    /// `POST /api/appliance/infraprofile/configs?action=export`
    ///
    /// Operation ID: `Appliance.Infraprofile.Configs_export`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// information to export the profile.
    ///
    ///
    /// ## Returns:
    ///
    /// Configuration specification JSON in string format.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no profile associated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    #[deprecated]
    pub fn export(
        &self,
        body: Option<&crate::api::appliance::infraprofile::configs::ProfilesSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/infraprofile/configs?action=export")
                .body(&body)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// Imports the desired profile specification.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Infraprofile.Write`.
    ///
    /// `POST /api/appliance/infraprofile/configs?action=import&vmw-task=true`
    ///
    /// Operation ID: `Appliance.Infraprofile.Configs_importProfile$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// information to import the profile.
    ///
    ///
    /// ## Returns:
    ///
    /// Import version.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: If there is another operation in progress.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no profile associated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn import_profile_task(
        &self,
        body: &crate::api::appliance::infraprofile::configs::ImportProfileSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/infraprofile/configs?action=import&vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// List all the profiles which are registered.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Infraprofile.Read`.
    ///
    /// `GET /api/appliance/infraprofile/configs`
    ///
    /// Operation ID: `Appliance.Infraprofile.Configs_list`
    ///
    /// ## Returns:
    ///
    /// List of profiles with description are registered.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    #[deprecated]
    pub fn list(&self) -> C::Output<Vec<crate::api::appliance::infraprofile::configs::ProfileInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/infraprofile/configs")
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 9.0.0.0__.
    ///
    /// Validates the desired profile specification.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Infraprofile.Write`.
    ///
    /// `POST /api/appliance/infraprofile/configs?action=validate&vmw-task=true`
    ///
    /// Operation ID: `Appliance.Infraprofile.Configs_validate$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// information to validate the profile.
    ///
    ///
    /// ## Returns:
    ///
    /// Result of validation.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no profile associated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn validate_task(
        &self,
        body: &crate::api::appliance::infraprofile::configs::ImportProfileSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/appliance/infraprofile/configs?action=validate&vmw-task=true")
                .body(&body)
                .json(),
        )
    }
}

