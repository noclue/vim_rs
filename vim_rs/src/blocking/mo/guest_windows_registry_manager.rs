use crate::blocking::Client;
use crate::core::client::Result;
/// WindowsRegistryManager is the managed object that provides APIs
/// to manipulate the Registry in a Windows guest OS.
#[derive(Clone)]
pub struct GuestWindowsRegistryManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl GuestWindowsRegistryManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Create a registry key.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.Modify
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data.
    ///
    /// ### key_name
    /// The path to the registry key to be created.
    ///
    /// ### is_volatile
    /// If true, the key is created in memory and is not
    /// preserved across system reboot. Otherwise, it shall
    /// persist in the file system.
    ///
    /// ### class_type
    /// User defined class type for this key. May be omitted.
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
    /// ***GuestRegistryKeyInvalid***: if the registry key is not valid. Check
    /// the HKEY Root specified.
    /// 
    /// ***GuestRegistryKeyAlreadyExists***: if the registry key already exists.
    /// 
    /// ***GuestRegistryKeyParentVolatile***: if trying to create a non-volatile
    /// registry subkey under a volatile
    /// registry parent key.
    /// 
    /// ***GuestPermissionDenied***: if the program path cannot be run because
    /// the guest authentication will not allow the
    /// operation.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to support
    /// the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported by
    /// the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due to
    /// guest agent configuration.
    #[inline]
    pub fn create_registry_key_in_guest(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, key_name: &crate::types::structs::GuestRegKeyNameSpec, is_volatile: bool, class_type: Option<&str>) -> Result<()> {
        let input = crate::mo::guest_windows_registry_manager::CreateRegistryKeyInGuestRequestType {vm, auth, key_name, is_volatile, class_type, };
        self.client.invoke_void("", "GuestWindowsRegistryManager", &self.mo_id, "CreateRegistryKeyInGuest", Some(&input))
    }
    /// Delete a registry key.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.Modify
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data.
    ///
    /// ### key_name
    /// The path to the registry key to be deleted.
    ///
    /// ### recursive
    /// If true, the key is deleted along with any subkeys (if
    /// present). Otherwise, it shall only delete the key if it
    /// has no subkeys.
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
    /// ***GuestRegistryKeyInvalid***: if the registry key is not valid. Check
    /// the HKEY Root specified.
    /// 
    /// ***GuestRegistryKeyHasSubkeys***: if the parameter recursive is false and
    /// the key has subkeys.
    /// 
    /// ***GuestPermissionDenied***: if the program path cannot be run because
    /// the guest authentication will not allow the
    /// operation.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to support
    /// the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported by
    /// the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due to
    /// guest agent configuration.
    #[inline]
    pub fn delete_registry_key_in_guest(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, key_name: &crate::types::structs::GuestRegKeyNameSpec, recursive: bool) -> Result<()> {
        let input = crate::mo::guest_windows_registry_manager::DeleteRegistryKeyInGuestRequestType {vm, auth, key_name, recursive, };
        self.client.invoke_void("", "GuestWindowsRegistryManager", &self.mo_id, "DeleteRegistryKeyInGuest", Some(&input))
    }
    /// Delete a registry value.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.Modify
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data.
    ///
    /// ### value_name
    /// The registry value name to be deleted.
    /// The Value "name" (specified in
    /// *GuestRegValueNameSpec*)
    /// can be empty. If "name" is empty, it deletes the value
    /// for the unnamed or default value of the given key.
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
    /// ***GuestRegistryKeyInvalid***: if the registry key is not valid. Check
    /// the HKEY Root specified.
    /// 
    /// ***GuestRegistryValueNotFound***: if the registry value was not found.
    /// 
    /// ***GuestPermissionDenied***: if the program path cannot be run because
    /// the guest authentication will not allow the
    /// operation.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to support
    /// the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported by
    /// the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due to
    /// guest agent configuration.
    #[inline]
    pub fn delete_registry_value_in_guest(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, value_name: &crate::types::structs::GuestRegValueNameSpec) -> Result<()> {
        let input = crate::mo::guest_windows_registry_manager::DeleteRegistryValueInGuestRequestType {vm, auth, value_name, };
        self.client.invoke_void("", "GuestWindowsRegistryManager", &self.mo_id, "DeleteRegistryValueInGuest", Some(&input))
    }
    /// List all registry subkeys for a given registry key.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.Query
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data.
    ///
    /// ### key_name
    /// The path to the registry key for which all subkeys are to
    /// be listed.
    ///
    /// ### recursive
    /// If true, all subkeys are listed recursively.
    ///
    /// ### match_pattern
    /// A filter for the key names returned, specified using
    /// perl-compatible regular expressions. If matchPattern
    /// is unset, then the pattern '.\*' is used, which returns
    /// all key names found, otherwise only those key names
    /// that match the input pattern shall be returned.
    ///
    /// ## Returns:
    ///
    /// The list of subkeys is returned in an array of
    /// *GuestRegKeySpec* structures.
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
    /// ***GuestRegistryKeyInvalid***: if the registry key is not valid. Check
    /// the HKEY Root specified.
    /// 
    /// ***GuestPermissionDenied***: if the program path cannot be run because
    /// the guest authentication will not allow the
    /// operation.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to support
    /// the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported by
    /// the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due to
    /// guest agent configuration.
    #[inline]
    pub fn list_registry_keys_in_guest(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, key_name: &crate::types::structs::GuestRegKeyNameSpec, recursive: bool, match_pattern: Option<&str>) -> Result<Option<Vec<crate::types::structs::GuestRegKeyRecordSpec>>> {
        let input = crate::mo::guest_windows_registry_manager::ListRegistryKeysInGuestRequestType {vm, auth, key_name, recursive, match_pattern, };
        let bytes_opt = self.client.invoke_optional("", "GuestWindowsRegistryManager", &self.mo_id, "ListRegistryKeysInGuest", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// List all registry values for a given registry key.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.Query
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data.
    ///
    /// ### key_name
    /// The path to the registry key for which all values are to be
    /// listed.
    ///
    /// ### expand_strings
    /// If true, all values that have expandable data such
    /// as environment variable names, shall get expanded in
    /// the result.
    ///
    /// ### match_pattern
    /// A filter for the value names returned, specified using
    /// perl-compatible regular expressions. If matchPattern
    /// is unset, then the pattern '.\*' is used, which returns
    /// all value names found, otherwise only those value
    /// names that match the input pattern shall be returned.
    ///
    /// ## Returns:
    ///
    /// The list of values is returned in an array of
    /// *GuestRegValueSpec* structures.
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
    /// ***GuestRegistryKeyInvalid***: if the registry key is not valid. Check
    /// the HKEY Root specified.
    /// 
    /// ***GuestPermissionDenied***: if the program path cannot be run because
    /// the guest authentication will not allow the
    /// operation.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to support
    /// the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported by
    /// the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due to
    /// guest agent configuration.
    #[inline]
    pub fn list_registry_values_in_guest(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, key_name: &crate::types::structs::GuestRegKeyNameSpec, expand_strings: bool, match_pattern: Option<&str>) -> Result<Option<Vec<crate::types::structs::GuestRegValueSpec>>> {
        let input = crate::mo::guest_windows_registry_manager::ListRegistryValuesInGuestRequestType {vm, auth, key_name, expand_strings, match_pattern, };
        let bytes_opt = self.client.invoke_optional("", "GuestWindowsRegistryManager", &self.mo_id, "ListRegistryValuesInGuest", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Set/Create a registry value.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.Modify
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data.
    ///
    /// ### value
    /// The information for the registry value to be set/created.
    /// The Value "name" (specified in
    /// *GuestRegValueNameSpec*)
    /// and the Value "data" (specified in
    /// *GuestRegValueSpec*)
    /// can both be empty. If "name" is empty, it sets the value for
    /// the unnamed or default value of the given key.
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
    /// ***GuestRegistryKeyInvalid***: if the registry key is not valid. Check
    /// the HKEY Root specified.
    /// 
    /// ***GuestPermissionDenied***: if the program path cannot be run because
    /// the guest authentication will not allow the
    /// operation.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to support
    /// the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported by
    /// the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due to
    /// guest agent configuration.
    #[inline]
    pub fn set_registry_value_in_guest(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, value: &crate::types::structs::GuestRegValueSpec) -> Result<()> {
        let input = crate::mo::guest_windows_registry_manager::SetRegistryValueInGuestRequestType {vm, auth, value, };
        self.client.invoke_void("", "GuestWindowsRegistryManager", &self.mo_id, "SetRegistryValueInGuest", Some(&input))
    }
}
