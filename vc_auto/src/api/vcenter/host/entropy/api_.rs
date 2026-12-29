// Auto-generated API structs

/// The Vcenter.Host.Entropy.ExternalPool resource provides operations to send entropy data and query external entropy pool information on an ESX host. Clients can check the entropy level of an ESX host using the *GET /vcenter/host/{host}/entropy/external-pool* operation to check *Vcenter.Host.Entropy.ExternalPool.Info*. When the entropy level has dropped below a threshold, a client can use the *POST /vcenter/host/{host}/entropy/external-pool?action=add* operation to add additional entropy until as required.
///
/// This resource was added in __vSphere API 8.0.1.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ExternalPool<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ExternalPool<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Adds additional entropy to the pool. This API will accept maximum (*Vcenter.Host.Entropy.ExternalPool.Info.capacity* - *Vcenter.Host.Entropy.ExternalPool.Info.currently_available*) bytes of entropy. Extra entropy data sent will be discarded.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `HostSystem` referenced by the parameter host requires `Host.Entropy.Write`.
    ///
    /// `POST /api/vcenter/host/{host}/entropy/external-pool?action=add`
    ///
    /// Operation ID: `Vcenter.Host.Entropy.ExternalPool_add`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    /// ### body
    /// contains buffer of entropy data.
    ///
    ///
    /// ## Returns:
    ///
    /// Result of add operation.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the host is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the host is not available.
    pub fn add(
        &self,
        host: &str,
        body: &crate::api::vcenter::host::entropy::external_pool::AddSpec,
    ) -> C::Output<crate::api::vcenter::host::entropy::external_pool::AddResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/host/{host}/entropy/external-pool?action=add")
                .path(&host)
                .body(&body)
                .json(),
        )
    }

    /// Retrieves the entropy pool details of a host including current entropy level.
    ///
    /// This operation was added in __vSphere API 8.0.1.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `HostSystem` referenced by the parameter host requires `Host.Entropy.Read`.
    ///
    /// `GET /api/vcenter/host/{host}/entropy/external-pool`
    ///
    /// Operation ID: `Vcenter.Host.Entropy.ExternalPool_get`
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// Identifier of the host.
    ///
    /// The parameter must be an identifier for the resource type: `HostSystem`.
    ///
    ///
    /// ## Returns:
    ///
    /// Entropy details of a host.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the caller is not authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the host is not found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if there is a generic error.
    ///
    /// ***503 Vapi.Std.Errors.ServiceUnavailable***: if the host is not available.
    pub fn get(&self, host: &str) -> C::Output<crate::api::vcenter::host::entropy::external_pool::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/host/{host}/entropy/external-pool")
                .path(&host)
                .json(),
        )
    }
}

