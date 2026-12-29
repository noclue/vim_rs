use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object type provides the service interface to report the
/// vSAN cluster space usage information including the space overview, the
/// space usage breakdown to various vSAN object types and the vSAN data
/// efficiency info after enabling vSAN deduplication.  
/// The ManagedEntity can be accessed with MOID of 'vsan-cluster-space-report-system',
/// through vSAN service at vCenter server side.
#[derive(Clone)]
pub struct VsanSpaceReportSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl VsanSpaceReportSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Query the vSAN space usage for the given vSAN object entities which
    /// contain a group of objects like the virtual machine with virtual disks
    /// backed by vSAN objects.
    /// 
    /// Note it can query maximum 100 entities' space
    /// usage in one call for performance consideration.
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// The vSAN cluster
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ComputeResource*.
    ///
    /// ### query_spec
    /// The vSAN space usage query spec to specify the entity
    /// types like virtual machine and the entity UUIDs like
    /// the managed object ID for virtual machines.
    ///
    /// ## Returns:
    ///
    /// The vSAN space usage for the vSAN entity
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn vsan_query_entity_space_usage(&self, cluster: &crate::types::structs::ManagedObjectReference, query_spec: &crate::types::structs::VsanSpaceQuerySpec) -> Result<Option<Vec<crate::types::structs::VsanEntitySpaceUsage>>> {
        let input = crate::mo::vsan_space_report_system::VsanQueryEntitySpaceUsageRequestType {cluster, query_spec, };
        let bytes_opt = self.client.invoke_optional("vsan", "VsanSpaceReportSystem", &self.mo_id, "VsanQueryEntitySpaceUsage", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Query the vSAN space usage including the space usage overview
    /// and the space usage breakdown according to vSAN object type.
    /// 
    /// This API will take less than one or tens seconds to return according
    /// to the number of node and object in the vSAN cluster. The API can also
    /// be used to query vSAN datastore physical capacity and what-if capacity
    /// under specified storage policies.
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// vSAN cluster
    /// 
    /// ***Required privileges:*** System.Read
    /// 
    /// Refers instance of *ComputeResource*.
    ///
    /// ### storage_policies
    /// Storage policies specified to calculate what-if
    /// capacity of the cluster vSAN datastore. Default
    /// value is None
    ///
    /// ### whatif_capacity_only
    /// Flag indicates if the API is called only
    /// for getting vSAN datastore physical capacity
    /// and what-if capacity. Default value is False,
    /// which returns the vSAN space usage including
    /// the space usage overview and the space usage
    /// breakdown according to vSAN object type. When
    /// it is True, the API only returns the vSAN
    /// datastore physical capacity and what-if capacity
    /// under given storage policies.
    ///
    /// ## Returns:
    ///
    /// the vSAN space usage and vSAN datastore capacities.
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn vsan_query_space_usage(&self, cluster: &crate::types::structs::ManagedObjectReference, storage_policies: Option<&[Box<dyn crate::types::traits::VirtualMachineProfileSpecTrait>]>, whatif_capacity_only: Option<bool>) -> Result<crate::types::structs::VsanSpaceUsage> {
        let input = crate::mo::vsan_space_report_system::VsanQuerySpaceUsageRequestType {cluster, storage_policies, whatif_capacity_only, };
        let bytes = self.client.invoke("vsan", "VsanSpaceReportSystem", &self.mo_id, "VsanQuerySpaceUsage", Some(&input))?;
        let result: crate::types::structs::VsanSpaceUsage = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Query the space usage including the space usage overview and the space usage
    /// breakdown based on different datastore types.
    /// 
    /// The API can also be used to
    /// query physical capacity.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// vSAN cluster
    /// 
    /// Refers instance of *ComputeResource*.
    ///
    /// ### query_spec
    /// The QueryVsanManagedStorageSpaceUsageSpec to specify more
    /// detailed query specification.
    ///
    /// ## Returns:
    ///
    /// the space usage aggregated by different datastore type.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: Exception for invalid input arguments, for example,
    /// if the querySpec contains invalid datastore type.
    #[inline]
    pub fn query_vsan_managed_storage_space_usage(&self, cluster: &crate::types::structs::ManagedObjectReference, query_spec: &crate::types::structs::QueryVsanManagedStorageSpaceUsageSpec) -> Result<Vec<crate::types::structs::VsanSpaceUsageWithDatastoreType>> {
        let input = crate::mo::vsan_space_report_system::QueryVsanManagedStorageSpaceUsageRequestType {cluster, query_spec, };
        let bytes = self.client.invoke("vsan", "VsanSpaceReportSystem", &self.mo_id, "QueryVsanManagedStorageSpaceUsage", Some(&input))?;
        let result: Vec<crate::types::structs::VsanSpaceUsageWithDatastoreType> = crate::core::client::unmarshal_array(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
