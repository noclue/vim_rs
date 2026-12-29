// Auto-generated API structs

/// The Vcenter.Host.Hardware.DirectPathDevices resource provides operations for querying and configuring the physical PCI (Peripheral Component Interconnect) devices on a host that provide resources that can be allocated to virtual machines.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct DirectPathDevices<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> DirectPathDevices<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Configures a DirectPath device on the given host.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Host.Config.PciPassthru`.
    ///
    /// `POST /api/vcenter/host/{host}/hardware/direct-path-devices?action=configure&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.Host.Hardware.DirectPathDevices_configure$Task`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// The host which has the specified DirectPath device.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### body
    /// The options for configuring the DirectPath device.
    ///
    ///
    /// ## Returns:
    ///
    /// Results of the configure operation.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if any of the input arguments are invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user is not authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have enough privileges to perform this operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified host or the device could not be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there are any runtime errors during device configuration.
    pub fn configure_task(
        &self,
        host: &str,
        body: &crate::api::vcenter::host::hardware::direct_path_devices::ConfigureSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/host/{host}/hardware/direct-path-devices?action=configure&vmw-task=true")
                .path(&host)
                .body(&body)
                .json(),
        )
    }

    /// Returns all the DirectPathDevices on the host.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/host/{host}/hardware/direct-path-devices`
    ///
    /// Operation ID: `Vcenter.Host.Hardware.DirectPathDevices_list`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host to be queried for its DirectPath devices.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// List of commonly used information for the host's DirectPath devices.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have authorization to view host.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a host with the given identifier cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there was an error retrieving the DirectPath devices.
    pub fn list(
        &self,
        host: &str,
        options: &crate::api::vcenter::host::hardware::direct_path_devices::ListOptions,
    ) -> C::Output<crate::api::vcenter::host::hardware::direct_path_devices::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/host/{host}/hardware/direct-path-devices")
                .path(&host)
                .query("devices", &options.devices)
                .query("iterationSpec", &options.iteration_spec)
                .query("listDetails", &options.list_details)
                .json(),
        )
    }
}

