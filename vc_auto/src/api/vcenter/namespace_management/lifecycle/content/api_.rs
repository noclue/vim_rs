// Auto-generated API structs

/// The Vcenter.NamespaceManagement.Lifecycle.Content.Libraries resource provides operations to configure vSphere Namespaces with Content Library containing Supervisor images used during the enablement or upgrade workflows.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Libraries<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Libraries<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get detailed information about the Content Library configured with vSphere Namespaces.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/lifecycle/content/libraries/{library}`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Lifecycle.Content.Libraries_get`
    ///
    /// ## Parameters:
    ///
    /// ### library
    /// Identifier for the Content Library.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Returns:
    ///
    /// Detailed information about requested Content Library.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Content Library identifier specified in library is not found or vSphere Namespaces is not configured with it
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, library: &str) -> C::Output<crate::api::vcenter::namespace_management::lifecycle::content::libraries::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/lifecycle/content/libraries/{library}")
                .path(&library)
                .json(),
        )
    }

    /// List all content libraries configured with vSphere Namespaces.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespace-management/lifecycle/content/libraries`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Lifecycle.Content.Libraries_list`
    ///
    /// ## Returns:
    ///
    /// Basic information of all content libraries configured with vSphere Namespaces
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self) -> C::Output<crate::api::vcenter::namespace_management::lifecycle::content::libraries::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespace-management/lifecycle/content/libraries")
                .json(),
        )
    }

    /// Assigns user-created Content Library to vSphere Namespaces which will consume Supervisor images from this Content Library during enablement and upgrade flows. The Content Library must be subscribed to vSphere Supervisor images repository or must have Supervisor images added manually.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Namespaces.Manage`.
    ///
    /// `PUT /api/vcenter/namespace-management/lifecycle/content/libraries`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Lifecycle.Content.Libraries_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification to configure vSphere Namespaces with user-created Content Library.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if Supervisor enablement or upgrade is in progress or vSphere Namespaces is configured with the same Content Library.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Content Library identifier specified in *Vcenter.NamespaceManagement.Lifecycle.Content.Libraries.ContentLibrarySpec.id* does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn set(
        &self,
        body: &crate::api::vcenter::namespace_management::lifecycle::content::libraries::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/namespace-management/lifecycle/content/libraries")
                .body(&body)
                .empty(),
        )
    }

    /// Remove Content Library configuration with vSphere Namespaces.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Namespaces.Manage`.
    ///
    /// `POST /api/vcenter/namespace-management/lifecycle/content/libraries/{library}?action=unassign`
    ///
    /// Operation ID: `Vcenter.NamespaceManagement.Lifecycle.Content.Libraries_unassign`
    ///
    /// ## Parameters:
    ///
    /// ### library
    /// Identifier for the Content Library.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: when Supervisor enablement or upgrade is in progress or another unassign operation is in progress.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if vSphere Namespaces is not configured with library
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn unassign(&self, library: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespace-management/lifecycle/content/libraries/{library}?action=unassign")
                .path(&library)
                .empty(),
        )
    }
}

