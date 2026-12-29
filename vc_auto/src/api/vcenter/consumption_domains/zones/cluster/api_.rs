// Auto-generated API structs

/// The Vcenter.ConsumptionDomains.Zones.Cluster.Associations resource provides operations to manage associations of a single consumption-domain zone to multiple vSphere clusters.
///
/// This resource was added in __vSphere API 8.0.0.1__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Associations<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Associations<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Maps a consumption-domain zone to the specified vSphere clusters. If a cluster or a subset of specified clusters are already members of the specified zone, the result is success for those clusters. This operation supports partial success, i.e., it is possible that a subset of the specified clusters get successfully associated with the specified zone but the association fails for a subset of clusters. The returned result will contain the details about only those clusters for which the association failed.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.consumption_domains.Zone` referenced by the parameter zone requires `Zone.Manage`.
    ///
    /// `POST /api/vcenter/consumption-domains/zones/cluster/{zone}/associations?action=add`
    ///
    /// Operation ID: `Vcenter.ConsumptionDomains.Zones.Cluster.Associations_add`
    ///
    /// ## Parameters:
    ///
    /// ### zone
    /// Identifier of the zone to be mapped to the specified vSphere clusters.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    /// ### body
    /// Set of identifiers of vSphere clusters to which the the specified zone should be mapped.
    ///
    /// The parameter must contain identifiers for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Status see *Vcenter.ConsumptionDomains.Zones.Cluster.Associations.Status*. If the operation failed, returns the reason of failures. There will be an error message indicating the identifier of the cluster for which the association failed and the reason of failure. The cluster identifiers that are not present in *Vcenter.ConsumptionDomains.Zones.Cluster.Associations.Status* will have been successfully associated.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if an empty set of clusters is specified.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have all of the privileges described as follows: - The resource com.vmware.vcenter.consumption_domains.Zone referenced by the parameter zone requires Zones.Manage privilege. - Each resource of ClusterComputeResource referenced by the parameter clusters requires Zone.ObjectAttachable privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified zone is not known to this vCenter server.
    ///
    /// ***500 Vapi.Std.Errors.Error***: when unexpected error is encountered.
    pub fn add(
        &self,
        zone: &str,
        body: &[String],
    ) -> C::Output<crate::api::vcenter::consumption_domains::zones::cluster::associations::Status> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/consumption-domains/zones/cluster/{zone}/associations?action=add")
                .path(&zone)
                .body(&body)
                .json(),
        )
    }

    /// Removes the mapping between the specified consumption-domain zone and vSphere cluster. 
    ///    -  If specified cluster is not a member of the specified vSphere Zone, then the task result will be marked as success. 
    ///   -  If the specified vSphere Zone is not associated with any Supervisor, then the the cluster will be immediately removed from the vSphere Zone and the task status will be marked as success. 
    ///   -  If there are workloads that belong to a Supervisor, running in the specified cluster, the VMs and vSphere Pods of those workloads will be evacuated to other clusters in the same vSphere Zone. The evacuation is done by Namespace basis and Namespace evacuations are serialized. This means that the VMs and vSphere Pods running only in one namespace will be attempted to be moved to a different cluster in the same vSphere Zone and the evacuation of the next namespace will only begin once the evacuation of the first namespace has successfully finished. 
    ///   -  The VMs running in the Namespace being evacuated will continue to run without disruption during evacuation. However, the vSphere Pods of that Namespace will be disrupted during as they will be restarted in hosts in the destination cluster. 
    ///   -  The Namespaces that are not yet evacuated or the Namespace being evacuated will allow provisioning of VMs and vSphere Pods. 
    ///   -  If there are Supervisor management infrastructure VMs running in the specified cluster those will be evacuated to other clusters in the same vSphere Zone. 
    ///  The evacuation and remove task will continue attempting above, until the task is completed or the user cancels the task. If the user cancels the returned task, following will happen : 
    ///    -  If there are Supervisor workloads being evacuated, the evacuations will stop and the Namespace undergoing evacuation will be rolled back to the source cluster. If the rollback failed, the status will be updated in the Namespace status at which point, the user has to intervene and manually perform the rollback operation by vMotioning VMs. 
    ///   -  Namespaces which are already evacuated will remain in their current cluster. 
    ///   -  If the supervisor management infrastructure VMs are being vMotioned, those evacuations will be run to completion. 
    ///   -  If the workload evacuations are completed and the cluster is about to be removed from the vSphere Zone, the task becomes uncancellable and hence the cancellation of the task will return an error. 
    ///
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.consumption_domains.Zone` referenced by the parameter zone requires `Zone.Manage`. 
    ///   -  The resource `ClusterComputeResource` referenced by the parameter cluster requires `Zone.ObjectAttachable`.
    ///
    /// `POST /api/vcenter/consumption-domains/zones/cluster/{zone}/associations?action=evacuate-and-remove&vmw-task=true`
    ///
    /// Operation ID: `Vcenter.ConsumptionDomains.Zones.Cluster.Associations_evacuateAndRemove$Task`
    ///
    /// ## Parameters:
    ///
    /// ### zone
    /// Identifier of the zone for which the mapping needs to be removed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    /// ### body
    /// Identifier of the vSphere cluster which needs to be removed from the vSphere Zone.
    ///
    /// The parameter must be an identifier for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified vSphere Zone is not known to this vCenter server or the specified vSphere cluster is not known to this vCenter server.
    ///
    /// ***409 Vapi.Std.Errors.ConcurrentChange***: if there is another cluster being evacuated and removed concurrently in the same vSphere Zone.
    ///
    /// ***500 Vapi.Std.Errors.Error***: when unexpected error is encountered.
    pub fn evacuate_and_remove_task(
        &self,
        zone: &str,
        body: &str,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/consumption-domains/zones/cluster/{zone}/associations?action=evacuate-and-remove&vmw-task=true")
                .path(&zone)
                .body(&body)
                .json(),
        )
    }

    /// Returns identifiers of the clusters that are mapped to the specified consumption-domain zone.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.consumption_domains.Zone` referenced by the parameter zone requires `System.Read`.
    ///
    /// `GET /api/vcenter/consumption-domains/zones/cluster/{zone}/associations`
    ///
    /// Operation ID: `Vcenter.ConsumptionDomains.Zones.Cluster.Associations_get`
    ///
    /// ## Parameters:
    ///
    /// ### zone
    /// Identifier of the zone to be queried for its associated vSphere clusters.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    ///
    /// ## Returns:
    ///
    /// The set of vSphere clusters mapped to the specified zone.
    ///
    /// The response will contain identifiers for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have all of the privileges described as follows: - The resource com.vmware.vcenter.consumption_domains.Zone referenced by the parameter zone requires System.Read privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified zone is not known to this vCenter server.
    ///
    /// ***500 Vapi.Std.Errors.Error***: when unexpected error is encountered.
    pub fn get(&self, zone: &str) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/consumption-domains/zones/cluster/{zone}/associations")
                .path(&zone)
                .json(),
        )
    }

    /// Removes the mapping between the specified consumption-domain zone and vSphere clusters. If a cluster or a subset of specified clusters are not members of the specified zone, then the result is a success for those clusters. In order to remove the mapping between a zone and a cluster, there must not be any workload running in that zone because removing the mapping between a zone and a cluster could result in undefined behavior for the entities depending on this mapping to be present. This operation supports partial success, i.e., it is possible that the mapping gets successfully removed for a subset of the clusters but fails for another subset of the clusters. The returned result will contain the details about only those clusters for which the operation failed.
    ///
    /// This operation was added in __vSphere API 8.0.0.1__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.vcenter.consumption_domains.Zone` referenced by the parameter zone requires `Zone.Manage`.
    ///
    /// `POST /api/vcenter/consumption-domains/zones/cluster/{zone}/associations?action=remove`
    ///
    /// Operation ID: `Vcenter.ConsumptionDomains.Zones.Cluster.Associations_remove`
    ///
    /// ## Parameters:
    ///
    /// ### zone
    /// Identifier of the zone for which the mapping needs to be removed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.vcenter.consumption_domains.Zone`.
    ///
    /// ### body
    /// Set of identifiers of vSphere clusters which need to be removed from the mapping.
    ///
    /// The parameter must contain identifiers for the resource type: `ClusterComputeResource`.
    ///
    ///
    /// ## Returns:
    ///
    /// Status see *Vcenter.ConsumptionDomains.Zones.Cluster.Associations.Status*. If the operation failed, returns the reason of failures. There will be an error message indicating the identifier of the cluster for which the association removal failed and the reason of failure.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if there is a workload running in the specified zone and depends on this zone's cluster associations to be present.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if the user doesn't have all of the privileges described as follows: - The resource com.vmware.vcenter.consumption_domains.Zone referenced by the parameter zone requires Zones.Manage privilege. - Each resource of ClusterComputeResource referenced by the parameter clusters requires Zone.ObjectAttachable privilege.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified zone is not known to this vCenter server.
    ///
    /// ***500 Vapi.Std.Errors.Error***: when unexpected error is encountered.
    pub fn remove(
        &self,
        zone: &str,
        body: &[String],
    ) -> C::Output<crate::api::vcenter::consumption_domains::zones::cluster::associations::Status> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/consumption-domains/zones/cluster/{zone}/associations?action=remove")
                .path(&zone)
                .body(&body)
                .json(),
        )
    }
}

