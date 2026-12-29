// Auto-generated API structs

/// The Vcenter.Phm.HardwareSupportManagers.ManagedHosts resource contains operations related to the managed host list maintained by each hardware support managers (HSM).
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ManagedHosts<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ManagedHosts<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get Vcenter.Phm.HardwareSupportManagers.ManagedHosts.ListResult schema, the list of managed hosts of a specified HSM.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.phm.HardwareSupportManager` referenced by the parameter key requires `Global.VCServer`.
    ///
    /// `GET /api/vcenter/phm/hardware-support-managers/{key}/managed-hosts`
    ///
    /// Operation ID: `Vcenter.Phm.HardwareSupportManagers.ManagedHosts_list`
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// HSM key of the targeted hardware support manager
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.phm.HardwareSupportManager`.
    ///
    ///
    /// ## Returns:
    ///
    /// Vcenter.Phm.HardwareSupportManagers.ManagedHosts.ListResult contains managed hosts of a specified HSM.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if user has not provided adequate credentials.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if specified key does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if PHM service hits an internal error.
    pub fn list(&self, key: &str) -> C::Output<crate::api::vcenter::phm::hardware_support_managers::managed_hosts::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/phm/hardware-support-managers/{key}/managed-hosts")
                .path(&key)
                .json(),
        )
    }

    /// Modify the list of HSM managed hosts stored at PHM side. The managed hosts are the resources created and owned by HSM. Whenever there is any change in the managed host list, HSM uses this API to inform PHM.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Global.VCServer`. 
    ///   -  The resource `HostSystem` referenced by the property *Vcenter.Phm.HardwareSupportManagers.ManagedHosts.UpdateSpec.hosts_to_add* requires `System.View`. 
    ///   -  The resource `com.vmware.vcenter.phm.HardwareSupportManager` referenced by the parameter key requires `Global.VCServer`. 
    ///   -  The resource `HostSystem` referenced by the property *Vcenter.Phm.HardwareSupportManagers.ManagedHosts.UpdateSpec.hosts_to_remove* requires `Global.VCServer`.
    ///
    /// `PATCH /api/vcenter/phm/hardware-support-managers/{key}/managed-hosts`
    ///
    /// Operation ID: `Vcenter.Phm.HardwareSupportManagers.ManagedHosts_update`
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// HSM key of the targeted hardware support manager
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.phm.HardwareSupportManager`.
    ///
    /// ### body
    /// update spec on the change of managed host list
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the specified spec is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if user has not provided adequate credentials.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified key does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if PHM service hits an internal error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if PHM service is not able to handle request.
    pub fn update(
        &self,
        key: &str,
        body: &crate::api::vcenter::phm::hardware_support_managers::managed_hosts::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/phm/hardware-support-managers/{key}/managed-hosts")
                .path(&key)
                .body(&body)
                .empty(),
        )
    }
}

/// The Vcenter.Phm.HardwareSupportManagers.ResourceBundle resource contains operations related to the message resource bundle maintained by each hardware support managers (HSM).
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ResourceBundle<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ResourceBundle<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get Vcenter.Phm.HardwareSupportManagers.ResourceBundle.Info schema, the resource bundle of a specified HSM.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.phm.HardwareSupportManager` referenced by the parameter key requires `Global.VCServer`.
    ///
    /// `GET /api/vcenter/phm/hardware-support-managers/{key}/resource-bundle`
    ///
    /// Operation ID: `Vcenter.Phm.HardwareSupportManagers.ResourceBundle_get`
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// HSM key of the targeted hardware support manager
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.phm.HardwareSupportManager`.
    ///
    ///
    /// ## Returns:
    ///
    /// Vcenter.Phm.HardwareSupportManagers.ResourceBundle.Info contains resource bundle of a specified HSM.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if user has not provided adequate credentials.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if specified key does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if PHM service hits an internal error.
    pub fn get(&self, key: &str) -> C::Output<crate::api::vcenter::phm::hardware_support_managers::resource_bundle::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/phm/hardware-support-managers/{key}/resource-bundle")
                .path(&key)
                .json(),
        )
    }

    /// Modify the vendor resource bundle of an HSM maintained at PHM side. A vendor's resource bundle is owned and provided by the vendor's HSM. Whenever there is any change in the resource bundle, HSM uses this API to inform PHM about the change.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Global.VCServer`. 
    ///   -  The resource `com.vmware.vcenter.phm.HardwareSupportManager` referenced by the parameter key requires `Global.VCServer`.
    ///
    /// `PATCH /api/vcenter/phm/hardware-support-managers/{key}/resource-bundle`
    ///
    /// Operation ID: `Vcenter.Phm.HardwareSupportManagers.ResourceBundle_update`
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// HSM key of the targeted hardware support manager
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.phm.HardwareSupportManager`.
    ///
    /// ### body
    /// update spec on the change of resource bundle
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the specified spec is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if user has not provided adequate credentials.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified key does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if PHM service hits an internal error.
    pub fn update(
        &self,
        key: &str,
        body: &crate::api::vcenter::phm::hardware_support_managers::resource_bundle::UpdateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/vcenter/phm/hardware-support-managers/{key}/resource-bundle")
                .path(&key)
                .body(&body)
                .empty(),
        )
    }
}

