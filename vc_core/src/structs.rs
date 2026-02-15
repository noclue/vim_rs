

/// The ManagedObjectReference data object type is a special-purpose data object. Commonly referred to as simply a "reference", "MoRef", "MOR", or other variations of this theme, instances of managed object references contain data that identifies specific server-side managed objects. Managed object references are typically one of the return types from a method invocation.
/// 
/// Managed object references are client application references to server-side managed objects. The client application uses ManagedObjectReference objects when it invokes operations on a server. A ManagedObjectReference is guaranteed to be unique and persistent during an object's lifetime. The reference persists after an object has moved within the inventory, across sessions, and across server restarts. If you remove an object, for example, a virtual machine, from the inventory, and then put it back, the reference changes.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash)]
pub (crate) struct ManagedObjectReference {
    // Fields of ManagedObjectReference
    /// The name of the Managed Object type this ManagedObjectReference refers to.
    pub r#type: String,
    /// A unique identifier (within this vCenter Server instance) for a specific managed object such as `group-d1` or `vm-015` or `ServiceInstance`.
    pub value: String,
}

/// This data object type describes system information
/// including the name, type, version, and build number.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash)]
pub (crate) struct AboutInfo {
    // Fields of AboutInfo
    /// Short form of the product name.
    pub name: String,
    /// The complete product name, including the version information.
    #[serde(rename = "fullName")]
    pub full_name: String,
    /// Name of the vendor of this product.
    pub vendor: String,
    /// Dot-separated product version string.
    /// 
    /// For example, "10.0.2.0".
    pub version: String,
    /// Patch level for the server.
    /// 
    /// ***Since:*** vSphere API Release 7.0.2.0
    #[serde(rename = "patchLevel")]
    pub patch_level: Option<String>,
    /// Build string for the server on which this call is made.
    /// 
    /// For example, x.y.z-num.
    /// This string does not apply to the API.
    pub build: String,
    /// Version of the message catalog for the current session's locale.
    #[serde(rename = "localeVersion")]
    pub locale_version: Option<String>,
    /// Build number for the current session's locale.
    /// 
    /// Typically, this is a small number reflecting a
    /// localization change from the normal product build.
    #[serde(rename = "localeBuild")]
    pub locale_build: Option<String>,
    /// Operating system type and architecture.
    /// 
    /// Examples of values are:
    /// - "win32-x86" - For x86-based Windows systems.
    /// - "linux-x86" - For x86-based Linux systems.
    /// - "vmnix-x86" - For the x86 ESX Server microkernel.
    /// - "vmnix-arm64" - For the arm64 ESX Server microkernel.
    #[serde(rename = "osType")]
    pub os_type: String,
    /// The product ID is a unique identifier for a product line.
    /// 
    /// Examples of values are:
    /// - "gsx" - For the VMware Server product.
    /// - "esx" - For the ESX product.
    /// - "embeddedEsx" - For the ESXi product.
    /// - "esxio" - For the ESXio product.
    /// - "vpx" - For the VirtualCenter product.
    #[serde(rename = "productLineId")]
    pub product_line_id: String,
    /// Indicates whether or not the service instance represents a
    /// standalone host.
    /// 
    /// If the service instance represents a standalone host, then the physical
    /// inventory for that service instance is fixed to that single host.
    /// VirtualCenter server provides additional features over single hosts.
    /// For example, VirtualCenter offers multi-host management.
    /// 
    /// Examples of values are:
    /// - "VirtualCenter" - For a VirtualCenter instance.
    /// - "HostAgent" - For host agent on an ESX Server or VMware Server host.
    #[serde(rename = "apiType")]
    pub api_type: String,
    /// The newest long-term supported API version provided by the server.
    /// 
    /// The version format is "x.y.z.a", where "x", "y", and "z" are numbers
    /// that do not exceed 99, and "a" does not exceed 9999.
    #[serde(rename = "apiVersion")]
    pub api_version: String,
    /// A globally unique identifier associated with this service instance.
    #[serde(rename = "instanceUuid")]
    pub instance_uuid: Option<String>,
    /// The license product name
    #[serde(rename = "licenseProductName")]
    pub license_product_name: Option<String>,
    /// The license product version
    #[serde(rename = "licenseProductVersion")]
    pub license_product_version: Option<String>,
}

/// The *ServiceContent* data object defines properties for the ServiceInstance
/// managed object.
/// 
/// The ServiceInstance itself does not have directly-accessible
/// properties because reading the properties of a managed object requires
/// the use of a property collector, and the property collector itself
/// is a property of the *ServiceInstance*.
/// For this reason, use the method *ServiceInstance.RetrieveServiceContent*
/// to retrieve the *ServiceContent* object.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ServiceContent {
    /// Reference to the top of the inventory managed by this service.
    /// 
    /// Refers instance of *Folder*.
    #[serde(rename = "rootFolder")]
    pub root_folder: ManagedObjectReference,
    /// Reference to a per-session object for retrieving properties and updates.
    /// 
    /// Refers instance of *PropertyCollector*.
    #[serde(rename = "propertyCollector")]
    pub property_collector: ManagedObjectReference,
    /// A singleton managed object for tracking custom sets of objects.
    /// 
    /// Refers instance of *ViewManager*.
    #[serde(rename = "viewManager")]
    pub view_manager: Option<ManagedObjectReference>,
    /// Information about the service, such as the software version.
    pub about: AboutInfo,
    /// Generic configuration for a management server.
    /// 
    /// This is for example by
    /// vCenter to store the vCenter Settings. This is not used for a
    /// stand-alone host, instead the vim.host.ConfigManager.advancedOption is used.
    /// 
    /// See also *HostConfigManager*.
    /// 
    /// Refers instance of *OptionManager*.
    pub setting: Option<ManagedObjectReference>,
    /// A user directory managed object.
    /// 
    /// Refers instance of *UserDirectory*.
    #[serde(rename = "userDirectory")]
    pub user_directory: Option<ManagedObjectReference>,
    /// Managed object for logging in and managing sessions.
    /// 
    /// Refers instance of *SessionManager*.
    #[serde(rename = "sessionManager")]
    pub session_manager: Option<ManagedObjectReference>,
    /// Manages permissions for managed entities in the service.
    /// 
    /// Refers instance of *AuthorizationManager*.
    #[serde(rename = "authorizationManager")]
    pub authorization_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages local services.
    /// 
    /// Refers instance of *ServiceManager*.
    #[serde(rename = "serviceManager")]
    pub service_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages the collection and reporting
    /// of performance statistics.
    /// 
    /// Refers instance of *PerformanceManager*.
    #[serde(rename = "perfManager")]
    pub perf_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages scheduled tasks.
    /// 
    /// Refers instance of *ScheduledTaskManager*.
    #[serde(rename = "scheduledTaskManager")]
    pub scheduled_task_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages alarms.
    /// 
    /// Refers instance of *AlarmManager*.
    #[serde(rename = "alarmManager")]
    pub alarm_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages events.
    /// 
    /// Refers instance of *EventManager*.
    #[serde(rename = "eventManager")]
    pub event_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages tasks.
    /// 
    /// Refers instance of *TaskManager*.
    #[serde(rename = "taskManager")]
    pub task_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages extensions.
    /// 
    /// Refers instance of *ExtensionManager*.
    #[serde(rename = "extensionManager")]
    pub extension_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages saved guest customization
    /// specifications.
    /// 
    /// Refers instance of *CustomizationSpecManager*.
    #[serde(rename = "customizationSpecManager")]
    pub customization_spec_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages guest customization of
    /// a running VM.
    /// 
    /// The typical usage is for the guest customization after the
    /// InstantClone operation. See *VirtualMachine.InstantClone_Task*.
    /// 
    /// Refers instance of *VirtualMachineGuestCustomizationManager*.
    #[serde(rename = "guestCustomizationManager")]
    pub guest_customization_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that managed custom fields.
    /// 
    /// Refers instance of *CustomFieldsManager*.
    #[serde(rename = "customFieldsManager")]
    pub custom_fields_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages host local user and group accounts.
    /// 
    /// Refers instance of *HostLocalAccountManager*.
    #[serde(rename = "accountManager")]
    pub account_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that provides access to low-level log files.
    /// 
    /// Refers instance of *DiagnosticManager*.
    #[serde(rename = "diagnosticManager")]
    pub diagnostic_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages licensing
    /// 
    /// Refers instance of *LicenseManager*.
    #[serde(rename = "licenseManager")]
    pub license_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that allows search of the inventory
    /// 
    /// Refers instance of *SearchIndex*.
    #[serde(rename = "searchIndex")]
    pub search_index: Option<ManagedObjectReference>,
    /// A singleton managed object that allows management of files present
    /// on datastores.
    /// 
    /// Refers instance of *FileManager*.
    #[serde(rename = "fileManager")]
    pub file_manager: Option<ManagedObjectReference>,
    /// Datastore Namespace manager.
    /// 
    /// A singleton managed object that is used to manage manipulations
    /// related to datastores' namespaces.
    /// 
    /// Refers instance of *DatastoreNamespaceManager*.
    #[serde(rename = "datastoreNamespaceManager")]
    pub datastore_namespace_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that allows management of virtual disks
    /// on datastores.
    /// 
    /// Refers instance of *VirtualDiskManager*.
    #[serde(rename = "virtualDiskManager")]
    pub virtual_disk_manager: Option<ManagedObjectReference>,
    /// Deprecated as of VI API 2.5, use the VMware vCenter Converter plug-in.
    /// 
    /// A singleton managed object that manages the discovery, analysis,
    /// recommendation and virtualization of physical machines
    /// 
    /// Refers instance of *VirtualizationManager*.
    #[serde(rename = "virtualizationManager")]
    pub virtualization_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that allows SNMP configuration.
    /// 
    /// Not set if not supported on a particular platform.
    /// 
    /// Refers instance of *HostSnmpSystem*.
    #[serde(rename = "snmpSystem")]
    pub snmp_system: Option<ManagedObjectReference>,
    /// A singleton managed object that can answer questions about the
    /// feasibility of certain provisioning operations.
    /// 
    /// Refers instance of *VirtualMachineProvisioningChecker*.
    #[serde(rename = "vmProvisioningChecker")]
    pub vm_provisioning_checker: Option<ManagedObjectReference>,
    /// A singleton managed object that can answer questions about compatibility
    /// of a virtual machine with a host.
    /// 
    /// Refers instance of *VirtualMachineCompatibilityChecker*.
    #[serde(rename = "vmCompatibilityChecker")]
    pub vm_compatibility_checker: Option<ManagedObjectReference>,
    /// A singleton managed object that can generate OVF descriptors (export) and create
    /// vApps (single-VM or vApp container-based) from OVF descriptors (import).
    /// 
    /// Refers instance of *OvfManager*.
    #[serde(rename = "ovfManager")]
    pub ovf_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that supports management of IpPool objects.
    /// 
    /// IP pools are
    /// used when allocating IPv4 and IPv6 addresses to vApps.
    /// 
    /// Refers instance of *IpPoolManager*.
    #[serde(rename = "ipPoolManager")]
    pub ip_pool_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that provides relevant information of
    /// DistributedVirtualSwitch.
    /// 
    /// Refers instance of *DistributedVirtualSwitchManager*.
    #[serde(rename = "dvSwitchManager")]
    pub dv_switch_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages the host profiles.
    /// 
    /// Refers instance of *HostProfileManager*.
    #[serde(rename = "hostProfileManager")]
    pub host_profile_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages the cluster profiles.
    /// 
    /// Refers instance of *ClusterProfileManager*.
    #[serde(rename = "clusterProfileManager")]
    pub cluster_profile_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages compliance aspects of entities.
    /// 
    /// Refers instance of *ProfileComplianceManager*.
    #[serde(rename = "complianceManager")]
    pub compliance_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that provides methods for retrieving message
    /// catalogs for client-side localization support.
    /// 
    /// Refers instance of *LocalizationManager*.
    #[serde(rename = "localizationManager")]
    pub localization_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that provides methods for storage resource
    /// management.
    /// 
    /// Refers instance of *StorageResourceManager*.
    #[serde(rename = "storageResourceManager")]
    pub storage_resource_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that provides methods for guest operations.
    /// 
    /// Refers instance of *GuestOperationsManager*.
    #[serde(rename = "guestOperationsManager")]
    pub guest_operations_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that provides methods for looking up static VM
    /// overhead memory.
    /// 
    /// Refers instance of *OverheadMemoryManager*.
    #[serde(rename = "overheadMemoryManager")]
    pub overhead_memory_manager: Option<ManagedObjectReference>,
    /// host certificate manager
    /// A singleton managed object to manage the certificates between the
    /// Certificate Server and the host.
    /// 
    /// Refers instance of *CertificateManager*.
    #[serde(rename = "certificateManager")]
    pub certificate_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages IO Filters installed on the ESXi
    /// hosts and IO Filter configuration of virtual disks.
    /// 
    /// Refers instance of *IoFilterManager*.
    #[serde(rename = "ioFilterManager")]
    pub io_filter_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages all storage objects in the
    /// Virtual Infrastructure.
    /// 
    /// If connected to a vCenter,
    /// this is the *VcenterVStorageObjectManager*; If connected
    /// to an ESXi host, this is the *HostVStorageObjectManager*.
    /// 
    /// A storage object in the Virtual Infrastructure is represented by a
    /// vStorageObject.
    /// 
    /// Refers instance of *VStorageObjectManagerBase*.
    #[serde(rename = "vStorageObjectManager")]
    pub v_storage_object_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages the host specification data.
    /// 
    /// Refers instance of *HostSpecificationManager*.
    #[serde(rename = "hostSpecManager")]
    pub host_spec_manager: Option<ManagedObjectReference>,
    /// A singleton managed object used to manage cryptographic keys.
    /// 
    /// Refers instance of *CryptoManager*.
    #[serde(rename = "cryptoManager")]
    pub crypto_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages the health updates.
    /// 
    /// Refers instance of *HealthUpdateManager*.
    #[serde(rename = "healthUpdateManager")]
    pub health_update_manager: Option<ManagedObjectReference>,
    /// A singleton managed object that manages the VCHA Cluster
    /// configuration.
    /// 
    /// Refers instance of *FailoverClusterConfigurator*.
    #[serde(rename = "failoverClusterConfigurator")]
    pub failover_cluster_configurator: Option<ManagedObjectReference>,
    /// A singleton managed object for managing a configured VCHA Cluster.
    /// 
    /// Refers instance of *FailoverClusterManager*.
    #[serde(rename = "failoverClusterManager")]
    pub failover_cluster_manager: Option<ManagedObjectReference>,
    /// A singleton managed object used to configure tenants.
    /// 
    /// Refers instance of *TenantTenantManager*.
    #[serde(rename = "tenantManager")]
    pub tenant_manager: Option<ManagedObjectReference>,
    /// A singleton managed object used to manage site related capabilities.
    /// 
    /// Refers instance of *SiteInfoManager*.
    #[serde(rename = "siteInfoManager")]
    pub site_info_manager: Option<ManagedObjectReference>,
    /// A singleton managed object used to query storage related entities.
    /// 
    /// Refers instance of *StorageQueryManager*.
    #[serde(rename = "storageQueryManager")]
    pub storage_query_manager: Option<ManagedObjectReference>,
    /// A singleton managed object used to query DirectPath profiles.
    /// 
    /// ***Since:*** vSphere API Release 9.0.0.0
    /// 
    /// Refers instance of *DirectPathProfileManager*.
    #[serde(rename = "directPathProfileManager")]
    pub direct_path_profile_manager: Option<ManagedObjectReference>,
}

// AUtomation API structs


/// The Hello System API request. This is not full-fledged binding but a simple request to
/// negotiate the API release version.
/// See [Hello System](https://developer.broadcom.com/xapis/vsphere-automation-api/latest/vcenter/api/vcenter/system__action=hello/post/index)
#[derive(serde::Serialize, Debug)]
pub (crate) struct HelloSpec<'a> {
    /// List of API release IDs that the client can work with in order of preference. The server will select the first mutually supported release ID.
    pub api_releases: &'a Vec<String>,
}

/// The Hello System API response. This is not full-fledged binding but a simple response to
/// negotiate the API release version.
#[derive(serde::Deserialize, Debug)]
pub (crate) struct HelloResult {
    /// The ID of a mutually-supported API release. This ID should be used in subsequent API calls
    /// to the current vCenter system. If there is no mutually-supported API release, the value will
    /// be an empty string, e.g. "". Typically, this is a case where one of the parties is much
    /// older than the other party.
    pub api_release: String,
}

/// The Login API request. 
#[derive(serde::Serialize)]
#[serde(tag="_typeName")]
pub (crate) struct LoginRequestType<'a> {
    #[serde(rename = "userName")]
    pub user_name: &'a str,
    pub password: &'a str,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<&'a str>,
}

/// Information about a current user session.
#[derive(serde::Deserialize, Clone, PartialEq, Eq, Hash)]
pub(crate) struct UserSession {
    // Fields of UserSession
    /// A unique identifier for this session,
    /// also known as the session ID.
    pub key: String,
    /// The user name represented by this session.
    #[serde(rename = "userName")]
    pub user_name: String,
    /// The full name of the user, if available.
    #[serde(rename = "fullName")]
    pub full_name: String,
    /// Timestamp when the user last logged on to the server.
    #[serde(rename = "loginTime")]
    pub login_time: String,
    /// Timestamp when the user last executed a command.
    #[serde(rename = "lastActiveTime")]
    pub last_active_time: String,
    /// The locale for the session used for data formatting and preferred for messages.
    pub locale: String,
    /// The locale used for messages for the session.
    /// 
    /// If there are no localized messages for the user-specified locale, then
    /// the server determines this locale.
    #[serde(rename = "messageLocale")]
    pub message_locale: String,
    /// Whether or not this session belongs to a VC Extension.
    #[serde(rename = "extensionSession")]
    pub extension_session: bool,
    /// The client identity.
    /// 
    /// It could be IP address, or pipe name depended
    /// on client binding
    #[serde(rename = "ipAddress")]
    pub ip_address: String,
    /// The name of user agent or application
    #[serde(rename = "userAgent")]
    pub user_agent: String,
    /// Number of API invocations since the session started
    #[serde(rename = "callCount")]
    pub call_count: i64,
}