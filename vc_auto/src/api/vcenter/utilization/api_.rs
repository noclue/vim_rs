// Auto-generated API structs

/// The Vcenter.Utilization.Connections resource provides connection utilization information for vCenter server processes that are accessible from outside the vCenter. 
///
///  The data provided by this resource can also be obtained using netstat on the vCenter VM.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Connections<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Connections<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Lists the connection utilization of vCenter server processes.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/utilization/connections`
    ///
    /// Operation ID: `Vcenter.Utilization.Connections_list`
    ///
    /// ## Returns:
    ///
    /// Utilization of listening ports for vCenter server processes.
    pub fn list(&self, options: &crate::api::vcenter::utilization::connections::ListOptions) -> C::Output<crate::api::vcenter::utilization::connections::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/utilization/connections")
                .query("services", &options.services)
                .query("ports", &options.ports)
                .json(),
        )
    }
}

/// The Vcenter.Utilization.Proxies resource provides utilization statistics for vCenter's HTTP routes available through a proxy.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Proxies<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Proxies<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Get vCenter proxies utilization.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/utilization/proxies`
    ///
    /// Operation ID: `Vcenter.Utilization.Proxies_list`
    ///
    /// ## Returns:
    ///
    /// vCenter proxies utilization.
    pub fn list(&self, options: &crate::api::vcenter::utilization::proxies::ListOptions) -> C::Output<crate::api::vcenter::utilization::proxies::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/utilization/proxies")
                .query("services", &options.services)
                .json(),
        )
    }
}

