// Auto-generated operation options

/// Optional inputs of [`Hardware::upgrade`].
#[derive(Debug, Default)]
pub struct UpgradeOptions {
    /// New virtual machine version.
    ///
    /// Possible values:
    ///   - `VMX_03`: Hardware version 3, first supported in ESXi 2.5.
    ///   - `VMX_04`: Hardware version 4, first supported in ESXi 3.0.
    ///   - `VMX_06`: Hardware version 6, first supported in WS 6.0.
    ///   - `VMX_07`: Hardware version 7, first supported in ESXi 4.0.
    ///   - `VMX_08`: Hardware version 8, first supported in ESXi 5.0.
    ///   - `VMX_09`: Hardware version 9, first supported in ESXi 5.1.
    ///   - `VMX_10`: Hardware version 10, first supported in ESXi 5.5.
    ///   - `VMX_11`: Hardware version 11, first supported in ESXi 6.0.
    ///   - `VMX_12`: Hardware version 12, first supported in Workstation 12.0.
    ///   - `VMX_13`: Hardware version 13, first supported in ESXi 6.5.
    ///   - `VMX_14`: Hardware version 14, first supported in ESXi 6.7.
    ///
    /// This constant was added in __vSphere API 6.7__.
    ///   - `VMX_15`: Hardware version 15, first supported in ESXi 6.7 Update 2.
    ///
    /// This constant was added in __vSphere API 6.7.2__.
    ///   - `VMX_16`: Hardware version 16, first supported in Workstation 15.0.
    ///
    /// This constant was added in __vSphere API 7.0.0.0__.
    ///   - `VMX_17`: Hardware version 17, first supported in ESXi 7.0.0-0.
    ///
    /// This constant was added in __vSphere API 7.0.0.0__.
    ///   - `VMX_18`: Hardware version 18, first supported in ESXi 7.0 U1.
    ///
    /// This constant was added in __vSphere API 7.0.1.0__.
    ///   - `VMX_19`: Hardware version 19, first supported in ESXi 7.0 U2.
    ///
    /// This constant was added in __vSphere API 7.0.2.0__.
    ///   - `VMX_20`: Hardware version 20, first supported in ESXi 8.0.0.1.
    ///
    /// This constant was added in __vSphere API 8.0.0.1__.
    ///   - `VMX_21`: Hardware version 21, first supported in ESXi 8.0 U2.
    ///
    /// This constant was added in __vSphere API 8.0.2.0__.
    ///   - `VMX_22`: Hardware version 22, first supported in ESXi 9.0.
    ///
    /// This constant was added in __vSphere API 9.0.0.0__.
    ///
    ///
    /// For more information see: *Vcenter.Vm.Hardware.Version*.
    ///
    /// If missing or `null`, defaults to the most recent virtual hardware version supported by the server.
    pub version: Option<crate::api::vcenter::vm::hardware::Version>,
}

