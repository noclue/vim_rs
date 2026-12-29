// Auto-generated API structs

/// The Esx.Settings.Depots.Offline resource provides operations to manage offline software depots used during ESX lifecycle management.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Offline<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Offline<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Extract the current software specification applied to the host and import it into the depot. Returns details about the current software specification applied to the host. 
    ///
    ///  The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation.
    ///
    /// This operation was added in __vSphere API 7.0.2.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `POST /api/esx/settings/depots/offline?action=createFromHost&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Depots.Offline_createFromHost$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// ConnectionSpec connection spec for the host.
    ///
    ///
    /// ## Returns:
    ///
    /// DepotExtractInfo details about the current software specification applied to the host extracted into the depot.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the *Esx.Settings.Depots.Offline.HostCredentials* property of spec is invalid or the hash algorithm used to generate ConnectionSpec.HostCredentials#sslThumbPrint is not SHA-1 or SHA-256.
    ///
    /// ***Vapi.Std.Errors.UnverifiedPeer*** If the SSL certificate of the target node cannot be validated by comparing with the thumbprint provided in ConnectionSpec.HostCredentials#sslThumbPrint or the full certificate provided in ConnectionSpec.HostCredentials#sslCertificate. The value of the {@link UnverifiedPeer#data) {@term field} will be a {@term structure} that contains one of the {@term fields} defined in {@link com.vmware.esx.hosts.CertificateInfo}.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no *Esx.Settings.Depots.Offline.HostCredentials.host_name* property associated with host id in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn create_from_host_task(
        &self,
        body: &crate::api::esx::settings::depots::offline::ConnectionSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/depots/offline?action=createFromHost&vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// Imports a new offline software depot. This will also import the metadata and payloads from this offline depot. The returned task will fail and no offline depot would be created if there are any issues during import. The result of this operation can be queried by calling the cis/tasks/{task-id} where the task-id is the response of this operation. 
    ///
    ///  __Warning:__ Using HTTP is not secure. Please use HTTPS URLs instead.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `POST /api/esx/settings/depots/offline?vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Depots.Offline_create$Task`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification to import an offline depot.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the imported depot as part of result structure.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If an invalid *Esx.Settings.Depots.Offline.CreateSpec.location* is provided.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** If the depot content already exists. The value of the data property of *Vapi.Std.Errors.Error* will be a schema that contains existing depot identifier as part of depot property defined in *Esx.Settings.Depots.Offline.CreateResult*.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn create_task(
        &self,
        body: &crate::api::esx::settings::depots::offline::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/depots/offline?vmw-task=true")
                .body(&body)
                .json(),
        )
    }

    /// The task-based delete operation removes content of an imported offline depot from vLCM completely. 
    ///
    ///  Note: The non task-based delete operation has been deprecated. It deletes only the record of depot from the list of imported offline software depots, instead of removing the depot's content from vLCM.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleDepots.Delete`.
    ///
    /// `DELETE /api/esx/settings/depots/offline/{depot}`
    ///
    /// Operation ID: `Esx.Settings.Depots.Offline_delete`
    ///
    /// ## Parameters:
    ///
    /// ### depot
    /// Identifier of the depot to be removed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.depots.offline`.
    ///
    /// ### body
    /// The delete spec.
    ///
    /// This parameter was added in __vSphere API 9.0.0.0__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the given depot is system-defined. This error is applicable to the task-based delete operation only.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** If the content of depot to be deleted is used in some baseline or desired state. The value of the data property of *Vapi.Std.Errors.Error* will be the PrecheckResult schema that lists the information of affected baselines and desired states. This error is applicable to the task-based delete operation only.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no depot associated with parameter depot in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there some unknown internal error. The accompanying error message will give more details about the failure. For task-based delete operation, once the task is started, it does NOT stop if encountering an error. Instead, it will continuously run to completion. In this case, the value of the data property of *Vapi.Std.Errors.Error* will be the DeleteResult schema that lists all the errors encountered.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete(
        &self,
        depot: &str,
        body: Option<&crate::api::esx::settings::depots::offline::DeleteSpec>,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/depots/offline/{depot}")
                .path(&depot)
                .body(&body)
                .empty(),
        )
    }

    /// The task-based delete operation removes content of an imported offline depot from vLCM completely. 
    ///
    ///  Note: The non task-based delete operation has been deprecated. It deletes only the record of depot from the list of imported offline software depots, instead of removing the depot's content from vLCM.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleDepots.Delete`.
    ///
    /// `DELETE /api/esx/settings/depots/offline/{depot}?vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Depots.Offline_delete$Task`
    ///
    /// ## Parameters:
    ///
    /// ### depot
    /// Identifier of the depot to be removed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.depots.offline`.
    ///
    /// ### body
    /// The delete spec.
    ///
    /// This parameter was added in __vSphere API 9.0.0.0__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the given depot is system-defined. This error is applicable to the task-based delete operation only.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** If the content of depot to be deleted is used in some baseline or desired state. The value of the data property of *Vapi.Std.Errors.Error* will be the PrecheckResult schema that lists the information of affected baselines and desired states. This error is applicable to the task-based delete operation only.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no depot associated with parameter depot in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there some unknown internal error. The accompanying error message will give more details about the failure. For task-based delete operation, once the task is started, it does NOT stop if encountering an error. Instead, it will continuously run to completion. In this case, the value of the data property of *Vapi.Std.Errors.Error* will be the DeleteResult schema that lists all the errors encountered.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete_task(
        &self,
        depot: &str,
        body: Option<&crate::api::esx::settings::depots::offline::DeleteSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/depots/offline/{depot}?vmw-task=true")
                .path(&depot)
                .body(&body)
                .json(),
        )
    }

    /// Gets the information about an imported offline software depot.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/depots/offline/{depot}`
    ///
    /// Operation ID: `Esx.Settings.Depots.Offline_get`
    ///
    /// ## Parameters:
    ///
    /// ### depot
    /// Identifier for the depot.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.depots.offline`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the imported offline software depot.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no depot with given identifier depot in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, depot: &str) -> C::Output<crate::api::esx::settings::depots::offline::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/depots/offline/{depot}")
                .path(&depot)
                .json(),
        )
    }

    /// Returns currently imported offline software depots.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/depots/offline`
    ///
    /// Operation ID: `Esx.Settings.Depots.Offline_list`
    ///
    /// ## Returns:
    ///
    /// Map of currently imported offline software depots keyed by their identifier.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.esx.settings.depots.offline`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(&self) -> C::Output<::std::collections::BTreeMap<String, crate::api::esx::settings::depots::offline::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/depots/offline")
                .json(),
        )
    }
}

/// The Esx.Settings.Depots.Online resource provides operations to manage online software depots used during ESX lifecycle management.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Online<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Online<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Adds a new online software depot to the list of currently configured online software depots. 
    ///
    ///  __Warning:__ Using HTTP is not secure. Please use HTTPS URLs instead.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `POST /api/esx/settings/depots/online`
    ///
    /// Operation ID: `Esx.Settings.Depots.Online_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Depot information.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the currently configured online depot.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.esx.settings.depots.online`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If an invalid location is provided.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** If depot with given location already exists.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn create(
        &self,
        body: &crate::api::esx::settings::depots::online::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/depots/online")
                .body(&body)
                .json(),
        )
    }

    /// The task-based delete operation removes content of a user-imported online depot from vLCM completely. As a result, the URL of the user-imported online depot will also be removed. 
    ///
    /// Note: 
    ///
    /// 1. To remove content of system-defined online depots, use flush operation. 
    ///
    /// 2. The non task-based delete operation has been deprecated. It only deletes the record of depot from the list of imported online software depots, instead of removing the depot's content from the system.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleDepots.Delete`.
    ///
    /// `DELETE /api/esx/settings/depots/online/{depot}`
    ///
    /// Operation ID: `Esx.Settings.Depots.Online_delete`
    ///
    /// ## Parameters:
    ///
    /// ### depot
    /// Identifier of the depot to be removed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.depots.online`.
    ///
    /// ### body
    /// Spec for depot deletion operation.
    ///
    /// This parameter was added in __vSphere API 9.0.0.0__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the given depot is system-defined. This error is applicable to the task-based delete operation only.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** If the content of depot to be deleted is used in some baseline or desired state. 
    ///
    /// The value of the data property of *Vapi.Std.Errors.Error* will be the PrecheckResult schema that lists the information of affected baselines and desired states. 
    ///
    /// This error is applicable to the task-based delete operation only.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no depot associated with parameter depot in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there some unknown internal error. 
    ///
    /// The accompanying error message will give more details about the failure. 
    ///
    /// For task-based delete operation, once the task is started, it does NOT stop if encountering an error. Instead, it will continuously run to completion. In this case, the value of the data property of *Vapi.Std.Errors.Error* will be the DeleteResult schema that lists all the errors encountered.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete(
        &self,
        depot: &str,
        body: Option<&crate::api::esx::settings::depots::online::DeleteSpec>,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/depots/online/{depot}")
                .path(&depot)
                .body(&body)
                .empty(),
        )
    }

    /// The task-based delete operation removes content of a user-imported online depot from vLCM completely. As a result, the URL of the user-imported online depot will also be removed. 
    ///
    /// Note: 
    ///
    /// 1. To remove content of system-defined online depots, use flush operation. 
    ///
    /// 2. The non task-based delete operation has been deprecated. It only deletes the record of depot from the list of imported online software depots, instead of removing the depot's content from the system.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleDepots.Delete`.
    ///
    /// `DELETE /api/esx/settings/depots/online/{depot}?vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Depots.Online_delete$Task`
    ///
    /// ## Parameters:
    ///
    /// ### depot
    /// Identifier of the depot to be removed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.depots.online`.
    ///
    /// ### body
    /// Spec for depot deletion operation.
    ///
    /// This parameter was added in __vSphere API 9.0.0.0__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the given depot is system-defined. This error is applicable to the task-based delete operation only.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** If the content of depot to be deleted is used in some baseline or desired state. 
    ///
    /// The value of the data property of *Vapi.Std.Errors.Error* will be the PrecheckResult schema that lists the information of affected baselines and desired states. 
    ///
    /// This error is applicable to the task-based delete operation only.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no depot associated with parameter depot in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there some unknown internal error. 
    ///
    /// The accompanying error message will give more details about the failure. 
    ///
    /// For task-based delete operation, once the task is started, it does NOT stop if encountering an error. Instead, it will continuously run to completion. In this case, the value of the data property of *Vapi.Std.Errors.Error* will be the DeleteResult schema that lists all the errors encountered.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete_task(
        &self,
        depot: &str,
        body: Option<&crate::api::esx::settings::depots::online::DeleteSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/depots/online/{depot}?vmw-task=true")
                .path(&depot)
                .body(&body)
                .json(),
        )
    }

    /// The task-based flush operation removes content of a system-defined online depot from vLCM completely. As a result, the system-defined online depot will be disabled. 
    ///
    ///  Note: To remove content of user-imported online depots, use the task-based delete operation.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleDepots.Delete`.
    ///
    /// `POST /api/esx/settings/depots/online/{depot}?action=flush&vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Depots.Online_flush$Task`
    ///
    /// ## Parameters:
    ///
    /// ### depot
    /// Identifier of the depot to be removed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.depots.online`.
    ///
    /// ### body
    /// Spec for depot flushing operation.
    ///
    /// This parameter was added in __vSphere API 9.0.0.0__.
    ///
    /// This parameter is optional because it was added in a newer version than its parent node.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** If the given depot is NOT system-defined.
    ///
    /// ***Vapi.Std.Errors.ResourceInUse*** If the content of depot to be deleted is used in some baseline or desired state. The value of the data property of *Vapi.Std.Errors.Error* will be the PrecheckResult schema that lists the information of affected baselines and desired states.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no depot associated with parameter depot in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there some unknown internal error. The accompanying error message will give more details about the failure. flush is a task-based operation. Once the task is started, it does NOT stop if encountering an error. Instead, it will continuously run to completion. In this case, the value of the data property of *Vapi.Std.Errors.Error* will be the FlushResult schema that lists all the errors encountered.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn flush_task(
        &self,
        depot: &str,
        body: Option<&crate::api::esx::settings::depots::online::DeleteSpec>,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/esx/settings/depots/online/{depot}?action=flush&vmw-task=true")
                .path(&depot)
                .body(&body)
                .json(),
        )
    }

    /// Gets the information about a currently configured online software depot.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/depots/online/{depot}`
    ///
    /// Operation ID: `Esx.Settings.Depots.Online_get`
    ///
    /// ## Parameters:
    ///
    /// ### depot
    /// Identifier for the depot.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.depots.online`.
    ///
    ///
    /// ## Returns:
    ///
    /// Information of the currently configured online software depot.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no depot with given identifier depot in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self, depot: &str) -> C::Output<crate::api::esx::settings::depots::online::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/depots/online/{depot}")
                .path(&depot)
                .json(),
        )
    }

    /// Returns a list of currently configured online software depots.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/depots/online`
    ///
    /// Operation ID: `Esx.Settings.Depots.Online_list`
    ///
    /// ## Returns:
    ///
    /// Map of currently configured online software depots keyed by their identifiers.
    ///
    /// The key in the response map will be an identifier for the resource type: `com.vmware.esx.settings.depots.online`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn list(&self) -> C::Output<::std::collections::BTreeMap<String, crate::api::esx::settings::depots::online::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/depots/online")
                .json(),
        )
    }

    /// Updates the configuration of a currently configured online software depot.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `PATCH /api/esx/settings/depots/online/{depot}`
    ///
    /// Operation ID: `Esx.Settings.Depots.Online_update`
    ///
    /// ## Parameters:
    ///
    /// ### depot
    /// Identifier of the depot to be updated.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.esx.settings.depots.online`.
    ///
    /// ### body
    /// Update specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If given depot is system defined.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no depot associated with parameter depot in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn update(
        &self,
        depot: &str,
        body: &crate::api::esx::settings::depots::online::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/esx/settings/depots/online/{depot}")
                .path(&depot)
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Depots.SyncSchedule resource provides operations to manage Schedule of Online Software Depot sync.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SyncSchedule<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SyncSchedule<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the currently configured software depot sync schedule.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/depots/sync-schedule`
    ///
    /// Operation ID: `Esx.Settings.Depots.SyncSchedule_get`
    ///
    /// ## Returns:
    ///
    /// Currently configured sync schedule.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self) -> C::Output<crate::api::esx::settings::depots::sync_schedule::Spec> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/depots/sync-schedule")
                .json(),
        )
    }

    /// Sets the software depot sync schedule.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `PUT /api/esx/settings/depots/sync-schedule`
    ///
    /// Operation ID: `Esx.Settings.Depots.SyncSchedule_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Information of the software depot sync schedule.
    ///
    /// If missing or `null`, it will be reset to the default schedule, which is daily at a random hour chosen when this API is called.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If *Esx.Settings.Depots.SyncSchedule.Spec.schedule* is unset while *Esx.Settings.Depots.SyncSchedule.Spec.enabled* is set to true or if any of the values is not within valid range.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        body: Option<&crate::api::esx::settings::depots::sync_schedule::Spec>,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/depots/sync-schedule")
                .body(&body)
                .empty(),
        )
    }
}

/// The Esx.Settings.Depots.Umds resource provides operations to manage the VMware vSphere Update Manager Download Service (UMDS) software depot used during ESX lifecycle management. This is the depot downloaded using UMDS. If the UMDS depot is specified, then online depots are ignored and data is downloaded only from the UMDS depot.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Umds<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Umds<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// The task-based delete operation removes content of the UMDS depot from vLCM completely. Note: The non task-based delete operation has been deprecated. It deletes only the record of UMDS depot from database, instead of removing the content of UMDS depot from vLCM.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleDepots.Delete`.
    ///
    /// `DELETE /api/esx/settings/depots/umds`
    ///
    /// Operation ID: `Esx.Settings.Depots.Umds_delete`
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.ResourceInUse***: If the content of UMDS depot to be deleted is used in some baseline or desired state. The value of the data property of *Vapi.Std.Errors.Error* will be the PrecheckResult schema that lists the information of affected baselines and desired states. This error is applicable to the task-based delete operation only.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no UMDS depot configured in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there some unknown internal error. The accompanying error message will give more details about the failure. For task-based delete operation, once the task is started, it does NOT stop if encountering an error. Instead, it will continuously run to completion. In this case, the value of the data property of *Vapi.Std.Errors.Error* will be the DeleteResult schema that lists all the errors encountered.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete(&self) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/depots/umds")
                .empty(),
        )
    }

    /// The task-based delete operation removes content of the UMDS depot from vLCM completely. Note: The non task-based delete operation has been deprecated. It deletes only the record of UMDS depot from database, instead of removing the content of UMDS depot from vLCM.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleDepots.Delete`.
    ///
    /// `DELETE /api/esx/settings/depots/umds?vmw-task=true`
    ///
    /// Operation ID: `Esx.Settings.Depots.Umds_delete$Task`
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.ResourceInUse***: If the content of UMDS depot to be deleted is used in some baseline or desired state. The value of the data property of *Vapi.Std.Errors.Error* will be the PrecheckResult schema that lists the information of affected baselines and desired states. This error is applicable to the task-based delete operation only.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no UMDS depot configured in the system.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there some unknown internal error. The accompanying error message will give more details about the failure. For task-based delete operation, once the task is started, it does NOT stop if encountering an error. Instead, it will continuously run to completion. In this case, the value of the data property of *Vapi.Std.Errors.Error* will be the DeleteResult schema that lists all the errors encountered.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn delete_task(&self) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/esx/settings/depots/umds?vmw-task=true")
                .json(),
        )
    }

    /// Gets the information about a currently configured UMDS software depot.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Read`.
    ///
    /// `GET /api/esx/settings/depots/umds`
    ///
    /// Operation ID: `Esx.Settings.Depots.Umds_get`
    ///
    /// ## Returns:
    ///
    /// Information of the currently configured UMDS software depot.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no UMDS software depot set.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn get(&self) -> C::Output<crate::api::esx::settings::depots::umds::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/esx/settings/depots/umds")
                .json(),
        )
    }

    /// Sets or overwrites information about the UMDS software depot.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `PUT /api/esx/settings/depots/umds`
    ///
    /// Operation ID: `Esx.Settings.Depots.Umds_set`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification to set the UMDS depot.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: If an invalid location is provided.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn set(
        &self,
        body: &crate::api::esx::settings::depots::umds::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/esx/settings/depots/umds")
                .body(&body)
                .empty(),
        )
    }

    /// Updates the configuration of a currently configured UMDS software depot.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `VcIntegrity.lifecycleSettings.Write`.
    ///
    /// `PATCH /api/esx/settings/depots/umds`
    ///
    /// Operation ID: `Esx.Settings.Depots.Umds_update`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Update specification.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If there is no UMDS depot configured.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If there is some unknown internal error. The accompanying error message will give more details about the failure.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: If the service is not available.
    pub fn update(
        &self,
        body: &crate::api::esx::settings::depots::umds::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/esx/settings/depots/umds")
                .body(&body)
                .empty(),
        )
    }
}

