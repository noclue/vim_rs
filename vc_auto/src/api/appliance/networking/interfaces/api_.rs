// Auto-generated API structs

/// The Appliance.Networking.Interfaces.Ipv4 resource provides operations to perform IPv4 network configuration for interfaces.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Ipv4<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Ipv4<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get IPv4 network configuration for specific NIC.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/networking/interfaces/{interface_name}/ipv4`
    ///
    /// Operation ID: `Appliance.Networking.Interfaces.Ipv4_get`
    ///
    /// ## Parameters:
    ///
    /// ### interface_name
    /// The Network interface to query, for example, "nic0".
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.networking.interfaces`.
    ///
    ///
    /// ## Returns:
    ///
    /// The IPv4 configuration for the queried NIC.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified NIC is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn get(&self, interface_name: &str) -> C::Output<crate::api::appliance::networking::interfaces::ipv_4::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/networking/interfaces/{interface_name}/ipv4")
                .path(&interface_name)
                .json(),
        )
    }

    /// Set IPv4 network configuration for specific network interface.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PUT /api/appliance/networking/interfaces/{interface_name}/ipv4`
    ///
    /// Operation ID: `Appliance.Networking.Interfaces.Ipv4_set`
    ///
    /// ## Parameters:
    ///
    /// ### interface_name
    /// Network interface to update, for example, "nic0".
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.networking.interfaces`.
    ///
    /// ### body
    /// The IPv4 Network configuration to set.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the IP is used as PNID
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified NIC is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceBusy*** if the specified NIC is busy.
    ///
    /// ***Vapi.Std.Errors.Error*** Generic error.
    pub fn set(
        &self,
        interface_name: &str,
        body: &crate::api::appliance::networking::interfaces::ipv_4::Config,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/networking/interfaces/{interface_name}/ipv4")
                .path(&interface_name)
                .body(&body)
                .empty(),
        )
    }
}

/// The Appliance.Networking.Interfaces.Ipv6 resource provides operations to perform IPv6 network configuration for interfaces.
///
/// This resource was added in __vSphere API 6.7__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Ipv6<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Ipv6<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get IPv6 network configuration for specific interface.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `GET /api/appliance/networking/interfaces/{interface_name}/ipv6`
    ///
    /// Operation ID: `Appliance.Networking.Interfaces.Ipv6_get`
    ///
    /// ## Parameters:
    ///
    /// ### interface_name
    /// Network interface to query, for example, "nic0".
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.networking.interfaces`.
    ///
    ///
    /// ## Returns:
    ///
    /// IPv6 configuration.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified NIC is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: Generic error.
    pub fn get(&self, interface_name: &str) -> C::Output<crate::api::appliance::networking::interfaces::ipv_6::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/appliance/networking/interfaces/{interface_name}/ipv6")
                .path(&interface_name)
                .json(),
        )
    }

    /// Set IPv6 network configuration for specific interface.
    ///
    /// This operation was added in __vSphere API 6.7__.
    ///
    /// `PUT /api/appliance/networking/interfaces/{interface_name}/ipv6`
    ///
    /// Operation ID: `Appliance.Networking.Interfaces.Ipv6_set`
    ///
    /// ## Parameters:
    ///
    /// ### interface_name
    /// Network interface to update, for example, "nic0".
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.appliance.networking.interfaces`.
    ///
    /// ### body
    /// The IPv6 configuration.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: The specified NIC is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceBusy*** The specified NIC is busy.
    ///
    /// ***Vapi.Std.Errors.Error*** Generic error.
    pub fn set(
        &self,
        interface_name: &str,
        body: &crate::api::appliance::networking::interfaces::ipv_6::Config,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/appliance/networking/interfaces/{interface_name}/ipv6")
                .path(&interface_name)
                .body(&body)
                .empty(),
        )
    }
}

