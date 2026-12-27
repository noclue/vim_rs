use crate::blocking::Client;
use crate::core::client::Result;
/// AuthManager is the managed object that provides APIs
/// to manipulate the guest operating authentication.
#[derive(Clone)]
pub struct GuestAuthManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl GuestAuthManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Authenticates in the guest and returns a *GuestAuthentication* object
    /// with the acquired credentials for use in subsequent guest operation calls.
    /// 
    /// This can be used to authenticate inside the guest and obtain a
    /// *GuestAuthentication* object for supported authentication types.
    /// This operation is not needed for Name and Password Authentication. To use
    /// Name and Password Authentication, see *NamePasswordAuthentication*.
    /// For SSPI authentication, requestAuth should be of the type *SSPIAuthentication*.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// MoRef of the VM to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.Query
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### requested_auth
    /// The guest authentication data used to acquire credentials.
    /// See *GuestAuthentication*.
    ///
    /// ### session_id
    /// The sessionID number should be provided only when
    /// responding to a server challenge. The sessionID number to be used with
    /// the challenge is found in the
    /// *GuestAuthenticationChallenge* object.
    ///
    /// ## Returns:
    ///
    /// Returns a *GuestAuthentication* object that can be used in
    /// guest operation calls.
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
    /// ***GuestAuthenticationChallenge***: if the credential information
    /// provided requires a challenge to authenticate.
    /// 
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to
    /// support the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported
    /// by the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due
    /// to guest agent configuration.
    /// 
    /// ***TooManyGuestLogons***: if there are too many concurrent login
    /// sessions active in the guest.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    #[inline]
    pub fn acquire_credentials_in_guest(&self, vm: &crate::types::structs::ManagedObjectReference, requested_auth: &dyn crate::types::traits::GuestAuthenticationTrait, session_id: Option<i64>) -> Result<Box<dyn crate::types::traits::GuestAuthenticationTrait>> {
        let input = crate::mo::guest_auth_manager::AcquireCredentialsInGuestRequestType {vm, requested_auth, session_id, };
        let bytes = self.client.invoke("", "GuestAuthManager", &self.mo_id, "AcquireCredentialsInGuest", Some(&input))?;
        let result: Box<dyn crate::types::traits::GuestAuthenticationTrait> = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Releases session data and resources associated with
    /// a *GuestAuthentication* object returned by *GuestAuthManager.AcquireCredentialsInGuest*.
    /// 
    /// This frees any resources and session data associated with a
    /// *GuestAuthentication* object returned by *GuestAuthManager.AcquireCredentialsInGuest*.
    /// The *GuestAuthentication* object can no longer be used to
    /// authenticate in the guest once released. Currently this operation is only
    /// valid for *TicketedSessionAuthentication* objects.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// MoRef of the VM to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.Query
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data. See
    /// *GuestAuthentication*.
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
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to
    /// support the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported
    /// by the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due
    /// to guest agent configuration.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    #[inline]
    pub fn release_credentials_in_guest(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait) -> Result<()> {
        let input = crate::mo::guest_auth_manager::ReleaseCredentialsInGuestRequestType {vm, auth, };
        self.client.invoke_void("", "GuestAuthManager", &self.mo_id, "ReleaseCredentialsInGuest", Some(&input))
    }
    /// Validates the *GuestAuthentication* credentials.
    /// 
    /// This can be used to check the authentication data, or
    /// validate any authentication that has a timeout is still valid.
    /// If the authentication is not valid, *GuestPermissionDenied*
    /// will be thrown.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// MoRef of the VM to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.Query
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data. See
    /// *GuestAuthentication*.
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
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to support
    /// the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported by
    /// the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due to
    /// guest agent configuration.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    #[inline]
    pub fn validate_credentials_in_guest(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait) -> Result<()> {
        let input = crate::mo::guest_auth_manager::ValidateCredentialsInGuestRequestType {vm, auth, };
        self.client.invoke_void("", "GuestAuthManager", &self.mo_id, "ValidateCredentialsInGuest", Some(&input))
    }
}
