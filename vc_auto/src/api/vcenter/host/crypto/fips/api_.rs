// Auto-generated API structs

/// The Vcenter.Host.Crypto.Fips.Modules resource provides a mapping of the ESX hosts this vCenter server manages to the FIPS validated crypto modules installed on them. Only modules from the hosts base VIBs are listed.
///
/// This resource was added in __vSphere API 9.1.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Modules<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Modules<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Return a list of FIPS validated crypto modules installed on the hosts in the inventory.
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/host/crypto/fips/modules`
    ///
    /// Operation ID: `Vcenter.Host.Crypto.Fips.Modules_list`
    ///
    /// ## Returns:
    ///
    /// crypto modules installed on this vCenter server and its ESXi hosts.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the filter or iterate specs are not valid or if any MoId is not valid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user doesn't have the System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the crypto modules info is not available.
    pub fn list(&self, options: &crate::api::vcenter::host::crypto::fips::modules::ListOptions) -> C::Output<crate::api::vcenter::host::crypto::fips::modules::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/host/crypto/fips/modules")
                .query("hosts", &options.hosts)
                .query("names", &options.names)
                .query("versions", &options.versions)
                .query("iterate", &options.iterate)
                .json(),
        )
    }
}

