use crate::blocking::Client;
use crate::core::client::Result;
/// GuestCustomizationManager is a singleton managed object that provides APIs
/// for guest customization of a running VM.
#[derive(Clone)]
pub struct VirtualMachineGuestCustomizationManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl VirtualMachineGuestCustomizationManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Abort any running guest customization process in the guest and remove
    /// the guest customization lock in the guest as well.
    /// 
    /// As a result of the
    /// operation, the guest configuration may be left in an undefined state,
    /// which is however fine because guest customization is idempotent.
    /// A later successful guest customization can set the guest configuration
    /// to a valid state.
    /// The virtual machine must be in the powered-on state and the VMware Tools
    /// must be running.
    /// The VM is typically a cloned VM after the InstantClone operation. See
    /// *VirtualMachine.InstantClone_Task*.
    /// 
    /// ***Required privileges:*** VirtualMachine.Provisioning.Customize
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// The Virtual Machine managed object reference.
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data. See
    /// *GuestAuthentication*.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor
    /// the operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***TaskInProgress***: if the virtual machine is busy.
    /// 
    /// ***InvalidPowerState***: if the VM is not powered on.
    /// 
    /// ***InvalidState***: if the operation cannot be performed because of the
    /// virtual machine's current state. For example, if the VMware
    /// Tools is not running.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***GuestPermissionDenied***: if the provided guest authentication
    /// is not sufficient to perform the guest customization.
    /// 
    /// ***CustomizationFault***: if a customization error occurs.
    #[inline]
    pub fn abort_customization_task(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::virtual_machine_guest_customization_manager::AbortCustomizationRequestType {vm, auth, };
        let bytes = self.client.invoke("", "VirtualMachineGuestCustomizationManager", &self.mo_id, "AbortCustomization_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Customize a running virtual machine.
    /// 
    /// The virtual machine must be in the powered-on state and the VMware Tools
    /// must be running.
    /// The VM is typically a cloned VM after the InstantClone operation. See
    /// *VirtualMachine.InstantClone_Task*.
    /// 
    /// ***Required privileges:*** VirtualMachine.Provisioning.Customize
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// The Virtual Machine managed object reference.
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data. See
    /// *GuestAuthentication*.
    ///
    /// ### spec
    /// Is a *CustomizationSpec*.
    /// It specifies the virtual machine's configuration.
    ///
    /// ### config_params
    /// additional key/value pair list to support
    /// third party customization.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor
    /// the operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***TaskInProgress***: if the virtual machine is busy.
    /// 
    /// ***InvalidPowerState***: if the VM is not powered on.
    /// 
    /// ***InvalidState***: if the operation cannot be performed because of the
    /// virtual machine's current state. For example, if the VMware
    /// Tools is not running.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***GuestPermissionDenied***: if the provided guest authentication
    /// is not sufficient to perform the guest customization.
    /// 
    /// ***CustomizationFault***: if a customization error occurs.
    #[inline]
    pub fn customize_guest_task(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait, spec: &crate::types::structs::CustomizationSpec, config_params: Option<&[Box<dyn crate::types::traits::OptionValueTrait>]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::virtual_machine_guest_customization_manager::CustomizeGuestRequestType {vm, auth, spec, config_params, };
        let bytes = self.client.invoke("", "VirtualMachineGuestCustomizationManager", &self.mo_id, "CustomizeGuest_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Start the network service in the guest, e.g.
    /// 
    /// acquire IPs from DHCP.
    /// The virtual machine must be in the powered-on state and the VMware Tools
    /// must be running.
    /// The VM is typically a cloned VM after the InstantClone operation. See
    /// *VirtualMachine.InstantClone_Task*.
    /// 
    /// ***Required privileges:*** VirtualMachine.Provisioning.Customize
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// The Virtual Machine managed object reference.
    /// 
    /// Refers instance of *VirtualMachine*.
    ///
    /// ### auth
    /// The guest authentication data. See
    /// *GuestAuthentication*.
    ///
    /// ## Returns:
    ///
    /// This method returns a *Task* object with which to monitor
    /// the operation.
    /// 
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***TaskInProgress***: if the virtual machine is busy.
    /// 
    /// ***InvalidPowerState***: if the VM is not powered on.
    /// 
    /// ***InvalidState***: if the operation cannot be performed because of the
    /// virtual machine's current state. For example, if the VMware
    /// Tools is not running.
    /// 
    /// ***InvalidGuestLogin***: if the the guest authentication information
    /// was not accepted.
    /// 
    /// ***GuestPermissionDenied***: if the provided guest authentication
    /// is not sufficient to perform the guest customization.
    /// 
    /// ***CustomizationFault***: if a customization error occurs.
    #[inline]
    pub fn start_guest_network_task(&self, vm: &crate::types::structs::ManagedObjectReference, auth: &dyn crate::types::traits::GuestAuthenticationTrait) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::virtual_machine_guest_customization_manager::StartGuestNetworkRequestType {vm, auth, };
        let bytes = self.client.invoke("", "VirtualMachineGuestCustomizationManager", &self.mo_id, "StartGuestNetwork_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
