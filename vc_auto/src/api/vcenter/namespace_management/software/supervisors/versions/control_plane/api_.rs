// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Software.Supervisors.Versions.ControlPlane.Sizes resource provides operations to get information about the sizing options available for the control plane VM during enablement or resize.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Sizes<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Sizes<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// List sizing options for the control plane VM for the given Supervisor version.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/software/supervisors/versions/{version}/control-plane/sizes`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Software.Supervisors.Versions.ControlPlane.Sizes_list`
    ///
    /// ## Parameters:
    ///
    /// ### version
    /// Version string for which sizes are being queried.
    ///
    /// The parameter must be an identifier for the resource type: `SupervisorVersion`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information for each size.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Supervisor version is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self, version: &str) -> C::Output<crate::api::vcenter::namespace_management::software::supervisors::versions::control_plane::sizes::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/software/supervisors/versions/{version}/control-plane/sizes")
                .path(&version)
                .json(),
        )
    }
}

