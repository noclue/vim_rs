// Auto-generated API structs

/// The Vcenter.Namespaces.Instances.Zones resource provides operations to manage vSphere zones associated with namespaces.
///
/// This resource was added in __vSphere API 9.0.0.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Zones<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Zones<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Removes the zone from a vSphere namespace. 
    ///
    ///  By default, zones will be marked for deletion. When zones are marked, new workloads will not be permitted to be scheduled on the zone, and existing workloads will not be permitted to restart. The users will need to remove their workloads from the zone. Once drained of all workloads, the zone deletion from the namespace will complete automatically. This gives the user the opportunity to gracefully stop their workloads and reschedule them on other available zones in the namespace.
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.namespaces.Instance` referenced by the parameter namespace requires `Namespaces.Configure`.
    ///
    /// `DELETE /api/vcenter/namespaces/instances/{namespace}/zones/{zone}`
    ///
    /// Operation ID: `Vcenter.Namespaces.Instances.Zones_delete`
    ///
    /// ## Parameters:
    ///
    /// ### namespace
    /// Identifier for the namespace.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.namespaces.Instance`.
    ///
    /// ### zone
    /// Identifier for the zone to be removed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user does not have Namespaces.Configure privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the ID namespace or zone could not be located.
    ///
    /// ***500 Vapi.Std.Errors.Error***: for any other error.
    pub fn delete(
        &self,
        namespace: &str,
        zone: &str,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/vcenter/namespaces/instances/{namespace}/zones/{zone}")
                .path(&namespace)
                .path(&zone)
                .empty(),
        )
    }
}

