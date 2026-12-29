// Auto-generated operation options

/// Optional inputs of [`DirectPathDevices::list`].
#[derive(Debug, Default)]
pub struct ListOptions {
    /// Set of device IDs to query.
    ///
    /// This property was added in __vSphere API 9.1.0.0__.
    pub devices: Vec<String>,
    /// Allows clients to iterate over the results.
    ///
    /// If missing or `null`, then see *Vcenter.Host.Hardware.DirectPathDevices.IterationSpec* for default behavior details.
    pub iteration_spec: Option<crate::api::vcenter::host::hardware::direct_path_devices::IterationSpec>,
    /// Allows clients to request additional data to be included in the *GET /vcenter/host/{host}/hardware/direct-path-devices* operation output.
    ///
    /// If missing or `null`, then see *Vcenter.Host.Hardware.DirectPathDevices.ListDetails* for default behavior details.
    pub list_details: Option<crate::api::vcenter::host::hardware::direct_path_devices::ListDetails>,
}

