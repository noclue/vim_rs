// Auto-generated API structs

/// The Vcenter.ConsumptionDomains.Zones resource provides operations to manage consumption-domain zones.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Zones<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Zones<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a zone based on the provided specifications.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Zone.Manage`.
    ///
    /// `POST /api/vcenter/consumption-domains/zones`
    ///
    /// Operation ID: `Vcenter.ConsumptionDomains.Zones_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specifications for the zone to be created.
    ///
    ///
    /// ## Returns:
    ///
    /// The identifier of the created zone.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.AlreadyExists*** if a zone with the same identifier already exists in this vCenter server.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument*** if any of the input information in the createSpec is invalid.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have Zones.Manage privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: when unexpected error is encountered.
    pub fn create(
        &self,
        body: &crate::api::vcenter::consumption_domains::zones::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/consumption-domains/zones")
                .body(&body)
                .json(),
        )
    }

    /// Deletes the zone with the specified identifier. In order to delete a zone, there must not be any workload running in that zone because deleting the zone without removing all the dependencies on that zone can cause undefined behavior for the entities depending on this zone to be present.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `Zone.Manage`.
    ///
    /// `DELETE /api/vcenter/consumption-domains/zones/{zone}`
    ///
    /// Operation ID: `Vcenter.ConsumptionDomains.Zones_delete`
    ///
    /// ## Parameters:
    ///
    /// ### zone
    /// Identifier of the zone to be deleted.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if there is a workload running in the specified zone and depends on this zone to be present.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have all of the privileges described as follows: - The resource com.vmware.vcenter.consumption_domains.Zone referenced by the parameter zone requires Zones.Manage privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if no zone with the specified identifier is found in this vCenter server.
    ///
    /// ***500 Vapi.Std.Errors.Error***: when unexpected error is encountered.
    pub fn delete(&self, zone: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/consumption-domains/zones/{zone}")
                .path(&zone)
                .empty(),
        )
    }

    /// Returns the information about a specific zone.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/consumption-domains/zones/{zone}`
    ///
    /// Operation ID: `Vcenter.ConsumptionDomains.Zones_get`
    ///
    /// ## Parameters:
    ///
    /// ### zone
    /// Identifier of the zone for which information should be retrieved.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    ///
    /// ## Returns:
    ///
    /// Detailed information about the specified zone.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have all of the privileges described as follows: - The resource com.vmware.vcenter.consumption_domains.Zone referenced by the parameter zone requires System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a zone with this identifier does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: when unexpected error is encountered.
    pub fn get(&self, zone: &str) -> C::Output<crate::api::vcenter::consumption_domains::zones::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/consumption-domains/zones/{zone}")
                .path(&zone)
                .json(),
        )
    }

    /// Returns information about the zones available on this vCenter server, where the zones need to match *Vcenter.ConsumptionDomains.Zones.FilterSpec*.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/consumption-domains/zones`
    ///
    /// Operation ID: `Vcenter.ConsumptionDomains.Zones_list`
    ///
    /// ## Returns:
    ///
    /// The list of zones available on this vCenter that match the criteria specified in *Vcenter.ConsumptionDomains.Zones.FilterSpec*.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have all of the privileges described as follows: - The resource com.vmware.vcenter.consumption_domains.Zone referenced by the parameter zones in Vcenter.ConsumptionDomains.Zones.FilterSpec requires System.Read privilege.
    ///
    /// ***500 Vapi.Std.Errors.Error***: when unexpected error is encountered.
    pub fn list(&self, options: &crate::api::vcenter::consumption_domains::zones::ListOptions) -> C::Output<crate::api::vcenter::consumption_domains::zones::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/consumption-domains/zones")
                .query("zones", &options.zones)
                .json(),
        )
    }
}

