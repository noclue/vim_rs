// Auto-generated API structs

/// The Vcenter.Inventory.Datastore resource provides operations to retrieve information about datastores.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Datastore<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Datastore<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns datastore information for the specified datastores. The key in the response map is the datastore identifier and the value in the map is the datastore information.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `Datastore` referenced by the parameter datastores requires `System.Read`.
    ///
    /// `GET /api/vcenter/inventory/datastore`
    ///
    /// Operation ID: `Vcenter.Inventory.Datastore_find`
    ///
    /// ## Parameters:
    ///
    /// ### datastores
    /// Identifiers of the datastores for which information will be returned.
    ///
    /// The parameter must contain identifiers for the resource type: `Datastore`.
    ///
    ///
    /// ## Returns:
    ///
    /// Datastore information for the specified datastores. The key in the response map is the datastore identifier and the value in the map is the datastore information.
    ///
    /// The key in the response map will be an identifier for the resource type: `Datastore`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no datastore can be found for one or more of the datastore identifiers in datastores
    pub fn find(&self, datastores: &[String]) -> C::Output<::std::collections::BTreeMap<String, crate::api::vcenter::inventory::datastore::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/inventory/datastore")
                .query("datastores", &datastores)
                .json(),
        )
    }
}

/// The Vcenter.Inventory.Network resource provides operations to retrieve information about vCenter Server networks.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Network<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Network<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns network information for the specified vCenter Server networks. The key in the response map is the network identifier and the value in the map is the network information.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `Network` referenced by the parameter networks requires `System.Read`.
    ///
    /// `GET /api/vcenter/inventory/network`
    ///
    /// Operation ID: `Vcenter.Inventory.Network_find`
    ///
    /// ## Parameters:
    ///
    /// ### networks
    /// Identifiers of the vCenter Server networks for which information will be returned.
    ///
    /// The parameter must contain identifiers for the resource type: `Network`.
    ///
    ///
    /// ## Returns:
    ///
    /// Network information for the specified vCenter Server networks. The key in the response map is the network identifier and the value in the map is the network information.
    ///
    /// The key in the response map will be an identifier for the resource type: `Network`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no datastore can be found for one or more of the vCenter Server network identifiers in networks
    pub fn find(&self, networks: &[String]) -> C::Output<::std::collections::BTreeMap<String, crate::api::vcenter::inventory::network::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/inventory/network")
                .query("networks", &networks)
                .json(),
        )
    }
}

