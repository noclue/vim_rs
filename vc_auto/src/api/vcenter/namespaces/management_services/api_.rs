// Auto-generated API structs

/// The Vcenter.Namespaces.ManagementServices.AccessGrants resource provides operations to manage grants given to workloads in a particular namespace to access the referenced Management Services.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct AccessGrants<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> AccessGrants<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates an Access Grant in the given namespace.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `ManagementServiceAccessGrants.Configure`.
    ///
    /// `POST /api/vcenter/namespaces/{namespace}/management-services/access-grants`
    ///
    /// Operation ID: `Vcenter.Namespaces.ManagementServices.AccessGrants_create`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier of the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    /// ### body
    /// Specification of the Access Grant.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** if an Access Grant ID defined in spec already exists in the namespace.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the namespace or its Supervisor is being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor associated with the namespace doesn't support Management Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the ManagementServiceAccesses.Configure privilege on the specified namespace.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the namespace with the given ID could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        namespace: &str,
        body: &crate::api::vcenter::namespaces::management_services::access_grants::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/namespaces/{namespace}/management-services/access-grants")
                .path(&namespace)
                .body(&body)
                .empty(),
        )
    }

    /// Deletes the given Access Grant from the given namespace.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `ManagementServiceAccessGrants.Configure`.
    ///
    /// `DELETE /api/vcenter/namespaces/{namespace}/management-services/access-grants/{accessGrant}`
    ///
    /// Operation ID: `Vcenter.Namespaces.ManagementServices.AccessGrants_delete`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier of the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    /// ### access_grant
    /// Identifier of the Access Grant.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.management_services.AccessGrant`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the namespace or its Supervisor is being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor associated with the namespace doesn't support Management Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the ManagementServiceAccesses.Configure privilege on the specified namespace.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the namespace or Access Grant could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(
        &self,
        namespace: &str,
        access_grant: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespaces/{namespace}/management-services/access-grants/{accessGrant}")
                .path(&namespace)
                .path(&access_grant)
                .empty(),
        )
    }

    /// Returns the Vcenter.Namespaces.ManagementServices.AccessGrants.Info schema of an existing Access Grant.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespaces/{namespace}/management-services/access-grants/{accessGrant}`
    ///
    /// Operation ID: `Vcenter.Namespaces.ManagementServices.AccessGrants_get`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier of the Namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    /// ### access_grant
    /// Identifier of the Access Grant.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.management_services.AccessGrant`.
    ///
    ///
    /// ## Returns:
    ///
    /// Info of the Access Grant.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the namespace or its Supervisor is being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor associated with the namespace doesn't support Management Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the namespace or Access Grant could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(
        &self,
        namespace: &str,
        access_grant: &str,
    ) -> C::Output<crate::api::vcenter::namespaces::management_services::access_grants::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/{namespace}/management-services/access-grants/{accessGrant}")
                .path(&namespace)
                .path(&access_grant)
                .json(),
        )
    }

    /// Returns the list of summaries related to Access Grants in the given Namespace.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `System.Read`.
    ///
    /// `GET /api/vcenter/namespaces/{namespace}/management-services/access-grants`
    ///
    /// Operation ID: `Vcenter.Namespaces.ManagementServices.AccessGrants_list`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier of the Namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of summaries related to Access Grants.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the namespace or its Supervisor is being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor associated with the namespace doesn't support Management Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if Namespace could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(
        &self,
        namespace: &str,
        options: &crate::api::vcenter::namespaces::management_services::access_grants::ListOptions,
    ) -> C::Output<crate::api::vcenter::namespaces::management_services::access_grants::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/namespaces/{namespace}/management-services/access-grants")
                .path(&namespace)
                .query("management_services", &options.management_services)
                .json(),
        )
    }

    /// Updates an Access Grant in the given namespace.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `ManagementServiceAccessGrants.Configure`.
    ///
    /// `PATCH /api/vcenter/namespaces/{namespace}/management-services/access-grants/{accessGrant}`
    ///
    /// Operation ID: `Vcenter.Namespaces.ManagementServices.AccessGrants_update`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier of the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    /// ### access_grant
    /// Identifier of the Access Grant.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.management_services.AccessGrant`.
    ///
    /// ### body
    /// Update specification of the Access Grant.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if spec contains any errors.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the namespace or its Supervisor is being disabled.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the Supervisor associated with the namespace doesn't support Management Services.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have the ManagementServiceAccesses.Configure privilege on the specified namespace.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the supervisor with the given ID could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn update(
        &self,
        namespace: &str,
        access_grant: &str,
        body: &crate::api::vcenter::namespaces::management_services::access_grants::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/namespaces/{namespace}/management-services/access-grants/{accessGrant}")
                .path(&namespace)
                .path(&access_grant)
                .body(&body)
                .empty(),
        )
    }
}

