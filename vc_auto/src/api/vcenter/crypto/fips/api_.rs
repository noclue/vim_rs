// Auto-generated API structs

/// The Vcenter.Crypto.Fips.Modules resource provides functionality to list the FIPS validated crypto modules installed on the vCenter server as well as an aggregation of the modules on the ESXi hosts it manages. Only ESX modules from the hosts base VIBs are listed.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Modules<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Modules<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns aggregated information about the FIPS validated crypto modules on this vCenter server and the ESXi hosts it manages.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/crypto/fips/modules`
    ///
    /// Operation ID: `Vcenter.Crypto.Fips.Modules_list`
    ///
    /// ## Returns:
    ///
    /// List of crypto modules.
    ///
    ///
    /// ## Errors:
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the crypto modules info is not available.
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::crypto::fips::modules::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/crypto/fips/modules")
                .json(),
        )
    }
}

