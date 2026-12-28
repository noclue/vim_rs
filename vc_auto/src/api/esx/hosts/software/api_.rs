// Auto-generated API structs

/// The Esx.Hosts.Software.InstalledComponents resource provides operations to get installed list of components.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct InstalledComponents<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> InstalledComponents<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the installed components on the host.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSoftwareSpecification.Read`. 
    ///   -  The resource `HostSystem` referenced by the parameter host requires `VcIntegrity.lifecycleSoftwareSpecification.Read`.
    ///
    /// `GET /api/esx/hosts/{host}/software/installed-components`
    ///
    /// Operation ID: `Esx.Hosts.Software.InstalledComponents_list`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the cluster.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// The components installed on the host.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.esx.hosts.component`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no host associated with host in the system.
    ///
    /// ***500 Vapi.Std.Errors.InternalServerError***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(&self, host: &str) -> C::Output<::std::collections::BTreeMap<String, crate::api::esx::hosts::software::installed_components::InstalledComponentInfo>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/hosts/{host}/software/installed-components")
                .path(&host)
                .json(),
        )
    }
}

