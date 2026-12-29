use crate::blocking::Client;
use crate::core::client::Result;
/// The *HostSpecificationManager* provides the
/// functionality to update, restrieve and delete
/// *HostSpecification* and
/// *HostSubSpecification*.
#[derive(Clone)]
pub struct HostSpecificationManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostSpecificationManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Delete the host specification of the specified host.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// The specified host for which the specification will be
    /// deleted.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ## Errors:
    ///
    /// ***HostSpecificationOperationFailed***: If the method fails when delete
    /// the spec.
    #[inline]
    pub fn delete_host_specification(&self, host: &crate::types::structs::ManagedObjectReference) -> Result<()> {
        let input = crate::mo::host_specification_manager::DeleteHostSpecificationRequestType {host, };
        self.client.invoke_void("", "HostSpecificationManager", &self.mo_id, "DeleteHostSpecification", Some(&input))
    }
    /// Delete the host sub specification specified by the provided <code>
    /// subSpecname</code> of the specified host.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// The specified host for which the sub specification will be
    /// deleted.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ### sub_spec_name
    /// The name of the host sub specification to be deleted.
    ///
    /// ## Errors:
    ///
    /// ***HostSpecificationOperationFailed***: If the method fails when delete
    /// the sub spec.
    #[inline]
    pub fn delete_host_sub_specification(&self, host: &crate::types::structs::ManagedObjectReference, sub_spec_name: &str) -> Result<()> {
        let input = crate::mo::host_specification_manager::DeleteHostSubSpecificationRequestType {host, sub_spec_name, };
        self.client.invoke_void("", "HostSpecificationManager", &self.mo_id, "DeleteHostSubSpecification", Some(&input))
    }
    /// Query the hosts whose specification was updated in the specified
    /// time period.
    /// 
    /// When the <code>startChangeID</code> isn't provided, it will
    /// return all the host updated before the <code>endChangeID</code>. When the
    /// <code>endChangeID</code> isn't provided, it will return all the hosts
    /// updated after <code>startChangeID</code>. If both aren't provided, all
    /// hosts having host spec will be returned.
    /// The format of the change ID is defined at
    /// *HostSpecification.changeID*.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### start_change_id
    /// The beginning of the time period.
    ///
    /// ### end_change_id
    /// The ending of the time period.
    ///
    /// ## Returns:
    ///
    /// The queried host list.
    /// 
    /// Refers instances of *HostSystem*.
    #[inline]
    pub fn host_spec_get_updated_hosts(&self, start_change_id: Option<&str>, end_change_id: Option<&str>) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let input = crate::mo::host_specification_manager::HostSpecGetUpdatedHostsRequestType {start_change_id, end_change_id, };
        let bytes_opt = self.client.invoke_optional("", "HostSpecificationManager", &self.mo_id, "HostSpecGetUpdatedHosts", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Retrieve the host specification.
    /// 
    /// When the parameter <code>fromHost</code>
    /// is <code>true</code>, the host specification is retrieved from the host;
    /// otherwise, it is from the host specification "database" for this manager.
    /// When retrieved from host, the copy in host specification "database" will
    /// be updated. On success, it will fire a
    /// <code>HostSpecificationChangedEvent</code>.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// The specified host whose host specification will be retrieved.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ### from_host
    /// Whether retrieve from the host.
    ///
    /// ## Returns:
    ///
    /// The host specification of the specified host.
    ///
    /// ## Errors:
    ///
    /// ***HostSpecificationOperationFailed***: If the method fails when retrieve
    /// from host.
    #[inline]
    pub fn retrieve_host_specification(&self, host: &crate::types::structs::ManagedObjectReference, from_host: bool) -> Result<crate::types::structs::HostSpecification> {
        let input = crate::mo::host_specification_manager::RetrieveHostSpecificationRequestType {host, from_host, };
        let bytes = self.client.invoke("", "HostSpecificationManager", &self.mo_id, "RetrieveHostSpecification", Some(&input))?;
        let result: crate::types::structs::HostSpecification = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Update the host specification with the provided copy.
    /// 
    /// If there is no host specification for the host, create the host
    /// specification for this host in the host specification "database";
    /// otherwise, update the host specification with the provided.
    /// *HostSpecification* object.
    /// On success, it will fire a <code>HostSpecificationChangedEvent</code>.
    /// 
    /// ***Required privileges:*** Profile.Edit
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// The host whose specification will be updated.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ### host_spec
    /// The new host specification to be updated with.
    ///
    /// ## Errors:
    ///
    /// ***HostSpecificationOperationFailed***: If the method fails.
    #[inline]
    pub fn update_host_specification(&self, host: &crate::types::structs::ManagedObjectReference, host_spec: &crate::types::structs::HostSpecification) -> Result<()> {
        let input = crate::mo::host_specification_manager::UpdateHostSpecificationRequestType {host, host_spec, };
        self.client.invoke_void("", "HostSpecificationManager", &self.mo_id, "UpdateHostSpecification", Some(&input))
    }
    /// Update the host specification with the provided host sub specification.
    /// 
    /// If there is no host specification for the host, create the host
    /// specification, which contains only the provided host sub specification,
    /// for this host; otherwise, add or update the host specification with the
    /// provided *HostSubSpecification* object.
    /// This method provides a way to incrementally build the host specification.
    /// On success, it will fire a <code>HostSpecificationChangedEvent</code>.
    /// 
    /// ***Required privileges:*** Profile.Edit
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// The host whose specification will be updated.
    /// 
    /// Refers instance of *HostSystem*.
    ///
    /// ### host_sub_spec
    /// The data object for the new host sub specification.
    ///
    /// ## Errors:
    ///
    /// ***HostSpecificationOperationFailed***: If the method fails.
    #[inline]
    pub fn update_host_sub_specification(&self, host: &crate::types::structs::ManagedObjectReference, host_sub_spec: &crate::types::structs::HostSubSpecification) -> Result<()> {
        let input = crate::mo::host_specification_manager::UpdateHostSubSpecificationRequestType {host, host_sub_spec, };
        self.client.invoke_void("", "HostSpecificationManager", &self.mo_id, "UpdateHostSubSpecification", Some(&input))
    }
}
