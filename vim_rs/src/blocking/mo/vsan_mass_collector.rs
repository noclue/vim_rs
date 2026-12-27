use crate::blocking::Client;
use crate::core::client::Result;
/// VsanMassCollector contains a collection of APIs to query vSAN management API's
/// and values of managed object properties.
/// 
/// The Managed Entity can be accessed
/// through MOID of vsan-mass-collector through vSAN service at vCenter server
/// side.
#[derive(Clone)]
pub struct VsanMassCollector {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl VsanMassCollector {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Retrieve properties for an object type with specs.
    /// 
    /// ***Required privileges:*** Global.Settings
    ///
    /// ## Parameters:
    ///
    /// ### mass_collector_specs
    /// specify a list of objects, properties, constraints
    /// for retrieve.
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn vsan_retrieve_properties(&self, mass_collector_specs: &[crate::types::structs::VsanMassCollectorSpec]) -> Result<Option<Vec<crate::types::structs::ObjectContent>>> {
        let input = crate::mo::vsan_mass_collector::VsanRetrievePropertiesRequestType {mass_collector_specs, };
        let bytes_opt = self.client.invoke_optional("vsan", "VsanMassCollector", &self.mo_id, "VsanRetrieveProperties", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
}
