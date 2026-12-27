use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object type describes networking host configuration and
/// serves as the top level container for relevant networking
/// data objects.
#[derive(Clone)]
pub struct HostNetworkSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostNetworkSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Adds a port group to the virtual switch.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### portgrp
    /// -
    ///
    /// ## Errors:
    ///
    /// ***AlreadyExists***: if the port group already exists.
    /// 
    /// ***NotFound***: if the virtual switch does not exist.
    /// 
    /// ***InvalidArgument***: if the PortGroup vlanId is invalid. Valid vlanIds
    /// range from \[0,4095\], where 0 means no vlan tagging. Exception is
    /// also thrown if network policy is invalid.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn add_port_group(&self, portgrp: &crate::types::structs::HostPortGroupSpec) -> Result<()> {
        let input = crate::mo::host_network_system::AddPortGroupRequestType {portgrp, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "AddPortGroup", Some(&input))
    }
    /// Adds a virtual service console network adapter.
    /// 
    /// Returns the device of the
    /// VirtualNic.
    /// 
    /// IP configuration is required although it does not have to be enabled
    /// if the host is an ESX Server system.
    /// The dynamic privilege check will ensure that users have Host.Config.Network
    /// privilege on the host, and Network.Assign privilege on the connecting
    /// DVPortGroup, or DVS if connecting to a standalone DVPort.
    /// Network.Assign privilege is not required for operations on standard network
    /// or for operations performed directly on the host
    /// 
    /// See also *HostNetCapabilities.usesServiceConsoleNic*.
    ///
    /// ## Parameters:
    ///
    /// ### portgroup
    /// -
    ///
    /// ### nic
    /// -
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if the IP address or subnet mask in the IP
    /// configuration are invalid or the named PortGroup does not exist.
    /// 
    /// ***NotSupported***: if the host is not an ESX Server system.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn add_service_console_virtual_nic(&self, portgroup: &str, nic: &crate::types::structs::HostVirtualNicSpec) -> Result<String> {
        let input = crate::mo::host_network_system::AddServiceConsoleVirtualNicRequestType {portgroup, nic, };
        let bytes = self.client.invoke("", "HostNetworkSystem", &self.mo_id, "AddServiceConsoleVirtualNic", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Adds a virtual host/VMkernel network adapter.
    /// 
    /// Returns the device of the virtual
    /// network adapter.
    /// 
    /// IP configuration is required although it does not have to be enabled
    /// if the host is an ESX Server system.
    /// The dynamic privilege check will ensure that users have Host.Config.Network
    /// privilege on the host, and Network.Assign privilege on the connecting
    /// DVPortGroup, or DVS if connecting to a standalone DVPort.
    /// Network.Assign privilege is not required for operations on standard network
    /// or for operations performed directly on the host.
    ///
    /// ## Parameters:
    ///
    /// ### portgroup
    /// Note: Must be the empty string in case nic.distributedVirtualPort
    /// is set.
    ///
    /// ### nic
    /// -
    ///
    /// ## Errors:
    ///
    /// ***AlreadyExists***: if the portgroup already has a virtual network
    /// adapter.
    /// 
    /// ***InvalidArgument***: if the IP address or subnet mask in the IP
    /// configuration are invalid. In the case of an ESX Server system, DHCP is
    /// not supported and this exception will be thrown if DHCP is
    /// specified. Exception may also be thrown if the named PortGroup
    /// does not exist.
    /// 
    /// ***InvalidState***: if the an ipv6 address is specified in an ipv4 only
    /// system
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn add_virtual_nic(&self, portgroup: &str, nic: &crate::types::structs::HostVirtualNicSpec) -> Result<String> {
        let input = crate::mo::host_network_system::AddVirtualNicRequestType {portgroup, nic, };
        let bytes = self.client.invoke("", "HostNetworkSystem", &self.mo_id, "AddVirtualNic", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Adds a new virtual switch to the system with the given name.
    /// 
    /// The
    /// name must be unique with respect to other virtual switches on the
    /// host and is limited to 32 characters.
    /// 
    /// See also *HostNetworkSystem.UpdateVirtualSwitch*.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### vswitch_name
    /// -
    ///
    /// ### spec
    /// -
    ///
    /// ## Errors:
    ///
    /// ***AlreadyExists***: if the virtual switch already exists.
    /// 
    /// ***InvalidArgument***: if network vswitchName exceeds the maximum allowed
    /// length, or the number of ports specified falls out of valid range,
    /// or the network policy is invalid, or beacon configuration is invalid.
    /// 
    /// ***ResourceInUse***: if the physical network adapter being bridged
    /// is already in use.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn add_virtual_switch(&self, vswitch_name: &str, spec: Option<&crate::types::structs::HostVirtualSwitchSpec>) -> Result<()> {
        let input = crate::mo::host_network_system::AddVirtualSwitchRequestType {vswitch_name, spec, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "AddVirtualSwitch", Some(&input))
    }
    /// Requests network hint information for a physical network adapter.
    /// 
    /// A network hint is
    /// some information about the network to which the physical network
    /// adapter is attached. The method receives in a list of physical
    /// network adapter devices and returns an equal number of hints
    /// if some devices are provided. If the list of devices is empty,
    /// then the method accesses hints for all physical
    /// network adapters.
    /// 
    /// See also *HostNetCapabilities.supportsNetworkHints*, *PhysicalNic.device*.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Parameters:
    ///
    /// ### device
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if a specified physical network adapter does not exist.
    /// 
    /// ***InvalidArgument***: if the speed and duplexity combination is not valid
    /// for the current link driver.
    /// 
    /// ***NotSupported***: if the host is not an ESX Server system.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    #[inline]
    pub fn query_network_hint(&self, device: Option<&[String]>) -> Result<Option<Vec<crate::types::structs::PhysicalNicHintInfo>>> {
        let input = crate::mo::host_network_system::QueryNetworkHintRequestType {device, };
        let bytes_opt = self.client.invoke_optional("", "HostNetworkSystem", &self.mo_id, "QueryNetworkHint", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Refresh the network information and settings to pick up any changes
    /// that might have occurred.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    #[inline]
    pub fn refresh_network_system(&self) -> Result<()> {
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "RefreshNetworkSystem", None)
    }
    /// Removes port group from the virtual switch.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### pg_name
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the port group or virtual switch does not exist.
    /// 
    /// ***ResourceInUse***: if the port group can not be removed because there
    /// are virtual network adapters associated with it.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn remove_port_group(&self, pg_name: &str) -> Result<()> {
        let input = crate::mo::host_network_system::RemovePortGroupRequestType {pg_name, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "RemovePortGroup", Some(&input))
    }
    /// Removes a virtual service console network adapter.
    /// 
    /// See also *HostNetCapabilities.usesServiceConsoleNic*.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### device
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the virtual network adapter cannot be found.
    /// 
    /// ***NotSupported***: if the host is not an ESX Server system.
    /// 
    /// ***ResourceInUse***: if the network adapter is currently used
    /// by DHCP DNS.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn remove_service_console_virtual_nic(&self, device: &str) -> Result<()> {
        let input = crate::mo::host_network_system::RemoveServiceConsoleVirtualNicRequestType {device, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "RemoveServiceConsoleVirtualNic", Some(&input))
    }
    /// Removes a virtual host/VMkernel network adapter.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### device
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the virtual network adapter cannot be found.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn remove_virtual_nic(&self, device: &str) -> Result<()> {
        let input = crate::mo::host_network_system::RemoveVirtualNicRequestType {device, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "RemoveVirtualNic", Some(&input))
    }
    /// Removes an existing virtual switch from the system.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### vswitch_name
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the virtual switch does not exist.
    /// 
    /// ***ResourceInUse***: if there are virtual network adapters associated
    /// with the virtual switch.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn remove_virtual_switch(&self, vswitch_name: &str) -> Result<()> {
        let input = crate::mo::host_network_system::RemoveVirtualSwitchRequestType {vswitch_name, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "RemoveVirtualSwitch", Some(&input))
    }
    /// Restart the service console virtual network adapter interface.
    /// 
    /// If the service console virtual network adapter uses DHCP, restarting
    /// the interface may result it with a different IP configuration, or
    /// even fail to be brought up depending on the host system network
    /// configuration.
    /// 
    /// See also *HostNetCapabilities.usesServiceConsoleNic*.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### device
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the virtual network adapter cannot be found.
    /// 
    /// ***NotSupported***: if the host is not an ESX Server system.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn restart_service_console_virtual_nic(&self, device: &str) -> Result<()> {
        let input = crate::mo::host_network_system::RestartServiceConsoleVirtualNicRequestType {device, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "RestartServiceConsoleVirtualNic", Some(&input))
    }
    /// Assigns a value to a custom field.
    /// 
    /// The setCustomValue method requires
    /// whichever updatePrivilege is defined as one of the
    /// *CustomFieldDef.fieldInstancePrivileges*
    /// for the CustomFieldDef whose value is being changed.
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// The name of the field whose value is to be updated.
    ///
    /// ### value
    /// Value to be assigned to the custom field.
    #[inline]
    pub fn set_custom_value(&self, key: &str, value: &str) -> Result<()> {
        let input = crate::mo::host_network_system::SetCustomValueRequestType {key, value, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "setCustomValue", Some(&input))
    }
    /// Launch DPU(Data Processing Unit) failover for a given distributed virtual switch.
    /// 
    /// ***Since:*** vSphere API Release 8.0.3.0
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### dvs_name
    /// The name of the distributed virtual switch.
    ///
    /// ### target_dpu_alias
    /// The alias of the DPU to failover to.
    /// If not set, it will be determined by the system.
    /// At least one vmnic backed by the DPU needs to be associated to the
    /// standby uplink of the distributed virtual switch.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if the given distributed virtual switch is not configured
    /// in network offloading mode or the standby DPU is not available.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn start_dpu_failover(&self, dvs_name: &str, target_dpu_alias: Option<&str>) -> Result<()> {
        let input = crate::mo::host_network_system::StartDpuFailoverRequestType {dvs_name, target_dpu_alias, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "startDpuFailover", Some(&input))
    }
    /// Applies the IP route configuration for the service console.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### config
    /// -
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if any of the IP addresses are invalid.
    /// 
    /// ***NotSupported***: if the host is not an ESX Server system.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn update_console_ip_route_config(&self, config: &dyn crate::types::traits::HostIpRouteConfigTrait) -> Result<()> {
        let input = crate::mo::host_network_system::UpdateConsoleIpRouteConfigRequestType {config, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "UpdateConsoleIpRouteConfig", Some(&input))
    }
    /// Deprecated as of vSphere API 5.5, which is moved to
    /// each NetStackInstance. This API only works on the default NetStackInstance.
    /// 
    /// Applies the client-side DNS configuration.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### config
    /// -
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if any of the IP addresses are invalid, or
    /// for a DHCP DNS, if the DHCP virtual network adapter is not specified
    /// or the virtual network adapter specified is not DHCP enabled.
    /// 
    /// ***NotFound***: when the DHCP virtual network adapter specified does
    /// not exist.
    /// 
    /// ***NotSupported***: if the host is not an ESX Server system.
    /// 
    /// ***HostInDomain***: if an attempt is made to change the host or domain name
    /// while the host is part of a Windows domain.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    #[inline]
    pub fn update_dns_config(&self, config: &dyn crate::types::traits::HostDnsConfigTrait) -> Result<()> {
        let input = crate::mo::host_network_system::UpdateDnsConfigRequestType {config, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "UpdateDnsConfig", Some(&input))
    }
    /// Deprecated as of vSphere API 5.5, which is moved to
    /// each NetStackInstance. This API only works on the default NetStackInstance.
    /// 
    /// Applies the IP route configuration.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### config
    /// -
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if any of the IP addresses are invalid.
    /// 
    /// ***InvalidState***: if the an ipv6 address is specified in an ipv4 only
    /// system
    /// 
    /// ***NotSupported***: if the host is not an ESX Server system.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    #[inline]
    pub fn update_ip_route_config(&self, config: &dyn crate::types::traits::HostIpRouteConfigTrait) -> Result<()> {
        let input = crate::mo::host_network_system::UpdateIpRouteConfigRequestType {config, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "UpdateIpRouteConfig", Some(&input))
    }
    /// Deprecated as of vSphere API 5.5, which is moved to
    /// each NetStackInstance. This API only works on the default NetStackInstance.
    /// 
    /// Applies the IP route table configuration.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### config
    /// -
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if any of the IP addresses are invalid.
    /// 
    /// ***NotSupported***: if the host is not an ESX Server system.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    #[inline]
    pub fn update_ip_route_table_config(&self, config: &crate::types::structs::HostIpRouteTableConfig) -> Result<()> {
        let input = crate::mo::host_network_system::UpdateIpRouteTableConfigRequestType {config, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "UpdateIpRouteTableConfig", Some(&input))
    }
    /// Applies the network configuration.
    /// 
    /// This method operates primarily
    /// in two modes: **replace** or **modify** mode.
    /// 
    /// **replace**  
    /// When called in **replace** mode, this method applies the fully
    /// specified networking configuration to the networking system.
    /// 
    /// Upon successful completion of the call, the state of networking will
    /// match the configuration specified in **config**. In general, objects
    /// are created or destroyed to match the elements in the array of
    /// configurations. The identifier field in each element in an array of
    /// configurations is used to match an existing network entity.
    /// The state of existing network entities is patched to match that
    /// of the configuration.
    /// 
    /// An exception to this approach applies to the array of PhysicalNic.Config
    /// objects. The cardinality of physical network adapters cannot be
    /// changed through this
    /// operation. Thus, the identifier of every element in the array must match an
    /// existing PhysicalNic. If there are fewer elements in the array than
    /// there are existing PhysicalNics, then no change is made on the
    /// unreferenced PhysicalNic objects.
    /// 
    /// If the call fails, the networking error is returned as an exception
    /// and the state of networking reverts to the state prior to the start
    /// of the call.
    /// 
    /// **modify**
    /// When called in **modify** mode, only changes that are specified are
    /// made. For singleton entities like DnsConfig, the state is
    /// changed only if the data object is set. For array elements, there is
    /// an Operation field that indicates if the element should be added,
    /// removed, or edited. In the case of editing or removal, the entity
    /// must exist or an exception is thrown. In the case of adding, a
    /// specification needs to be provided.
    /// 
    /// It returns device names of vmkernel and service console virtual network
    /// adapter added to the system.
    /// 
    /// Currently, the only mode that is implemented is incremental mode.
    /// Only add operations are supported for instances. Singleton
    /// configuration is not supported.
    /// The dynamic privilege check will ensure that users have Host.Config.Network
    /// privilege on the host, and Network.Assign privilege on the connecting
    /// DVPortGroup, or DVS if connecting to a standalone DVPort.
    /// Network.Assign privilege is not required for operations on standard network
    /// or for operations performed directly on the host
    /// 
    /// See also *HostConfigChangeMode_enum*.
    ///
    /// ## Parameters:
    ///
    /// ### config
    /// -
    ///
    /// ### change_mode
    /// -
    ///
    /// ## Errors:
    ///
    /// ***AlreadyExists***: when a network entity specified in the configuration
    /// already exists.
    /// 
    /// ***NotFound***: when a network entity specified in the configuration
    /// already exists.
    /// 
    /// ***InvalidArgument***: if an invalid parameter is passed in for one
    /// of the networking objects.
    /// 
    /// ***NotSupported***: if modify mode is not used, a remove or set
    /// operation is specified for an instance, or a singleton entity
    /// is configured.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn update_network_config(&self, config: &crate::types::structs::HostNetworkConfig, change_mode: &str) -> Result<crate::types::structs::HostNetworkConfigResult> {
        let input = crate::mo::host_network_system::UpdateNetworkConfigRequestType {config, change_mode, };
        let bytes = self.client.invoke("", "HostNetworkSystem", &self.mo_id, "UpdateNetworkConfig", Some(&input))?;
        let result: crate::types::structs::HostNetworkConfigResult = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Configures link speed and duplexity.
    /// 
    /// If linkSpeed is not specified,
    /// physical network adapter will be set to autonegotiate.
    /// 
    /// See also *HostNetCapabilities.canSetPhysicalNicLinkSpeed*.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### device
    /// -
    ///
    /// ### link_speed
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the physical network adapter does not exist.
    /// 
    /// ***NotSupported***: if the host is not an ESX Server system.
    /// 
    /// ***InvalidArgument***: if the speed and duplexity is not one of the valid
    /// configurations.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn update_physical_nic_link_speed(&self, device: &str, link_speed: Option<&crate::types::structs::PhysicalNicLinkInfo>) -> Result<()> {
        let input = crate::mo::host_network_system::UpdatePhysicalNicLinkSpeedRequestType {device, link_speed, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "UpdatePhysicalNicLinkSpeed", Some(&input))
    }
    /// Reconfigures a port group on the virtual switch.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### pg_name
    /// -
    ///
    /// ### portgrp
    /// -
    ///
    /// ## Errors:
    ///
    /// ***AlreadyExists***: if the update causes the port group to conflict
    /// with an existing port group.
    /// 
    /// ***NotFound***: if the port group or virtual switch does not exist.
    /// 
    /// ***InvalidArgument***: if the PortGroup vlanId is invalid. Valid vlanIds
    /// range from \[0,4095\], where 0 means no vlan tagging. Exception is
    /// also thrown if network policy is invalid.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn update_port_group(&self, pg_name: &str, portgrp: &crate::types::structs::HostPortGroupSpec) -> Result<()> {
        let input = crate::mo::host_network_system::UpdatePortGroupRequestType {pg_name, portgrp, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "UpdatePortGroup", Some(&input))
    }
    /// Configures the IP configuration for a virtual service console network
    /// adapter.
    /// 
    /// IP configuration is required although it does not have to be enabled
    /// if the host is an ESX Server system.
    /// The dynamic privilege check will check that the users
    /// have Network.Assign privilege on the DVPortGroup
    /// or the DVS if the port resides on a DVPortGroup or is a stand-alone DVS port.
    /// 
    /// See also *HostNetCapabilities.usesServiceConsoleNic*.
    ///
    /// ## Parameters:
    ///
    /// ### device
    /// -
    ///
    /// ### nic
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the virtual network adapter cannot be found.
    /// 
    /// ***InvalidArgument***: if the IP address or subnet mask in the IP
    /// configuration are invalid or the named PortGroup does not exist.
    /// 
    /// ***NotSupported***: if the host is not an ESX Server system.
    /// 
    /// ***ResourceInUse***: if tries to turn of DHCP while the network
    /// adapter is currently used by DHCP DNS.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn update_service_console_virtual_nic(&self, device: &str, nic: &crate::types::structs::HostVirtualNicSpec) -> Result<()> {
        let input = crate::mo::host_network_system::UpdateServiceConsoleVirtualNicRequestType {device, nic, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "UpdateServiceConsoleVirtualNic", Some(&input))
    }
    /// Configures virtual host/VMkernel network adapter.
    /// 
    /// IP configuration is required although it does not have to be enabled
    /// if the host is an ESX Server system.
    /// The dynamic privilege check will ensure that users have Host.Config.Network
    /// privilege on the host, and Network.Assign privilege on the connecting
    /// DVPortGroup, or DVS if connecting to a standalone DVPort.
    /// Network.Assign privilege is not required for operations on standard network
    /// or for operations performed directly on the host.
    ///
    /// ## Parameters:
    ///
    /// ### device
    /// -
    ///
    /// ### nic
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the virtual network adapter cannot be found.
    /// 
    /// ***InvalidArgument***: if the IP address or subnet mask in the IP
    /// configuration are invalid. In the case of an ESX Server
    /// system, DHCP is
    /// not supported and this exception is thrown if DHCP is
    /// specified. Exception may also be thrown if the named PortGroup
    /// does not exist.
    /// 
    /// ***InvalidState***: if the an ipv6 address is specified in an ipv4 only
    /// system
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn update_virtual_nic(&self, device: &str, nic: &crate::types::structs::HostVirtualNicSpec) -> Result<()> {
        let input = crate::mo::host_network_system::UpdateVirtualNicRequestType {device, nic, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "UpdateVirtualNic", Some(&input))
    }
    /// Updates the properties of the virtual switch.
    /// 
    /// If the bridge is NULL, the configuration will be unset.
    /// 
    /// If a network adapter is listed in the active or standby list, then
    /// changing the set of network adapters to which the physical network
    /// adapter is associated may have a side effect of changing the network
    /// adapter order policy. If a network adapter is removed from
    /// the bridge configuration, then the network adapter is removed
    /// from the network
    /// adapter teaming order.
    /// 
    /// The BondBridge configuration is the only valid bridge configuration for
    /// an ESX Server system.
    /// 
    /// See also *HostNicOrderPolicy*.
    /// 
    /// ***Required privileges:*** Host.Config.Network
    ///
    /// ## Parameters:
    ///
    /// ### vswitch_name
    /// -
    ///
    /// ### spec
    /// -
    ///
    /// ## Errors:
    ///
    /// ***ResourceInUse***: if the physical network adapter being bridged is
    /// already in use.
    /// 
    /// ***NotFound***: if the virtual switch does not exist.
    /// 
    /// ***InvalidArgument***: if the bridge parameter is bad or the network policy
    /// is invalid or does not exist or the number of ports specified falls
    /// out of valid range, or the beacon configuration is invalid.
    /// 
    /// ***NotSupported***: if network adapter teaming policy is set but
    /// is not supported.
    /// 
    /// ***HostConfigFault***: for all other configuration failures.
    /// 
    /// ***MethodDisabled***: if the host's current flavor of partial
    /// maintenance mode has been configured to block this operation.
    #[inline]
    pub fn update_virtual_switch(&self, vswitch_name: &str, spec: &crate::types::structs::HostVirtualSwitchSpec) -> Result<()> {
        let input = crate::mo::host_network_system::UpdateVirtualSwitchRequestType {vswitch_name, spec, };
        self.client.invoke_void("", "HostNetworkSystem", &self.mo_id, "UpdateVirtualSwitch", Some(&input))
    }
    /// List of custom field definitions that are valid for the object's type.
    /// 
    /// The fields are sorted by *CustomFieldDef.name*.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn available_field(&self) -> Result<Option<Vec<crate::types::structs::CustomFieldDef>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostNetworkSystem", &self.mo_id, "availableField")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Capability vector indicating the available product features.
    #[inline]
    pub fn capabilities(&self) -> Result<Option<crate::types::structs::HostNetCapabilities>> {
        let pv_opt = self.client.fetch_property_raw("", "HostNetworkSystem", &self.mo_id, "capabilities")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// IP route configuration for the service console.
    /// 
    /// The IP route
    /// configuration is global to the entire host. This property is
    /// set only if
    /// IP routing can be configured for the service console.
    #[inline]
    pub fn console_ip_route_config(&self) -> Result<Option<Box<dyn crate::types::traits::HostIpRouteConfigTrait>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostNetworkSystem", &self.mo_id, "consoleIpRouteConfig")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Deprecated as of vSphere API 5.5, which is moved to
    /// each NetStackInstance. This only works on the default NetStackInstance.
    /// 
    /// Client-side DNS configuration.
    #[inline]
    pub fn dns_config(&self) -> Result<Option<Box<dyn crate::types::traits::HostDnsConfigTrait>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostNetworkSystem", &self.mo_id, "dnsConfig")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Deprecated as of vSphere API 5.5, which is moved to
    /// each NetStackInstance. This only works on the default NetStackInstance.
    /// 
    /// The IP route configuration.
    #[inline]
    pub fn ip_route_config(&self) -> Result<Option<Box<dyn crate::types::traits::HostIpRouteConfigTrait>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostNetworkSystem", &self.mo_id, "ipRouteConfig")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Network configuration information.
    /// 
    /// This information can be applied
    /// using the *updateNetworkConfig()* method. The
    /// information is a strict subset of the information available in NetworkInfo.
    /// 
    /// See also *HostNetworkInfo*.
    #[inline]
    pub fn network_config(&self) -> Result<Option<crate::types::structs::HostNetworkConfig>> {
        let pv_opt = self.client.fetch_property_raw("", "HostNetworkSystem", &self.mo_id, "networkConfig")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// The network configuration and runtime information.
    #[inline]
    pub fn network_info(&self) -> Result<Option<crate::types::structs::HostNetworkInfo>> {
        let pv_opt = self.client.fetch_property_raw("", "HostNetworkSystem", &self.mo_id, "networkInfo")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Deprecated as of VI API 4.0, the system defaults will be used.
    /// 
    /// The offload capabilities available on this server.
    #[inline]
    pub fn offload_capabilities(&self) -> Result<Option<crate::types::structs::HostNetOffloadCapabilities>> {
        let pv_opt = self.client.fetch_property_raw("", "HostNetworkSystem", &self.mo_id, "offloadCapabilities")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// List of custom field values.
    /// 
    /// Each value uses a key to associate
    /// an instance of a *CustomFieldStringValue* with
    /// a custom field definition.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn value(&self) -> Result<Option<Vec<Box<dyn crate::types::traits::CustomFieldValueTrait>>>> {
        let pv_opt = self.client.fetch_property_raw("", "HostNetworkSystem", &self.mo_id, "value")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
