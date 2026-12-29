// Auto-generated enums

/// The Esx.Settings.Clusters.Vms.Solutions.IssueInfo.IssueType enumerated type defines the type of the issues.
///
/// Possible values:
///   - `VM_POWERED_ON`: The System VM is expected to be powered-off, but it is powered-on. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM power-off the System VM.
///   - `VM_POWERED_OFF`: The System VM is expected to be powered-on, but it is powered-off. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM power-on the System VM.
///   - `VM_SUSPENDED`: The System VM is expected to be powered-on, but it is suspended. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM power-on the System VM.
///   - `VM_INACCESSIBLE`: The System VM is expected to be connected, but it is inaccessible. To remediate the deployment, remove the VM and re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy the System VM or do the necessary changes to ensure that the connection state of the VM is (vim.ConnectionState#connected). 
///
///  NOTE: When the HA is enabled on the cluster this may be transient state and automatically remediated.
///   - `VM_CORRUPTED`: The System VM is corrupted. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM delete the System VM and redeploys it.
///   - `VM_NOT_DEPLOYED`: The System VM has not been deployed because of an unexpected error. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy the System VM.
///   - `VM_NOT_REMOVED`: The System VM has not been deployed because of an unexpected error. To remediate the deployment, manually remove the VM or re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the System VM removal.
///   - `VM_DATASTORE_MISSING`: The System VM has not been deployed because the configured datastore for it is missing on the host. To unblock the System VM deployment, provide a proper datastore in the Esx.Settings.Clusters.Vms.SolutionSpec. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM to redeploy the System VM.
///   - `VM_NETWORK_MISSING`: The System VM has not been deployed because the configured network for it is missing on the host. To unblock the System VM deployment provide a proper network in the Esx.Settings.Clusters.Vms.SolutionSpec. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy the System VM.
///   - `OVF_INVALID_FORMAT`: The System VM has not been deployed because the provided Esx.Settings.Clusters.Vms.OvfResource part of Esx.Settings.Clusters.Vms.SolutionSpec contains an invalid OVF. To unblock the System VM deployment provide a new Esx.Settings.Clusters.Vms.OvfResource with valid OVF. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy the System VM.
///   - `OVF_INVALID_PROPERTY`: The System VM is expected to be deployed or reconfigured, but an OVF property is either missing or has an invalid value. To unblock the System VM deployment or reconfiguration, provide a new ovfDescriptorProperties in the Esx.Settings.Clusters.Vms.SolutionSpec. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy or reconfigure the System VM.
///   - `OVF_CANNOT_ACCESS`: The System VM has not been deployed because vLCM is not able to access the OVF package. To unblock the System VM deployment, provide a proper accessible Esx.Settings.Clusters.Vms.OvfResource. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy the System VM.
///   - `OVF_CERTIFICATE_NOT_TRUSTED`: The System VM has not been deployed because vLCM is not able to make successful SSL trust verification of the server certificate when establishing connection to the provided OVF package. To unblock the System VM deployment, provide a valid certificate or ensure the server certificate is signed by a CA trusted by the system. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy the System VM.
///   - `INSUFFICIENT_SPACE`: The System VM has not been deployed because the configured System VM datastore does not have enough free space. To unblock the System VM deployment, make enough free space on the datastore or provide a new datastore in the Esx.Settings.Clusters.Vms.SolutionSpec. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy the System VM.
///   - `INSUFFICIENT_RESOURCES`: The System VM has not been powered-on because the cluster does not have enough free CPU or memory resources. To unblock the System VM power-on, make enough CPU and memory resources available. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM power-on the System VM.
///   - `HOST_IN_MAINTENANCE_MODE`: A System VM operation has not been initiated because the host is in maintenance mode. To unblock the System VM operation, move the host out of maintenance mode. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
///   - `HOST_IN_PARTIAL_MAINTENANCE_MODE`: A System VM operation has not been initiated because the host is in partial maintenance mode. To unblock the System VM operation, move the host out of partial maintenance mode. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
///   - `HOST_IN_STAND_BY_MODE`: A System VM operation has not been initiated because the host is in stand by mode. To unblock the System VM operation, move the host out of stand by mode. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
///   - `HOST_NOT_REACHABLE`: A System VM operation has not been initiated because the host is not reachable from vCenter Server. Any operation on the affected host is not possible. Typical reasons are disconnected or powered-off host. To unblock the System VM operation, reconnect and powered-on the host. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
///   - `VM_INVALID_CONFIG`: A System VM operation has not been initiated because the System VM has an invalid configuration. To unblock the System VM operation, inspect and correct the System VM configuration as necessary. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
///   - `VMS_DISABLED`: System VMs are disabled on the cluster via internal ESX Agent Manager (EAM) API (eam.EsxtAgentManager#disable). The present System VMs in the cluster are powered-off. No new System VMs are created. Modifications of the desired speification are not permitted. 
///
///  This issue cannot be remediated via vLCM API. Remediation requires the System VMs to be enabled on the cluster via internal EAM API (eam.EsxAgentManager#enable). As result, the present System VMs are powered-on, Modifications of the desired specification are permitted. 
///
///  Enabling and disabling the System VMs operations on the cluster is operated by vSAN Cluster Shutdown and Start-up workflows. Refer to vSAN Cluster Shutdown and Start-up documentation. 
///
///  NOTE: In future versions of vLCM, Enabling and disabling the System VM operations will happen via internal vLCM APIs.
///   - `VM_LIFECYCLE_HOOK_TIMED_OUT`: The System VM deployment is not completed because the System VM lifecycle hook has not been processed in the configured *Esx.Settings.Clusters.Vms.LifecycleHookConfig.timeout*. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* and process again the VM lifecycle hook.
///   - `VM_LIFECYCLE_HOOK_FAILED`: The System VM deployment is not completed because the System VM lifecycle hook has been failed by the client. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* and process again the VM lifecycle hook.
///   - `VM_PROTECTED`: The System VM deployment is not completed because the System VM is protected from modifications (example: VM is in a process of vSphere HA recovery). To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
///   - `VM_LIFECYCLE_HOOK_DYNAMIC_UPDATE_FAILED`: The System VM deployment is not completed because the System VM lifecycle hook dynamic update has failed. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
///
/// This constant was added in __vSphere API 9.1.0.0__.
///   - `CLUSTER_TRANSITION_FAILED`: The System VM deployment is not completed because the System VM failed to transition to the target cluster. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
///
/// This constant was added in __vSphere API 9.1.0.0__.
///   - `TRANSITION_FAILED`: The System VM deployment is not completed because the Agent failed to transition to a System VM. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
///
/// This constant was added in __vSphere API 9.1.0.0__.
///
///
/// This enumeration was added in __vSphere API 9.0.0.0__.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum IssueType {
    /// The System VM is expected to be powered-off, but it is powered-on. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM power-off the System VM.
    VmPoweredOn,
    /// The System VM is expected to be powered-on, but it is powered-off. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM power-on the System VM.
    VmPoweredOff,
    /// The System VM is expected to be powered-on, but it is suspended. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM power-on the System VM.
    VmSuspended,
    /// The System VM is expected to be connected, but it is inaccessible. To remediate the deployment, remove the VM and re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy the System VM or do the necessary changes to ensure that the connection state of the VM is (vim.ConnectionState#connected). 
    ///
    ///  NOTE: When the HA is enabled on the cluster this may be transient state and automatically remediated.
    VmInaccessible,
    /// The System VM is corrupted. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM delete the System VM and redeploys it.
    VmCorrupted,
    /// The System VM has not been deployed because of an unexpected error. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy the System VM.
    VmNotDeployed,
    /// The System VM has not been deployed because of an unexpected error. To remediate the deployment, manually remove the VM or re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the System VM removal.
    VmNotRemoved,
    /// The System VM has not been deployed because the configured datastore for it is missing on the host. To unblock the System VM deployment, provide a proper datastore in the Esx.Settings.Clusters.Vms.SolutionSpec. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM to redeploy the System VM.
    VmDatastoreMissing,
    /// The System VM has not been deployed because the configured network for it is missing on the host. To unblock the System VM deployment provide a proper network in the Esx.Settings.Clusters.Vms.SolutionSpec. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy the System VM.
    VmNetworkMissing,
    /// The System VM has not been deployed because the provided Esx.Settings.Clusters.Vms.OvfResource part of Esx.Settings.Clusters.Vms.SolutionSpec contains an invalid OVF. To unblock the System VM deployment provide a new Esx.Settings.Clusters.Vms.OvfResource with valid OVF. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy the System VM.
    OvfInvalidFormat,
    /// The System VM is expected to be deployed or reconfigured, but an OVF property is either missing or has an invalid value. To unblock the System VM deployment or reconfiguration, provide a new ovfDescriptorProperties in the Esx.Settings.Clusters.Vms.SolutionSpec. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy or reconfigure the System VM.
    OvfInvalidProperty,
    /// The System VM has not been deployed because vLCM is not able to access the OVF package. To unblock the System VM deployment, provide a proper accessible Esx.Settings.Clusters.Vms.OvfResource. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy the System VM.
    OvfCannotAccess,
    /// The System VM has not been deployed because vLCM is not able to make successful SSL trust verification of the server certificate when establishing connection to the provided OVF package. To unblock the System VM deployment, provide a valid certificate or ensure the server certificate is signed by a CA trusted by the system. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy the System VM.
    OvfCertificateNotTrusted,
    /// The System VM has not been deployed because the configured System VM datastore does not have enough free space. To unblock the System VM deployment, make enough free space on the datastore or provide a new datastore in the Esx.Settings.Clusters.Vms.SolutionSpec. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM redeploy the System VM.
    InsufficientSpace,
    /// The System VM has not been powered-on because the cluster does not have enough free CPU or memory resources. To unblock the System VM power-on, make enough CPU and memory resources available. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM power-on the System VM.
    InsufficientResources,
    /// A System VM operation has not been initiated because the host is in maintenance mode. To unblock the System VM operation, move the host out of maintenance mode. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
    HostInMaintenanceMode,
    /// A System VM operation has not been initiated because the host is in partial maintenance mode. To unblock the System VM operation, move the host out of partial maintenance mode. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
    HostInPartialMaintenanceMode,
    /// A System VM operation has not been initiated because the host is in stand by mode. To unblock the System VM operation, move the host out of stand by mode. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
    HostInStandByMode,
    /// A System VM operation has not been initiated because the host is not reachable from vCenter Server. Any operation on the affected host is not possible. Typical reasons are disconnected or powered-off host. To unblock the System VM operation, reconnect and powered-on the host. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
    HostNotReachable,
    /// A System VM operation has not been initiated because the System VM has an invalid configuration. To unblock the System VM operation, inspect and correct the System VM configuration as necessary. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
    VmInvalidConfig,
    /// System VMs are disabled on the cluster via internal ESX Agent Manager (EAM) API (eam.EsxtAgentManager#disable). The present System VMs in the cluster are powered-off. No new System VMs are created. Modifications of the desired speification are not permitted. 
    ///
    ///  This issue cannot be remediated via vLCM API. Remediation requires the System VMs to be enabled on the cluster via internal EAM API (eam.EsxAgentManager#enable). As result, the present System VMs are powered-on, Modifications of the desired specification are permitted. 
    ///
    ///  Enabling and disabling the System VMs operations on the cluster is operated by vSAN Cluster Shutdown and Start-up workflows. Refer to vSAN Cluster Shutdown and Start-up documentation. 
    ///
    ///  NOTE: In future versions of vLCM, Enabling and disabling the System VM operations will happen via internal vLCM APIs.
    VmsDisabled,
    /// The System VM deployment is not completed because the System VM lifecycle hook has not been processed in the configured *Esx.Settings.Clusters.Vms.LifecycleHookConfig.timeout*. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* and process again the VM lifecycle hook.
    VmLifecycleHookTimedOut,
    /// The System VM deployment is not completed because the System VM lifecycle hook has been failed by the client. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* and process again the VM lifecycle hook.
    VmLifecycleHookFailed,
    /// The System VM deployment is not completed because the System VM is protected from modifications (example: VM is in a process of vSphere HA recovery). To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
    VmProtected,
    /// The System VM deployment is not completed because the System VM lifecycle hook dynamic update has failed. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
    ///
    /// This constant was added in __vSphere API 9.1.0.0__.
    VmLifecycleHookDynamicUpdateFailed,
    /// The System VM deployment is not completed because the System VM failed to transition to the target cluster. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
    ///
    /// This constant was added in __vSphere API 9.1.0.0__.
    ClusterTransitionFailed,
    /// The System VM deployment is not completed because the Agent failed to transition to a System VM. To remediate the deployment, re-invoke *POST /esx/settings/clusters/{cluster}/vms/solutions?action=apply* to have vLCM retry the operation.
    ///
    /// This constant was added in __vSphere API 9.1.0.0__.
    TransitionFailed,
    /// Enumeration value not known at compile time.
    Other_(String),
}

// Generated by midiserde_codegen 0.2.0.
// Minimum runtime: midiserde 0.2.0.
// direction: both; unknown: string_variant
const _: () = {
    ::midiserde::protocol::make_place!(MidiserdePlace);
    fn midiserde_classify(midiserde_text: &::core::primitive::str) -> IssueType {
        const KEYS: &[(&::core::primitive::str, ::core::primitive::usize)] = &[
            ("CLUSTER_TRANSITION_FAILED", 0usize),
            ("HOST_IN_MAINTENANCE_MODE", 1usize),
            ("HOST_IN_PARTIAL_MAINTENANCE_MODE", 2usize),
            ("HOST_IN_STAND_BY_MODE", 3usize),
            ("HOST_NOT_REACHABLE", 4usize),
            ("INSUFFICIENT_RESOURCES", 5usize),
            ("INSUFFICIENT_SPACE", 6usize),
            ("OVF_CANNOT_ACCESS", 7usize),
            ("OVF_CERTIFICATE_NOT_TRUSTED", 8usize),
            ("OVF_INVALID_FORMAT", 9usize),
            ("OVF_INVALID_PROPERTY", 10usize),
            ("TRANSITION_FAILED", 11usize),
            ("VMS_DISABLED", 12usize),
            ("VM_CORRUPTED", 13usize),
            ("VM_DATASTORE_MISSING", 14usize),
            ("VM_INACCESSIBLE", 15usize),
            ("VM_INVALID_CONFIG", 16usize),
            ("VM_LIFECYCLE_HOOK_DYNAMIC_UPDATE_FAILED", 17usize),
            ("VM_LIFECYCLE_HOOK_FAILED", 18usize),
            ("VM_LIFECYCLE_HOOK_TIMED_OUT", 19usize),
            ("VM_NETWORK_MISSING", 20usize),
            ("VM_NOT_DEPLOYED", 21usize),
            ("VM_NOT_REMOVED", 22usize),
            ("VM_POWERED_OFF", 23usize),
            ("VM_POWERED_ON", 24usize),
            ("VM_PROTECTED", 25usize),
            ("VM_SUSPENDED", 26usize),
        ];
        let midiserde_at = KEYS
            .partition_point(|midiserde_probe| midiserde_probe.0 < midiserde_text);
        if midiserde_at < KEYS.len() && KEYS[midiserde_at].0 == midiserde_text {
            match KEYS[midiserde_at].1 {
                0usize => IssueType::ClusterTransitionFailed,
                1usize => IssueType::HostInMaintenanceMode,
                2usize => IssueType::HostInPartialMaintenanceMode,
                3usize => IssueType::HostInStandByMode,
                4usize => IssueType::HostNotReachable,
                5usize => IssueType::InsufficientResources,
                6usize => IssueType::InsufficientSpace,
                7usize => IssueType::OvfCannotAccess,
                8usize => IssueType::OvfCertificateNotTrusted,
                9usize => IssueType::OvfInvalidFormat,
                10usize => IssueType::OvfInvalidProperty,
                11usize => IssueType::TransitionFailed,
                12usize => IssueType::VmsDisabled,
                13usize => IssueType::VmCorrupted,
                14usize => IssueType::VmDatastoreMissing,
                15usize => IssueType::VmInaccessible,
                16usize => IssueType::VmInvalidConfig,
                17usize => IssueType::VmLifecycleHookDynamicUpdateFailed,
                18usize => IssueType::VmLifecycleHookFailed,
                19usize => IssueType::VmLifecycleHookTimedOut,
                20usize => IssueType::VmNetworkMissing,
                21usize => IssueType::VmNotDeployed,
                22usize => IssueType::VmNotRemoved,
                23usize => IssueType::VmPoweredOff,
                24usize => IssueType::VmPoweredOn,
                25usize => IssueType::VmProtected,
                26usize => IssueType::VmSuspended,
                _ => IssueType::Other_(::std::borrow::ToOwned::to_owned(midiserde_text)),
            }
        } else {
            IssueType::Other_(::std::borrow::ToOwned::to_owned(midiserde_text))
        }
    }
    impl ::midiserde::Deserialize for IssueType {
        fn begin(
            midiserde_value: &mut ::core::option::Option<Self>,
        ) -> &mut dyn ::midiserde::protocol::de::Visitor {
            MidiserdePlace::new(midiserde_value)
        }
    }
    impl ::midiserde::protocol::de::Visitor for MidiserdePlace<IssueType> {
        fn string(
            &mut self,
            midiserde_text: &::core::primitive::str,
        ) -> ::midiserde::protocol::Result<()> {
            let midiserde_value = midiserde_classify(midiserde_text);
            self.out = ::core::option::Option::Some(midiserde_value);
            ::core::result::Result::Ok(())
        }
    }
    fn midiserde_wire(midiserde_this: &IssueType) -> &::core::primitive::str {
        match midiserde_this {
            IssueType::VmPoweredOn => "VM_POWERED_ON",
            IssueType::VmPoweredOff => "VM_POWERED_OFF",
            IssueType::VmSuspended => "VM_SUSPENDED",
            IssueType::VmInaccessible => "VM_INACCESSIBLE",
            IssueType::VmCorrupted => "VM_CORRUPTED",
            IssueType::VmNotDeployed => "VM_NOT_DEPLOYED",
            IssueType::VmNotRemoved => "VM_NOT_REMOVED",
            IssueType::VmDatastoreMissing => "VM_DATASTORE_MISSING",
            IssueType::VmNetworkMissing => "VM_NETWORK_MISSING",
            IssueType::OvfInvalidFormat => "OVF_INVALID_FORMAT",
            IssueType::OvfInvalidProperty => "OVF_INVALID_PROPERTY",
            IssueType::OvfCannotAccess => "OVF_CANNOT_ACCESS",
            IssueType::OvfCertificateNotTrusted => "OVF_CERTIFICATE_NOT_TRUSTED",
            IssueType::InsufficientSpace => "INSUFFICIENT_SPACE",
            IssueType::InsufficientResources => "INSUFFICIENT_RESOURCES",
            IssueType::HostInMaintenanceMode => "HOST_IN_MAINTENANCE_MODE",
            IssueType::HostInPartialMaintenanceMode => "HOST_IN_PARTIAL_MAINTENANCE_MODE",
            IssueType::HostInStandByMode => "HOST_IN_STAND_BY_MODE",
            IssueType::HostNotReachable => "HOST_NOT_REACHABLE",
            IssueType::VmInvalidConfig => "VM_INVALID_CONFIG",
            IssueType::VmsDisabled => "VMS_DISABLED",
            IssueType::VmLifecycleHookTimedOut => "VM_LIFECYCLE_HOOK_TIMED_OUT",
            IssueType::VmLifecycleHookFailed => "VM_LIFECYCLE_HOOK_FAILED",
            IssueType::VmProtected => "VM_PROTECTED",
            IssueType::VmLifecycleHookDynamicUpdateFailed => {
                "VM_LIFECYCLE_HOOK_DYNAMIC_UPDATE_FAILED"
            }
            IssueType::ClusterTransitionFailed => "CLUSTER_TRANSITION_FAILED",
            IssueType::TransitionFailed => "TRANSITION_FAILED",
            IssueType::Other_(midiserde_payload) => midiserde_payload,
        }
    }
    impl ::midiserde::Serialize for IssueType {
        fn begin(&self) -> ::midiserde::protocol::ser::Fragment<'_> {
            ::midiserde::protocol::ser::Fragment::Str(
                ::std::borrow::Cow::Borrowed(midiserde_wire(self)),
            )
        }
    }
};

