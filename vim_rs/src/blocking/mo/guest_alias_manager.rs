use crate::blocking::Client;
use crate::core::client::Result;
/// The GuestAliasManager supports single sign-on for virtual machine access
/// to perform guest operations.
/// 
/// The GuestAliasManager provides methods
/// to create and access aliases.
/// 
/// A guest alias defines an association between a guest user account on a virtual
/// machine
/// and an external vSphere user account. The vSphere account is represented by
/// credentials consisting of an X.509 certificate and a subject name.
/// The certificate and subject name
/// are encoded
/// in SAML tokens that are provided by the VMware SSO Server. The SAML tokens
/// are attached
/// to guest operation requests. If the credentials in a SAML token match an
/// alias that is defined
/// for a virtual machine, the ESXi Server guest components grant
/// access for execution of the
/// guest operation
/// in the context of the user account on the virtual machine.
/// 
/// To create a guest alias, use the AddGuestAlias method. AddGuestAlias
/// establishes
/// the association between a guest user account, certificate, and SAML token subject.
/// - The username parameter identifies the guest account.
/// - The base64Cert parameter specifies the X.509 certificate.
/// - The aliasInfo parameter identifies the SAML token subject
///   (*GuestAuthAliasInfo*.
///   *GuestAuthAliasInfo.subject*.
///   *GuestAuthNamedSubject.name*).
///   
/// If there are no aliases defined for a virtual machine, the ESXi Server
/// will perform
/// standard authentication using the credentials associated with a guest
/// operation request.
/// If one or more aliases are defined for a virtual machine, any guest
/// operation request
/// that uses SAML token authentication SAMLTokenAuthentication must specify
/// a token
/// that corresponds to one of the defined aliases.
/// 
/// After defining one or more guest aliases, you can specify
/// *SAMLTokenAuthentication* for the
/// **auth** parameter to guest operation methods:
/// - *GuestProcessManager* methods
/// - *GuestFileManager* methods
/// - *GuestWindowsRegistryManager* methods
///   
/// For information about obtaining a SAML token from a VMware SSO Server,
/// see _VMware Single Sign-On Programming Guide_.
/// 
/// You can define multiple aliases for a guest account. You can also
/// map the credentials
/// to an alias by setting **mapCert** to "true" in the call to the
/// AddGuestAlias method.
/// When an alias has a mapped credential, requests using that alias do not
/// need to identify the guest account.
#[derive(Clone)]
pub struct GuestAliasManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl GuestAliasManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Defines an alias for a guest account in a virtual machine.
    /// 
    /// After the alias is defined, the ESXi Server will use the alias
    /// to authenticate guest operations requests.
    /// 
    /// This will add the given VMware SSO Server's certificate and a
    /// subject to the alias store of the
    /// specified user in the guest.
    /// 
    /// In order to add an alias to the guest, you must supply
    /// an existing valid credential. This can be any instance
    /// of *GuestAuthentication*, but must be valid for the
    /// specified guest username.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.ModifyAliases
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data for this operation. See
    /// *GuestAuthentication*. These credentials must satisfy
    /// authentication requirements
    /// for a guest account on the specified virtual machine.
    ///
    /// ### username
    /// Username for the guest account on the virtual machine.
    ///
    /// ### map_cert
    /// Indicates whether the certificate associated with the
    /// alias should be mapped. If an alias certificate is mapped,
    /// guest operation requests that use that alias do not have
    /// to specify the guest account username in the
    /// *SAMLTokenAuthentication* object. If mapCert is
    /// false, the request must specify the username.
    ///
    /// ### base_64_cert
    /// X.509 certificate from the VMware SSO Server,
    /// in base64 encoded DER format. The ESXi
    /// Server uses this certificate to authenticate guest
    /// operation requests.
    ///
    /// ### alias_info
    /// Specifies the subject name for authentication.
    /// The subject name (when present) corresponds to
    /// the value of the Subject element
    /// in SAML tokens. The ESXi Server uses the subject
    /// name to authenticate guest operation requests.
    ///
    /// ## Errors:
    ///
    /// ***GuestOperationsFault***: if there is an error processing a guest
    /// operation.
    /// 
    /// ***GuestOperationsUnavailable***: if the VM agent for guest operations
    /// is not running.
    /// 
    /// ***InvalidPowerState***: if the VM is not powered on.
    /// 
    /// ***InvalidState***: if the operation cannot be performed because of the
    /// virtual machine's current state.
    /// 
    /// ***TaskInProgress***: if the virtual machine is busy.
    /// 
    /// ***GuestPermissionDenied***: if there are insufficient permissions in
    /// the guest OS.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to support
    /// the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported
    /// by the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due to
    /// guest agent configuration.
    /// 
    /// ***InvalidArgument***: if the operation fails because
    /// the certificate is invalid.
    /// 
    /// ***GuestMultipleMappings***: if the operation fails because
    /// mapCert is set and the certificate already
    /// exists in the mapping file for a
    /// different user.
    #[inline]
    pub fn add_guest_alias(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, username: &str, map_cert: bool, base_64_cert: &str, alias_info: &crate::types::structs::GuestAuthAliasInfo) -> Result<()> {
        let input = crate::mo::guest_alias_manager::AddGuestAliasRequestType {vm, auth, username, map_cert, base_64_cert, alias_info, };
        self.client.invoke_void("", "GuestAliasManager", &self.mo_id, "AddGuestAlias", Some(&input))
    }
    /// Lists the
    /// *GuestAliases*
    /// for a specified user in the guest that can be used
    /// for authentication of guest operations.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.QueryAliases
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data for this operation. See
    /// *GuestAuthentication*. These credentials must satisfy
    /// authentication requirements
    /// for a guest account on the specified virtual machine.
    ///
    /// ### username
    /// The guest user whose Alias store is being queried.
    ///
    /// ## Errors:
    ///
    /// ***GuestOperationsFault***: if there is an error processing a guest
    /// operation.
    /// 
    /// ***GuestOperationsUnavailable***: if the agent for guest operations
    /// is not running.
    /// 
    /// ***InvalidPowerState***: if the VM is not powered on.
    /// 
    /// ***InvalidState***: if the operation cannot be performed because of the
    /// virtual machine's current state.
    /// 
    /// ***TaskInProgress***: if the virtual machine is busy.
    /// 
    /// ***GuestPermissionDenied***: if there are insufficient permissions in
    /// the guest OS.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to support
    /// the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported
    /// by the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due to
    /// guest agent configuration.
    #[inline]
    pub fn list_guest_aliases(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, username: &str) -> Result<Option<Vec<crate::types::structs::GuestAliases>>> {
        let input = crate::mo::guest_alias_manager::ListGuestAliasesRequestType {vm, auth, username, };
        let bytes_opt = self.client.invoke_optional("", "GuestAliasManager", &self.mo_id, "ListGuestAliases", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Lists the
    /// *GuestMappedAliases*
    /// in the guest that can be used for
    /// authentication of guest operations.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.QueryAliases
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data for this operation. See
    /// *GuestAuthentication*. These credentials must satisfy
    /// authentication requirements
    /// for a guest account on the specified virtual machine.
    ///
    /// ## Errors:
    ///
    /// ***GuestOperationsFault***: if there is an error processing a guest
    /// operation.
    /// 
    /// ***GuestOperationsUnavailable***: if the VM agent for guest operations
    /// is not running.
    /// 
    /// ***InvalidPowerState***: if the VM is not powered on.
    /// 
    /// ***InvalidState***: if the operation cannot be performed because of the
    /// virtual machine's current state.
    /// 
    /// ***TaskInProgress***: if the virtual machine is busy.
    /// 
    /// ***GuestPermissionDenied***: if there are insufficient permissions in
    /// the guest OS.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to support
    /// the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported
    /// by the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due to
    /// guest agent configuration.
    #[inline]
    pub fn list_guest_mapped_aliases(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait) -> Result<Option<Vec<crate::types::structs::GuestMappedAliases>>> {
        let input = crate::mo::guest_alias_manager::ListGuestMappedAliasesRequestType {vm, auth, };
        let bytes_opt = self.client.invoke_optional("", "GuestAliasManager", &self.mo_id, "ListGuestMappedAliases", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Removes an alias from the guest so it can no longer be
    /// used for
    /// authentication of guest operations.
    /// 
    /// It will also be removed
    /// from the mapped credentials.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.ModifyAliases
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data for this operation. See
    /// *GuestAuthentication*. These credentials must satisfy
    /// authentication requirements
    /// for a guest account on the specified virtual machine.
    ///
    /// ### username
    /// Username for the guest account on the virtual machine.
    ///
    /// ### base_64_cert
    /// The X.509 certificate associated with the alias to be
    /// removed, in base64 encoded DER format.
    ///
    /// ### subject
    /// The subject of the alias.
    ///
    /// ## Errors:
    ///
    /// ***GuestOperationsFault***: if there is an error processing a guest
    /// operation.
    /// 
    /// ***GuestOperationsUnavailable***: if the VM agent for guest operations
    /// is not running.
    /// 
    /// ***InvalidPowerState***: if the VM is not powered on.
    /// 
    /// ***InvalidState***: if the operation cannot be performed because of the
    /// virtual machine's current state.
    /// 
    /// ***TaskInProgress***: if the virtual machine is busy.
    /// 
    /// ***GuestPermissionDenied***: if there are insufficient permissions in
    /// the guest OS.
    /// 
    /// ***InvalidArgument***: if the operation fails because
    /// the certificate is invalid.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to support
    /// the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported
    /// by the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due to
    /// guest agent configuration.
    #[inline]
    pub fn remove_guest_alias(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, username: &str, base_64_cert: &str, subject: &dyn crate::types::traits::GuestAuthSubjectTrait) -> Result<()> {
        let input = crate::mo::guest_alias_manager::RemoveGuestAliasRequestType {vm, auth, username, base_64_cert, subject, };
        self.client.invoke_void("", "GuestAliasManager", &self.mo_id, "RemoveGuestAlias", Some(&input))
    }
    /// Removes a VMware SSO Server's certificate and all
    /// associated aliases from the guest so it
    /// can no longer be used for
    /// authentication of guest operations.
    /// 
    /// It will also be removed
    /// from the global certificate-to-user mapping file in the guest.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.ModifyAliases
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data for this operation. See
    /// *GuestAuthentication*. These credentials must satisfy
    /// authentication requirements
    /// for a guest account on the specified virtual machine.
    ///
    /// ### username
    /// Username for the guest account on the virtual machine.
    ///
    /// ### base_64_cert
    /// The X.509 certificate to be removed, in base64
    /// encoded DER format.
    ///
    /// ## Errors:
    ///
    /// ***GuestOperationsFault***: if there is an error processing a guest
    /// operation.
    /// 
    /// ***GuestOperationsUnavailable***: if the VM agent for guest operations
    /// is not running.
    /// 
    /// ***InvalidPowerState***: if the VM is not powered on.
    /// 
    /// ***InvalidState***: if the operation cannot be performed because of the
    /// virtual machine's current state.
    /// 
    /// ***TaskInProgress***: if the virtual machine is busy.
    /// 
    /// ***GuestPermissionDenied***: if there are insufficient permissions in
    /// the guest OS.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***InvalidArgument***: if the operation fails because
    /// the certificate is invalid.
    /// 
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to support
    /// the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported
    /// by the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due to
    /// guest agent configuration.
    #[inline]
    pub fn remove_guest_alias_by_cert(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, username: &str, base_64_cert: &str) -> Result<()> {
        let input = crate::mo::guest_alias_manager::RemoveGuestAliasByCertRequestType {vm, auth, username, base_64_cert, };
        self.client.invoke_void("", "GuestAliasManager", &self.mo_id, "RemoveGuestAliasByCert", Some(&input))
    }
}
