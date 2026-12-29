// Auto-generated API structs

/// The Vcenter.Phm.About resource returns information about the proactive hardware management API.
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct About<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> About<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves Proactive Hardware Management(PHM) about information including product and API version.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/phm/about`
    ///
    /// Operation ID: `Vcenter.Phm.About_get`
    ///
    /// ## Returns:
    ///
    /// Proactive Hardware Management about information
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if user has not provided adequate credentials.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if PHM service hits an internal error.
    pub fn get(&self) -> C::Output<crate::api::vcenter::phm::about::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/phm/about")
                .json(),
        )
    }
}

/// The Vcenter.Phm.HardwareSupportManagers resource contains operation for managing registrations of hardware support managers (HSM). Each vendor's HSM needs to register itself with PHM in order to provide proactive hardware management with vCenter.
///
/// This resource was added in __vSphere API 8.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct HardwareSupportManagers<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> HardwareSupportManagers<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Register an HSM with PHM.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Global.VCServer`. 
    ///   -  The resource `com.vmware.vcenter.phm.HardwareSupportManager` referenced by the property *Vcenter.Phm.HardwareSupportManagers.CreateSpec.key* requires `Global.VCServer`.
    ///
    /// `POST /api/vcenter/phm/hardware-support-managers`
    ///
    /// Operation ID: `Vcenter.Phm.HardwareSupportManagers_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Registration creation spec
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument*** if PHM fails to process input spec.
    ///
    /// ***Vapi.Std.Errors.AlreadyExists*** if the HSM is already registered.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if user has not provided adequate credentials.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if PHM service hits an internal error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if PHM service is not able to handle request.
    pub fn create(
        &self,
        body: &crate::api::vcenter::phm::hardware_support_managers::CreateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/phm/hardware-support-managers")
                .body(&body)
                .empty(),
        )
    }

    /// Unregister an existing HSM with PHM.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Global.VCServer`. 
    ///   -  The resource `com.vmware.vcenter.phm.HardwareSupportManager` referenced by the parameter key requires `Global.VCServer`.
    ///
    /// `DELETE /api/vcenter/phm/hardware-support-managers/{key}`
    ///
    /// Operation ID: `Vcenter.Phm.HardwareSupportManagers_delete`
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// HSM key for the HSM to be updated
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.phm.HardwareSupportManager`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if user has not provided adequate credentials.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if specified HSM key cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if PHM service hits an internal error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if PHM service is not able to handle request.
    pub fn delete(&self, key: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/phm/hardware-support-managers/{key}")
                .path(&key)
                .empty(),
        )
    }

    /// Retrieve registration information for a specified HSM.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.vcenter.phm.HardwareSupportManager` referenced by the parameter key requires `Global.VCServer`.
    ///
    /// `GET /api/vcenter/phm/hardware-support-managers/{key}`
    ///
    /// Operation ID: `Vcenter.Phm.HardwareSupportManagers_get`
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// identifier of a hardware support manager
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.phm.HardwareSupportManager`.
    ///
    ///
    /// ## Returns:
    ///
    /// Registration information for a specified HSM.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if user has not provided adequate credentials.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if specified key cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if PHM service hits an internal error.
    pub fn get(&self, key: &str) -> C::Output<crate::api::vcenter::phm::hardware_support_managers::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/phm/hardware-support-managers/{key}")
                .path(&key)
                .json(),
        )
    }

    /// Get Vcenter.Phm.HardwareSupportManagers.ListResult schema, the list of registered HSM keys.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/phm/hardware-support-managers`
    ///
    /// Operation ID: `Vcenter.Phm.HardwareSupportManagers_list`
    ///
    /// ## Returns:
    ///
    /// Vcenter.Phm.HardwareSupportManagers.ListResult contains all registered HSM keys.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if user has not provided adequate credentials.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if PHM service hits an internal error.
    pub fn list(&self) -> C::Output<crate::api::vcenter::phm::hardware_support_managers::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/phm/hardware-support-managers")
                .json(),
        )
    }

    /// Set an existing HSM registration with PHM.
    ///
    /// This operation was added in __vSphere API 8.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Global.VCServer`. 
    ///   -  The resource `com.vmware.vcenter.phm.HardwareSupportManager` referenced by the parameter key requires `Global.VCServer`.
    ///
    /// `PUT /api/vcenter/phm/hardware-support-managers/{key}`
    ///
    /// Operation ID: `Vcenter.Phm.HardwareSupportManagers_set`
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// HSM key for the HSM to be set
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.phm.HardwareSupportManager`.
    ///
    /// ### body
    /// Registration update spec
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if PHM fails to process input spec.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if user has not provided adequate credentials.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if specified HSM key cannot be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if PHM service hits an internal error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if PHM service is not able to handle request.
    pub fn set(
        &self,
        key: &str,
        body: &crate::api::vcenter::phm::hardware_support_managers::SetSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Put, "/vcenter/phm/hardware-support-managers/{key}")
                .path(&key)
                .body(&body)
                .empty(),
        )
    }
}

