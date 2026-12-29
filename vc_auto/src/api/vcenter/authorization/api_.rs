// Auto-generated API structs

/// The Vcenter.Authorization.Permissions resource provides operations to create, update, delete and retrieve authorization permissions in the vCenter Server. 
///
///  The authorization permissions are the actual access-control rules. There are currently two kinds of permissions - global and inventory permissions. But in the future we could support more. 
///
///  An inventory permission is defined on an resource which is part of vCenter's inventory and specifies the user or group to which the rule applies. The role specifies the privileges to apply, and the propagate flag specifies whether or not the rule applies to the sub-resources of the inventory. 
///
///  A resource may have multiple permissions, but can have only one permission per user or group. If, when logging in, a user has both a user permission and a group permission (as a group member) for the same resource, then the user-specific permission takes precedent. If there is no user-specific permission, but two or more group permissions are present, and the user is a member of the groups, then the privileges are the union of the specified roles. 
///
///  There global permissions are assigned without specifying a resource. These permissions, if set as propagated, could propagated down to all resources, including inventory.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Permissions<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Permissions<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a new authorization permission in vCenter Server.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `POST /api/vcenter/authorization/permissions`
    ///
    /// Operation ID: `Vcenter.Authorization.Permissions_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The CreateSpec for the new permission.
    ///
    ///
    /// ## Returns:
    ///
    /// ID of the newly created permission.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.authorization.Permission`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if there is already such permission created. No duplicates are allowed.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the CreateSpec contains invalid data.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have sufficient privileges on the current object to create the new permission.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn create(
        &self,
        body: &crate::api::vcenter::authorization::permissions::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/authorization/permissions")
                .body(&body)
                .json(),
        )
    }

    /// Deletes an authorization permission from the vCenter Server.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `DELETE /api/vcenter/authorization/permissions/{permission}`
    ///
    /// Operation ID: `Vcenter.Authorization.Permissions_delete`
    ///
    /// ## Parameters:
    ///
    /// ### permission
    /// the unique identifier of the permission in the vCenter Server.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.authorization.Permission`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have sufficient privileges on the current object to delete the new permission.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the permission is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if there is a generic error.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the system will be left without Administrator permission on the root resource.
    pub fn delete(&self, permission: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/authorization/permissions/{permission}")
                .path(&permission)
                .empty(),
        )
    }

    /// Returns the detailed information about a specific authorization permission in the vCenter Server.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `GET /api/vcenter/authorization/permissions/{permission}`
    ///
    /// Operation ID: `Vcenter.Authorization.Permissions_get`
    ///
    /// ## Parameters:
    ///
    /// ### permission
    /// the unique identifier of the permission.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.authorization.Permission`.
    ///
    ///
    /// ## Returns:
    ///
    /// Detailed information about the specified permission.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have System.Read privilege granted on the current object.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no permission found with the specified ID.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if an error occurred while getting the data.
    pub fn get(&self, permission: &str) -> C::Output<crate::api::vcenter::authorization::permissions::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/authorization/permissions/{permission}")
                .path(&permission)
                .json(),
        )
    }

    /// Queries the authorization permissions in the vCenter Server matching given criteria.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `POST /api/vcenter/authorization/permissions?action=list`
    ///
    /// Operation ID: `Vcenter.Authorization.Permissions_list`
    ///
    /// ## Returns:
    ///
    /// Detailed information about the permissions.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if both filter and marker are passed
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if an error occurred while getting the data.
    pub fn list(&self, options: &crate::api::vcenter::authorization::permissions::ListOptions) -> C::Output<crate::api::vcenter::authorization::permissions::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/authorization/permissions?action=list")
                .field("filter", &options.filter)
                .field("iterate", &options.iterate)
                .json(),
        )
    }

    /// Updates an existing authorization permission in the vCenter Server.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// `PATCH /api/vcenter/authorization/permissions/{permission}`
    ///
    /// Operation ID: `Vcenter.Authorization.Permissions_update`
    ///
    /// ## Parameters:
    ///
    /// ### permission
    /// the unique identifier of the permission which is about to be updated in the vCenter Server.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.authorization.Permission`.
    ///
    /// ### body
    /// The update spec.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the UpdateSpec contains invalid data.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have sufficient privileges on the current object to update the new permission.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the permission is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceBusy*** if the system will be left without Administrator permission on the root resource.
    ///
    /// ***Vapi.Std.Errors.Error*** If any other error occurs.
    pub fn update(
        &self,
        permission: &str,
        body: &crate::api::vcenter::authorization::permissions::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/authorization/permissions/{permission}")
                .path(&permission)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Authorization.PrivilegeChecks resource provides operations for retrieving permission privilege checks recorded by VPXD. 
///
///  The privilege checks are recorded as VPXD makes them. The latest recorded privilege check can be retrieved by a call to com.vmware.vcenter.authorization.privilege_checks.Latest.get This allows for querying of all privilege checks before or after that moment. For example, if an administrator wants to record the privilege checks made by a given UI workflow, they can do the following. 1. Retrieve the latest privilege check and store it. 2. Go through the UI workflow. 3. Retrieve the latest privilege check and store it. 4. Invoke com.vmware.vcenter.authorization.PrivilegeChecks.list with the values from steps 1) and 3) along with any additional filters.
///
/// This resource was added in __vSphere API 8.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct PrivilegeChecks<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> PrivilegeChecks<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Queries the privilege checks matching given criteria.
    ///
    /// This operation was added in __vSphere API 8.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Sessions.CollectPrivilegeChecks`.
    ///
    /// `POST /api/vcenter/authorization/privilege-checks?action=list`
    ///
    /// Operation ID: `Vcenter.Authorization.PrivilegeChecks_list`
    ///
    /// ## Returns:
    ///
    /// Detailed information about the privileges collected so far.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if filter or iteration spec contain invalid values.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the iteration spec contains a marker that could not be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn list(&self, options: &crate::api::vcenter::authorization::privilege_checks::ListOptions) -> C::Output<crate::api::vcenter::authorization::privilege_checks::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/authorization/privilege-checks?action=list")
                .query("iteration", &options.iteration)
                .field("filter", &options.filter)
                .json(),
        )
    }
}

/// The Vcenter.Authorization.Privileges resource provides operations to query and retrieve authorization privileges in the vCenter Server. 
///
///  Privileges are the most fine grained rights required by operations in order to be performed. They are statically defined in the vCenter Server.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Privileges<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Privileges<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the detailed information about a specific authorization privilege in the vCenter Server.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/authorization/privileges/{privilege}`
    ///
    /// Operation ID: `Vcenter.Authorization.Privileges_get`
    ///
    /// ## Parameters:
    ///
    /// ### privilege
    /// the unique identifier of the privilege.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.authorization.Privilege`.
    ///
    ///
    /// ## Returns:
    ///
    /// Detailed information about the specified privilege.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no privilege found with the specified ID.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if an error occurred while getting the data.
    pub fn get(&self, privilege: &str) -> C::Output<crate::api::vcenter::authorization::privileges::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/authorization/privileges/{privilege}")
                .path(&privilege)
                .json(),
        )
    }

    /// Queries the authorization privileges in the vCenter Server matching given criteria.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/authorization/privileges`
    ///
    /// Operation ID: `Vcenter.Authorization.Privileges_list`
    ///
    /// ## Returns:
    ///
    /// Detailed information about the privileges.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if filterSpec or iterationSpec contain invalid data
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if an error occurred while getting the data.
    pub fn list(&self, options: &crate::api::vcenter::authorization::privileges::ListOptions) -> C::Output<crate::api::vcenter::authorization::privileges::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/authorization/privileges")
                .query("filter", &options.filter)
                .query("names", &options.names)
                .query("versions", &options.versions)
                .query("iterate", &options.iterate)
                .json(),
        )
    }
}

/// The Vcenter.Authorization.Roles resource provides operations to create, update, delete and retrieve authorization roles in the vCenter Server. 
///
///  The authorization role is a collection of *Vcenter.Authorization.Privileges* which are grouped in a such way that they are related to a specific functionality. 
///
///  Each user defined authorization role contains at minimum three specific *Vcenter.Authorization.Privileges* "System.Anonymous", "System.View", "System.Read".
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Roles<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Roles<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a new authorization role in vCenter Server.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Authorization.ModifyRoles`.
    ///
    /// `POST /api/vcenter/authorization/roles`
    ///
    /// Operation ID: `Vcenter.Authorization.Roles_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The CreateSpec for the new role.
    ///
    ///
    /// ## Returns:
    ///
    /// ID of the newly created role.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.authorization.Role`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if there is already a role with the same name.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the CreateSpec contains invalid data.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn create(
        &self,
        body: &crate::api::vcenter::authorization::roles::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/authorization/roles")
                .body(&body)
                .json(),
        )
    }

    /// Deletes an authorization role from the vCenter Server.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Authorization.ModifyRoles`.
    ///
    /// `DELETE /api/vcenter/authorization/roles/{role}`
    ///
    /// Operation ID: `Vcenter.Authorization.Roles_delete`
    ///
    /// ## Parameters:
    ///
    /// ### role
    /// the unique identifier of the role in the vCenter Server.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.authorization.Role`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceInUse*** if the role used by *Vcenter.Authorization.Permissions*.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the updated role is a system build-in role.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the role is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    pub fn delete(&self, role: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/authorization/roles/{role}")
                .path(&role)
                .empty(),
        )
    }

    /// Returns the detailed information about a specific authorization role in the vCenter Server.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/authorization/roles/{role}`
    ///
    /// Operation ID: `Vcenter.Authorization.Roles_get`
    ///
    /// ## Parameters:
    ///
    /// ### role
    /// the unique identifier of the role.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.authorization.Role`.
    ///
    ///
    /// ## Returns:
    ///
    /// Detailed information about the specified role.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no role found with the specified ID.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if an error occurred while getting the data.
    pub fn get(&self, role: &str) -> C::Output<crate::api::vcenter::authorization::roles::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/authorization/roles/{role}")
                .path(&role)
                .json(),
        )
    }

    /// Queries the authorization roles in the vCenter Server matching given criteria.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/authorization/roles`
    ///
    /// Operation ID: `Vcenter.Authorization.Roles_list`
    ///
    /// ## Returns:
    ///
    /// Detailed information about the roles.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if filterSpec or iterationSpec contain invalid data
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if an error occurred while getting the data.
    pub fn list(&self, options: &crate::api::vcenter::authorization::roles::ListOptions) -> C::Output<crate::api::vcenter::authorization::roles::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/authorization/roles")
                .query("filter", &options.filter)
                .query("names", &options.names)
                .query("privileges", &options.privileges)
                .query("iterate", &options.iterate)
                .json(),
        )
    }

    /// Updates an existing authorization role in the vCenter Server.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Authorization.ModifyRoles`.
    ///
    /// `PATCH /api/vcenter/authorization/roles/{role}`
    ///
    /// Operation ID: `Vcenter.Authorization.Roles_update`
    ///
    /// ## Parameters:
    ///
    /// ### role
    /// the unique identifier of the role which is about to be updated in the vCenter Server.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.authorization.Role`.
    ///
    /// ### body
    /// The update spec.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the UpdateSpec contains invalid data.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** if the updated role name matches with an already existing role name but with other ID.
    ///
    /// ***Vapi.Std.Errors.Unsupported*** if the updated role is a system build-in role.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the role is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs.
    pub fn update(
        &self,
        role: &str,
        body: &crate::api::vcenter::authorization::roles::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/authorization/roles/{role}")
                .path(&role)
                .body(&body)
                .empty(),
        )
    }
}

