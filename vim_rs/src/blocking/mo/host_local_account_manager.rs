use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object type provides an interface
/// through which local accounts on a host are managed.
/// 
/// Note that this
/// managed object applies only to applications that use a local account
/// database on the host to provide authentication (ESX Server, for example).
/// POSIX and win32 hosts may impose different restrictions on the password,
/// ID, and description formats. POSIX host implementation may restrict the
/// user or group name to be lower case letters and less than 16 characters in
/// total. It may also disallow characters such as
/// ";", "\\n", and so on. In short, all the platform dependent rules and
/// restrictions regarding naming of users/groups and password apply here.
/// An InvalidArgument fault is thrown if any of these rules are not obeyed.
#[derive(Clone)]
pub struct HostLocalAccountManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostLocalAccountManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Deprecated as of vSphere API 5.1, local user groups are not supported
    /// and group specific methods will throw NotSupported.
    /// 
    /// Assigns a user to a group.
    /// 
    /// ***Required privileges:*** Host.Local.ManageUserGroups
    ///
    /// ## Parameters:
    ///
    /// ### user
    /// User ID of the account whose group membership is
    /// being assigned.
    ///
    /// ### group
    /// Destination group account to which the user is
    /// being assigned.
    ///
    /// ## Errors:
    ///
    /// ***UserNotFound***: if the specified user or group does not exist.
    /// 
    /// ***AlreadyExists***: if the user is already a member of the target group.
    #[inline]
    pub fn assign_user_to_group(&self, user: &str, group: &str) -> Result<()> {
        let input = crate::mo::host_local_account_manager::AssignUserToGroupRequestType {user, group, };
        self.client.invoke_void("", "HostLocalAccountManager", &self.mo_id, "AssignUserToGroup", Some(&input))
    }
    /// Updates the password of a local user account.
    /// 
    /// ***Required privileges:*** System.Anonymous
    ///
    /// ## Parameters:
    ///
    /// ### user
    /// the user whose password will be changed.
    ///
    /// ### old_password
    /// the user's current (old) password.
    ///
    /// ### new_password
    /// the user's new password.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if newPassword has an invalid format.
    /// 
    /// ***InvalidLogin***: if the user and oldPassword combination is not valid.
    #[inline]
    pub fn change_password(&self, user: &str, old_password: &str, new_password: &str) -> Result<()> {
        let input = crate::mo::host_local_account_manager::ChangePasswordRequestType {user, old_password, new_password, };
        self.client.invoke_void("", "HostLocalAccountManager", &self.mo_id, "ChangePassword", Some(&input))
    }
    /// Deprecated as of vSphere API 5.1, local user groups are not supported
    /// and group specific methods will throw NotSupported.
    /// 
    /// Creates a local group account using the parameters defined in the
    /// *HostLocalAccountManagerAccountSpecification*
    /// data object type.
    /// 
    /// For POSIX hosts, passing the
    /// *HostLocalAccountManagerPosixAccountSpecification* data object
    /// type allows you to control
    /// the group ID format of the group account being created.
    /// 
    /// ***Required privileges:*** Host.Local.ManageUserGroups
    ///
    /// ## Parameters:
    ///
    /// ### group
    /// Specification of group being created.
    ///
    /// ## Errors:
    ///
    /// ***AlreadyExists***: if specified local group already exists.
    /// 
    /// ***InvalidArgument***: if group name is in invalid format.
    #[inline]
    pub fn create_group(&self, group: &dyn crate::types::traits::HostAccountSpecTrait) -> Result<()> {
        let input = crate::mo::host_local_account_manager::CreateGroupRequestType {group, };
        self.client.invoke_void("", "HostLocalAccountManager", &self.mo_id, "CreateGroup", Some(&input))
    }
    /// Creates a local user account using the specified parameters.
    /// 
    /// As of vSphere API 9.1, it is allowed to create a user without a password
    /// by not setting the corresponding property of the input argument.
    /// 
    /// ***Required privileges:*** Host.Local.ManageUserGroups
    ///
    /// ## Parameters:
    ///
    /// ### user
    /// Specification of user being created.
    ///
    /// ## Errors:
    ///
    /// ***AlreadyExists***: if the specified local user account
    /// already exists.
    /// 
    /// ***InvalidArgument***: if the user name or password has an
    /// invalid format.
    #[inline]
    pub fn create_user(&self, user: &dyn crate::types::traits::HostAccountSpecTrait) -> Result<()> {
        let input = crate::mo::host_local_account_manager::CreateUserRequestType {user, };
        self.client.invoke_void("", "HostLocalAccountManager", &self.mo_id, "CreateUser", Some(&input))
    }
    /// Deprecated as of vSphere API 5.1, local user groups are not supported
    /// and group specific methods will throw NotSupported.
    /// 
    /// Removes a local group account.
    /// 
    /// ***Required privileges:*** Host.Local.ManageUserGroups
    ///
    /// ## Parameters:
    ///
    /// ### group_name
    /// Group ID of the group account being removed.
    ///
    /// ## Errors:
    ///
    /// ***UserNotFound***: if the specified groupName does not exist.
    #[inline]
    pub fn remove_group(&self, group_name: &str) -> Result<()> {
        let input = crate::mo::host_local_account_manager::RemoveGroupRequestType {group_name, };
        self.client.invoke_void("", "HostLocalAccountManager", &self.mo_id, "RemoveGroup", Some(&input))
    }
    /// Removes a local user account.
    /// 
    /// As of vSphere API 5.1, this operation will first try to remove all
    /// permissions associated with the specified account. The permissions of
    /// the user are removed one by one, not atomically, and the operation
    /// is not rolled back if the removal of some permission fails.
    /// 
    /// ***Required privileges:*** Host.Local.ManageUserGroups
    ///
    /// ## Parameters:
    ///
    /// ### user_name
    /// User ID of the user account being removed.
    ///
    /// ## Errors:
    ///
    /// ***SecurityError***: if trying to remove the last local user with
    /// DCUI access,
    /// or if trying to remove the last local
    /// user with full administrative privileges,
    /// or if the system has encountered an error while
    /// trying to remove user's permissions.
    /// or if the account cannot be removed due to
    /// permission issues.
    /// 
    /// ***UserNotFound***: if the specified userName does not exist.
    #[inline]
    pub fn remove_user(&self, user_name: &str) -> Result<()> {
        let input = crate::mo::host_local_account_manager::RemoveUserRequestType {user_name, };
        self.client.invoke_void("", "HostLocalAccountManager", &self.mo_id, "RemoveUser", Some(&input))
    }
    /// Deprecated as of vSphere API 5.1, local user groups are not supported
    /// and group specific methods will throw NotSupported.
    /// 
    /// Unassigns a user from a group.
    /// 
    /// ***Required privileges:*** Host.Local.ManageUserGroups
    ///
    /// ## Parameters:
    ///
    /// ### user
    /// User being unassigned from group.
    ///
    /// ### group
    /// Group from which the user is being removed.
    ///
    /// ## Errors:
    ///
    /// ***UserNotFound***: if the specified user or group does not exist.
    /// 
    /// ***NoPermission***: if the group is the only group to which the
    /// user belongs.
    #[inline]
    pub fn unassign_user_from_group(&self, user: &str, group: &str) -> Result<()> {
        let input = crate::mo::host_local_account_manager::UnassignUserFromGroupRequestType {user, group, };
        self.client.invoke_void("", "HostLocalAccountManager", &self.mo_id, "UnassignUserFromGroup", Some(&input))
    }
    /// Updates a local user account using the parameters defined in the
    /// *HostLocalAccountManagerAccountSpecification*
    /// data object type.
    /// 
    /// ***Required privileges:*** Host.Local.ManageUserGroups
    ///
    /// ## Parameters:
    ///
    /// ### user
    /// Specification of user being updated.
    ///
    /// ## Errors:
    ///
    /// ***UserNotFound***: if user is not found.
    /// 
    /// ***AlreadyExists***: if new account specification specifies an existing
    /// user's ID.
    /// 
    /// ***InvalidArgument***: if new password or description has an invalid format.
    #[inline]
    pub fn update_user(&self, user: &dyn crate::types::traits::HostAccountSpecTrait) -> Result<()> {
        let input = crate::mo::host_local_account_manager::UpdateUserRequestType {user, };
        self.client.invoke_void("", "HostLocalAccountManager", &self.mo_id, "UpdateUser", Some(&input))
    }
}
