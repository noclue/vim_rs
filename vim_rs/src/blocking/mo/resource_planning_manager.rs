use crate::blocking::Client;
use crate::core::client::Result;
#[derive(Clone)]
pub struct ResourcePlanningManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl ResourcePlanningManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Estimates the database size required to store VirtualCenter data.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Parameters:
    ///
    /// ### db_size_param
    /// *DatabaseSizeParam*
    /// Contains the summary of an inventory for which the database size
    /// requirements are to be computed. It also contains
    /// the historic interval setting for which the database
    /// computations are to be done. This is an optional parameter and
    /// the current virtual center historical settings are used by default.
    /// There are many other optional fields in the dbSizeParam structure
    /// that are appropriately filled up based on some heuristics.
    ///
    /// ## Returns:
    ///
    /// *DatabaseSizeEstimate*
    /// Returns the size required in MB of the database and the number of database
    /// rows.
    #[inline]
    pub fn estimate_database_size(&self, db_size_param: &crate::types::structs::DatabaseSizeParam) -> Result<crate::types::structs::DatabaseSizeEstimate> {
        let input = crate::mo::resource_planning_manager::EstimateDatabaseSizeRequestType {db_size_param, };
        let bytes = self.client.invoke("", "ResourcePlanningManager", &self.mo_id, "EstimateDatabaseSize", Some(&input))?;
        let result: crate::types::structs::DatabaseSizeEstimate = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
