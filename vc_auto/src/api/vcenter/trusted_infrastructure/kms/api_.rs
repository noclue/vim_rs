// Auto-generated API structs

/// This resource is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__. Deprecated since the removal of vcenter trusted infrastructure. 
///
/// __API is disabled and returns errors as of vSphere API 9.0.0.0.__
///
/// The Vcenter.TrustedInfrastructure.Kms.Services resource contains information about the registered instances of the Key Provider Service in vCenter.
///
/// This resource was added in __vSphere API 7.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Services<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Services<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Registers a Key Provider Service instance in this vCenter.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ManageTrustedHosts`.
    ///
    /// `POST /api/vcenter/trusted-infrastructure/kms/services`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.Kms.Services_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The CreateSpec for the new service.
    ///
    ///
    /// ## Returns:
    ///
    /// ID of the newly registered Key Provider Service instance.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.kms.Service`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if there is already a Key Provider Service instance with the same Address.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if the CreateSpec contains invalid data.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    #[deprecated]
    pub fn create(
        &self,
        body: &crate::api::vcenter::trusted_infrastructure::kms::services::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/trusted-infrastructure/kms/services")
                .body(&body)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Removes a currently registered Key Provider Service instance from this vCenter.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ManageTrustedHosts`.
    ///
    /// `DELETE /api/vcenter/trusted-infrastructure/kms/services/{service}`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.Kms.Services_delete`
    ///
    /// ## Parameters:
    ///
    /// ### service
    /// the Key Provider Service instance unique identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.kms.Service`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the Key Provider Service instance is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.Error*** if an error occurred while deleting the service.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy*** if the Key Provider Service instance is used by a configuration on a cluster level.
    #[deprecated]
    pub fn delete(&self, service: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/trusted-infrastructure/kms/services/{service}")
                .path(&service)
                .empty(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Returns the detailed information about a registered Key Provider Service instance in this vCenter.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadTrustedHosts`.
    ///
    /// `GET /api/vcenter/trusted-infrastructure/kms/services/{service}`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.Kms.Services_get`
    ///
    /// ## Parameters:
    ///
    /// ### service
    /// the Key Provider Service instance unique identifier.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.trusted_infrastructure.kms.Service`.
    ///
    ///
    /// ## Returns:
    ///
    /// Detailed information about the specified Key Provider Service instance.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if there is no Key Provider Service instance with the specified ID.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if an error occurred while getting the data.
    #[deprecated]
    pub fn get(&self, service: &str) -> C::Output<crate::api::vcenter::trusted_infrastructure::kms::services::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/trusted-infrastructure/kms/services/{service}")
                .path(&service)
                .json(),
        )
    }

    /// This operation is deprecated as of __vSphere API 8.0.3.0__ and removed in __vSphere API 9.0.0.0__.
    ///
    /// Returns basic information about all registered Key Provider Service instances in this vCenter.
    ///
    /// This operation was added in __vSphere API 7.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `TrustedAdmin.ReadTrustedHosts`.
    ///
    /// `POST /api/vcenter/trusted-infrastructure/kms/services?action=query`
    ///
    /// Operation ID: `Vcenter.TrustedInfrastructure.Kms.Services_list`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Return only services matching the specified filters.
    ///
    /// If missing or `null` return all services.
    ///
    ///
    /// ## Returns:
    ///
    /// Basic information about all registered Key Provider Service instances in this vCenter.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if an error occurred while getting the data.
    #[deprecated]
    pub fn list(
        &self,
        body: Option<&crate::api::vcenter::trusted_infrastructure::kms::services::FilterSpec>,
    ) -> C::Output<Vec<crate::api::vcenter::trusted_infrastructure::kms::services::Summary>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/trusted-infrastructure/kms/services?action=query")
                .body(&body)
                .json(),
        )
    }
}

