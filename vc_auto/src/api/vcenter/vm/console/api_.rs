// Auto-generated API structs

/// The Vcenter.Vm.Console.Tickets resource provides operations for managing the virtual machine console tickets.
///
/// This resource was added in __vSphere API 7.0.0.2__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Tickets<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Tickets<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a virtual machine console ticket of a given ticket type. The created ticket is a one time use URI. The validity of the ticket is 30 minutes, if not used with in the time frame the ticket expires. 
    ///
    ///  The *Vcenter.Vm.Console.Tickets.Type.VMRC* ticket contains the IP address or the DNS resolvable name of the vCenter server. This ticket requires installation of VMware Workstation, VMware Fusion or VMRC to be installed on the machine where the ticket has to be opened. This ticket can be acquired even when the VM is turned off. 
    ///
    ///  The *Vcenter.Vm.Console.Tickets.Type.WEBMKS* ticket contains the IP address of the DNS resolvable name of the ESX server. This ticket requires user to embed this ticket in a HTML page using VMware HTML Console SDK - https://www.vmware.com/support/developer/html-console This ticket can be acquired only when the VM is turned on.
    ///
    /// This operation was added in __vSphere API 7.0.0.2__.
    ///
    /// `POST /api/vcenter/vm/{vm}/console/tickets`
    ///
    /// Operation ID: `Vcenter.Vm.Console.Tickets_create`
    ///
    /// ## Parameters:
    ///
    /// ### vm
    /// Virtual machine identifier.
    ///
    /// The parameter must be an identifier for the resource type: `VirtualMachine`.
    ///
    /// ### body
    /// Specification for the console ticket to be created.
    ///
    ///
    /// ## Returns:
    ///
    /// Commonly used information about the virtual machine console ticket.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if the {@link CreateSpec#type) {@term field} contains a value that is not supported by the server.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState*** if the virtual machine is powered off and requested ticket type is *Vcenter.Vm.Console.Tickets.Type.WEBMKS*
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have the required privileges.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if the system reports an error while responding to the request.
    ///
    /// ***Vapi.Std.Errors.ResourceInaccessible*** if the virtual machine's configuration or execution state cannot be accessed.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the system is unable to communicate with a service to complete the request.
    pub fn create(
        &self,
        vm: &str,
        body: &crate::api::vcenter::vm::console::tickets::CreateSpec,
    ) -> C::Output<crate::api::vcenter::vm::console::tickets::Summary> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/vm/{vm}/console/tickets")
                .path(&vm)
                .body(&body)
                .json(),
        )
    }
}

