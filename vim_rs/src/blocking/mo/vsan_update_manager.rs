use crate::blocking::Client;
use crate::core::client::Result;
/// Generic engine that can install VIBs onto ESX (optimized for vSAN clusters)
/// using either rolling installs or one-shot.
/// 
/// In addition to VIBs, it can also
/// install firmware updates for select hardware. The Managed Entity can be
/// accessed through MOID of vsan-update-manager, through vSAN service at ESXi
/// host side.
#[derive(Clone)]
pub struct VsanUpdateManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl VsanUpdateManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Deprecated as of vSphere API 8.0.
    /// 
    /// Takes a list of VIBs, firmwares, and installs those VIBs/FWs on the hosts
    /// referenced in the VIB/FW specs.
    /// 
    /// If a scan has previously been performed,
    /// the results can be passed in. If not provided, a scan is done implicitly.
    /// Install may require ESX maintenance mode, and reboots, depending on the VIB
    /// to be installed and the state of the host. Any firmware update will always
    /// require maintenance mode and a host reboot.
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Optional cluster this scan is happening in reference to.
    /// 
    /// ***Required privileges:*** Host.Config.Storage Host.Config.Settings
    /// 
    /// Refers instance of *ComputeResource*.
    ///
    /// ### vib_specs
    /// List of VIB specs to installed (context is always a single host)
    ///
    /// ### scan_results
    /// List of VIB scan results obtained from VsanVibScan()
    ///
    /// ### firmware_specs
    /// List of Firmware spec to be installed (context is always
    /// a single host and vmhba)
    ///
    /// ### maintenance_spec
    /// Maintenance spec to pass to EnterMaintenanceMode\_Task()
    /// In case of non-rolling installs, no other vSAN action
    /// than 'noAction' is allowed.
    ///
    /// ### rolling
    /// True (default) means a 1-host-at-a-time rolling install
    /// will be performed.
    ///
    /// ### no_sig_check
    /// Skip signature checking, should not be used outside of
    /// fully trusted test environments. Default: False
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn vsan_vib_install_task(&self, cluster: Option<&crate::types::structs::ManagedObjectReference>, vib_specs: Option<&[crate::types::structs::VsanVibSpec]>, scan_results: Option<&[crate::types::structs::VsanVibScanResult]>, firmware_specs: Option<&[crate::types::structs::VsanHclFirmwareUpdateSpec]>, maintenance_spec: Option<&crate::types::structs::HostMaintenanceSpec>, rolling: Option<bool>, no_sig_check: Option<bool>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::vsan_update_manager::VsanVibInstallRequestType {cluster, vib_specs, scan_results, firmware_specs, maintenance_spec, rolling, no_sig_check, };
        let bytes = self.client.invoke("vsan", "VsanUpdateManager", &self.mo_id, "VsanVibInstall_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Performs pre-flight checks for a VIB install.
    /// 
    /// Details of checks performed
    /// are documented in the result structure.
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Cluster for which to perform preflight check
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ComputeResource*.
    ///
    /// ## Returns:
    ///
    /// Preflight check results
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn vsan_vib_install_preflight_check(&self, cluster: Option<&crate::types::structs::ManagedObjectReference>) -> Result<crate::types::structs::VsanVibInstallPreflightStatus> {
        let input = crate::mo::vsan_update_manager::VsanVibInstallPreflightCheckRequestType {cluster, };
        let bytes = self.client.invoke("vsan", "VsanUpdateManager", &self.mo_id, "VsanVibInstallPreflightCheck", Some(&input))?;
        let result: crate::types::structs::VsanVibInstallPreflightStatus = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Takes a list of VIBs and a list of hosts, and determines which VIBs would
    /// be installed, what the requirements are (e.g.
    /// 
    /// maintenance mode, reboot)
    /// and which existing VIBs (if any) they are overriding. Doesn't perform any
    /// actual install, but instead just provides information on "what if".
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// Optional cluster this scan is happening in reference to.
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ComputeResource*.
    ///
    /// ### vib_specs
    /// List of VIB specs to check (one entry per host)
    ///
    /// ## Returns:
    ///
    /// List of VIBs that would be installed. Each such result is for a
    /// single host, single VIB.
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn vsan_vib_scan(&self, cluster: Option<&crate::types::structs::ManagedObjectReference>, vib_specs: &[crate::types::structs::VsanVibSpec]) -> Result<Option<Vec<crate::types::structs::VsanVibScanResult>>> {
        let input = crate::mo::vsan_update_manager::VsanVibScanRequestType {cluster, vib_specs, };
        let bytes_opt = self.client.invoke_optional("vsan", "VsanUpdateManager", &self.mo_id, "VsanVibScan", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
}
