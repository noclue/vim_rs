use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object provides for NTP and date/time related
/// configuration on a host.
/// 
/// Information regarding the running status of the NTP daemon and
/// functionality to start and stop the daemon is provided by the
/// *HostServiceSystem* object.
#[derive(Clone)]
pub struct HostDateTimeSystem {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostDateTimeSystem {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Retrieves the list of available timezones on the host.
    /// 
    /// The API works off the public domain 'tz' timezone database.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Returns:
    ///
    /// List of available timezones on the host.
    #[inline]
    pub fn query_available_time_zones(&self) -> Result<Option<Vec<crate::types::structs::HostDateTimeSystemTimeZone>>> {
        let bytes_opt = self.client.invoke_optional("", "HostDateTimeSystem", &self.mo_id, "QueryAvailableTimeZones", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Get the current DateTime on the host.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Returns:
    ///
    /// Current DateTime on the host.
    #[inline]
    pub fn query_date_time(&self) -> Result<String> {
        let bytes = self.client.invoke("", "HostDateTimeSystem", &self.mo_id, "QueryDateTime", None)?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Refresh the DateTime related settings to pick up any changes that might
    /// have occurred.
    /// 
    /// ***Required privileges:*** Host.Config.DateTime
    #[inline]
    pub fn refresh_date_time_system(&self) -> Result<()> {
        self.client.invoke_void("", "HostDateTimeSystem", &self.mo_id, "RefreshDateTimeSystem", None)
    }
    /// Run a test to validate current time service configuration is functioning
    /// normally.
    /// 
    /// The report will provide a localized diagnostic of any issues.
    /// Only one diagnostic test may be running at a time.
    /// 
    /// ***Since:*** vSphere API Release 7.0.3.0
    /// 
    /// ***Required privileges:*** Host.Config.DateTime
    ///
    /// ## Returns:
    ///
    /// The status of the time service on this host based on present time
    /// service configuration.
    #[inline]
    pub fn test_time_service(&self) -> Result<Option<crate::types::structs::HostDateTimeSystemServiceTestResult>> {
        let bytes_opt = self.client.invoke_optional("", "HostDateTimeSystem", &self.mo_id, "TestTimeService", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Update the DateTime configuration of the host.
    /// 
    /// ***Required privileges:*** Host.Config.DateTime
    ///
    /// ## Parameters:
    ///
    /// ### config
    /// The new DateTime configuration information.
    ///
    /// ## Errors:
    ///
    /// ***HostConfigFault***: if an error occurs.
    #[inline]
    pub fn update_date_time_config(&self, config: &crate::types::structs::HostDateTimeConfig) -> Result<()> {
        let input = crate::mo::host_date_time_system::UpdateDateTimeConfigRequestType {config, };
        self.client.invoke_void("", "HostDateTimeSystem", &self.mo_id, "UpdateDateTimeConfig", Some(&input))
    }
    /// Update the date/time on the host.
    /// 
    /// This method should be used with caution since network delays, execution
    /// delays can result in time skews.
    /// 
    /// ***Required privileges:*** Host.Config.DateTime
    ///
    /// ## Parameters:
    ///
    /// ### date_time
    /// DateTime to update the host to.
    ///
    /// ## Errors:
    ///
    /// ***HostConfigFault***: if an error occurs.
    #[inline]
    pub fn update_date_time(&self, date_time: &str) -> Result<()> {
        let input = crate::mo::host_date_time_system::UpdateDateTimeRequestType {date_time, };
        self.client.invoke_void("", "HostDateTimeSystem", &self.mo_id, "UpdateDateTime", Some(&input))
    }
    /// The DateTime configuration of the host.
    /// 
    /// ***Required privileges:*** System.Read
    ///
    /// ## Returns:
    ///
    /// DateTime configuration of the host.
    #[inline]
    pub fn date_time_info(&self) -> Result<crate::types::structs::HostDateTimeInfo> {
        let pv_opt = self.client.fetch_property_raw("", "HostDateTimeSystem", &self.mo_id, "dateTimeInfo")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property dateTimeInfo was empty".to_string()))?;
        let result: crate::types::structs::HostDateTimeInfo = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
}
