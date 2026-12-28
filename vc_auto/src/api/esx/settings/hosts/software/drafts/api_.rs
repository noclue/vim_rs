// Auto-generated API structs

/// The Esx.Settings.Hosts.Software.Drafts.DisplayName resource provides operations to manage the display name in a host draft.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct DisplayName<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> DisplayName<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the display name of the software draft.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/settings/hosts/{host}/software/drafts/{draft}/display-name`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.DisplayName_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the software draft.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    ///
    /// ## Returns:
    ///
    /// display name of the Software Draft.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(
        &self,
        host: &str,
        draft: &str,
    ) -> C::Output<crate::api::esx::settings::hosts::software::drafts::display_name::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/hosts/{host}/software/drafts/{draft}/display-name")
                .path(&host)
                .path(&draft)
                .json(),
        )
    }

    /// Sets a new display name in the software draft. It will overwrite the existing name if one already exists.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Write`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Write`.
    ///
    /// `PUT /api/esx/settings/hosts/{host}/software/drafts/{draft}/display-name`
    ///
    /// Operation ID: `Esx.Settings.Hosts.Software.Drafts.DisplayName_set`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### draft
    /// Identifier of the working copy document.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.draft`.
    ///
    /// ### body
    /// Display name specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Unsupported***: If the host is not a vLCM managed standalone host.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the caller does not have the necessary privileges
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host or no draft associated with draft in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        host: &str,
        draft: &str,
        body: &crate::api::esx::settings::hosts::software::drafts::display_name::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/hosts/{host}/software/drafts/{draft}/display-name")
                .path(&host)
                .path(&draft)
                .body(&body)
                .empty(),
        )
    }
}

