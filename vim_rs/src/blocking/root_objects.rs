use super::Client;
use crate::blocking::mo::{
    CnsVolumeManager, EsxAgentManager, PbmServiceInstance, ServiceInstance, SmsServiceInstance,
    VimClusterVsanVcDiskManagementSystem, VimClusterVsanVcStretchedClusterSystem,
    VsanCapabilitySystem, VsanClusterPowerSystem, VsanDiagnosticsSystem, VsanFileServiceSystem,
    VsanIoInsightManager, VsanIscsiTargetSystem, VsanMassCollector, VsanObjectSystem,
    VsanPerformanceManager, VsanPhoneHomeSystem, VsanRemoteDatastoreSystem,
    VsanResourceCheckSystem, VsanSpaceReportSystem, VsanUpgradeSystemEx, VsanVcClusterConfigSystem,
    VsanVcClusterHealthSystem, VsanVcsaDeployerSystem, VsanVdsSystem, VsanVumSystem,
    VslmServiceInstance,
};
use crate::core::root_objects;

/// Methods that return a managed object.
macro_rules! managed_objects {
    ($owner:literal: $($name:ident -> $type:ident),* $(,)?) => {
        $(
            #[doc = concat!("See [`crate::core::", $owner, "::", stringify!($name), "`].")]
            pub fn $name(&self) -> $type {
                $type::new(&self.client, &self.inner.$name().mo_id)
            }
        )*
    };
}

/// Like [`crate::core::RootObjects`], but its objects have blocking methods.
pub struct RootObjects {
    client: Client,
    inner: root_objects::RootObjects,
}

impl RootObjects {
    /// Sends nothing.
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.clone(),
            inner: root_objects::RootObjects::new(client.handle()),
        }
    }

    /// The client that these objects use.
    pub fn client(&self) -> Client {
        self.client.clone()
    }

    /// See [`crate::core::RootObjects::vsan_object_catalog`].
    pub fn vsan_object_catalog(&self) -> VsanObjectCatalog {
        VsanObjectCatalog::new(&self.client)
    }

    managed_objects! { "RootObjects":
        vim_service_instance -> ServiceInstance,
        pbm_service_instance -> PbmServiceInstance,
        sms_service_instance -> SmsServiceInstance,
        vslm_service_instance -> VslmServiceInstance,
        esx_agent_manager -> EsxAgentManager,
    }
}

/// Like [`crate::core::VsanObjectCatalog`], but its objects have blocking methods.
pub struct VsanObjectCatalog {
    client: Client,
    inner: root_objects::VsanObjectCatalog,
}

impl VsanObjectCatalog {
    /// Sends nothing.
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.clone(),
            inner: root_objects::VsanObjectCatalog::new(client.handle()),
        }
    }

    /// The client that these objects use.
    pub fn client(&self) -> Client {
        self.client.clone()
    }

    managed_objects! { "VsanObjectCatalog":
        disk_management_system -> VimClusterVsanVcDiskManagementSystem,
        stretched_cluster_system -> VimClusterVsanVcStretchedClusterSystem,
        cluster_config_system -> VsanVcClusterConfigSystem,
        performance_manager -> VsanPerformanceManager,
        cluster_health_system -> VsanVcClusterHealthSystem,
        upgrade_system_ex -> VsanUpgradeSystemEx,
        space_report_system -> VsanSpaceReportSystem,
        cluster_object_system -> VsanObjectSystem,
        cluster_iscsi_target_system -> VsanIscsiTargetSystem,
        vcsa_deployer_system -> VsanVcsaDeployerSystem,
        vds_system -> VsanVdsSystem,
        capability_system -> VsanCapabilitySystem,
        mass_collector -> VsanMassCollector,
        phonehome_system -> VsanPhoneHomeSystem,
        vum_system -> VsanVumSystem,
        cluster_resource_check_system -> VsanResourceCheckSystem,
        cns_volume_manager -> CnsVolumeManager,
        cluster_file_service_system -> VsanFileServiceSystem,
        remote_datastore_system -> VsanRemoteDatastoreSystem,
        io_insight_manager -> VsanIoInsightManager,
        cluster_diagnostics_system -> VsanDiagnosticsSystem,
        cluster_power_system -> VsanClusterPowerSystem,
    }
}
