use crate::blocking::Client;
use crate::core::client::Result;
/// ProcessManager is the managed object that provides APIs
/// to manipulate the guest operating system processes.
#[derive(Clone)]
pub struct GuestProcessManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl GuestProcessManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// List the processes running in the guest operating system,
    /// plus those started by *GuestProcessManager.StartProgramInGuest*
    /// that have recently completed.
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
    /// The guest authentication data. See
    /// *GuestAuthentication*.
    ///
    /// ### pids
    /// If set, only return information about the specified processes.
    /// Otherwise, information about all processes are returned.
    /// If a specified processes does not exist, nothing will
    /// be returned for that process.
    ///
    /// ## Returns:
    ///
    /// The list running processes is returned in an array of
    /// *GuestProcessInfo* structures.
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
    pub fn list_processes_in_guest(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, pids: Option<&[i64]>) -> Result<Option<Vec<crate::types::structs::GuestProcessInfo>>> {
        let input = crate::mo::guest_process_manager::ListProcessesInGuestRequestType {vm, auth, pids, };
        let bytes_opt = self.client.invoke_optional("", "GuestProcessManager", &self.mo_id, "ListProcessesInGuest", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Reads an environment variable from the guest OS
    /// 
    /// If the authentication uses interactiveSession, then the
    /// environment being read will be that of the user logged into the desktop.
    /// Otherwise it's the environment of the user specified by the auth.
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
    /// The guest authentication data. See
    /// *GuestAuthentication*.
    ///
    /// ### names
    /// The names of the variables to be read. If not set, then
    /// all the environment variables are returned.
    ///
    /// ## Returns:
    ///
    /// A string array containing the value of the variables,
    /// or all environment variables if nothing is specified.
    /// The format of each string is "name=value".
    /// If any specified environment variable isn't set, then nothing is
    /// returned for that variable.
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
    /// accepted by the guest OS.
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
    pub fn read_environment_variable_in_guest(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, names: Option<&[String]>) -> Result<Option<Vec<String>>> {
        let input = crate::mo::guest_process_manager::ReadEnvironmentVariableInGuestRequestType {vm, auth, names, };
        let bytes_opt = self.client.invoke_optional("", "GuestProcessManager", &self.mo_id, "ReadEnvironmentVariableInGuest", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Starts a program in the guest operating system.
    /// 
    /// A process started this way can have its status queried with
    /// *GuestProcessManager.ListProcessesInGuest*.
    /// When the process completes, its exit code and end time will be
    /// available for 5 minutes after completion.
    /// 
    /// If VMware Tools is restarted, the exit code and end time will not
    /// be available.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.Execute
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data. See
    /// *GuestAuthentication*.
    ///
    /// ### spec
    /// The arguments describing the program to be started.
    ///
    /// ## Returns:
    ///
    /// The pid of the program started.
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
    /// ***FileNotFound***: if the program path does not exist.
    /// 
    /// ***FileFault***: if there is a file error in the guest operating system.
    /// 
    /// ***CannotAccessFile***: if the program path cannot be accessed.
    /// 
    /// ***GuestPermissionDenied***: if the program path cannot be run because
    /// the guest authentication will not allow the operation.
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
    pub fn start_program_in_guest(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, spec: &dyn crate::types::traits::GuestProgramSpecTrait) -> Result<i64> {
        let input = crate::mo::guest_process_manager::StartProgramInGuestRequestType {vm, auth, spec, };
        let bytes = self.client.invoke("", "GuestProcessManager", &self.mo_id, "StartProgramInGuest", Some(&input))?;
        let result: i64 = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Terminates a process in the guest OS.
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine to perform the operation on.
    /// 
    /// ***Required privileges:*** VirtualMachine.GuestOperations.Execute
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data. See
    /// *GuestAuthentication*.
    ///
    /// ### pid
    /// Process ID of the process to be terminated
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
    /// ***GuestProcessNotFound***: if the pid does not refer to a valid process.
    /// 
    /// ***TaskInProgress***: if the virtual machine is busy.
    /// 
    /// ***GuestPermissionDenied***: if the process cannot be terminated because
    /// the guest authentication will not allow the operation.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***GuestComponentsOutOfDate***: if the guest agent is too old to
    /// support the operation.
    /// 
    /// ***OperationNotSupportedByGuest***: if the operation is not supported
    /// by the guest OS.
    /// 
    /// ***OperationDisabledByGuest***: if the operation is not enabled due
    /// to guest agent configuration.
    #[inline]
    pub fn terminate_process_in_guest(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, pid: i64) -> Result<()> {
        let input = crate::mo::guest_process_manager::TerminateProcessInGuestRequestType {vm, auth, pid, };
        self.client.invoke_void("", "GuestProcessManager", &self.mo_id, "TerminateProcessInGuest", Some(&input))
    }
}
