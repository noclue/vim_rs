use crate::blocking::Client;
use crate::core::client::Result;
/// CertificateManager provides an interface for managing the SSL
/// certificates used by the ESX server.
#[derive(Clone)]
pub struct CertificateManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl CertificateManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Re-fetches certificates of trusted CAs and the Certificate Revocation
    /// Lists (CRL) from the appropriate authoritative source and pushes them to
    /// the hosts.
    /// 
    /// ***Required privileges:*** Certificate.Manage
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// the hosts on which the certificates need to be refreshed
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    #[inline]
    pub fn cert_mgr_refresh_ca_certificates_and_cr_ls_task(&self, host: &[crate::types::structs::ManagedObjectReference]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::certificate_manager::CertMgrRefreshCaCertificatesAndCrLsRequestType {host, };
        let bytes = self.client.invoke("", "CertificateManager", &self.mo_id, "CertMgrRefreshCACertificatesAndCRLs_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Gets CSRs from the hosts and then gets these certificates signed by the
    /// VMware Certificate Service and pushes them down to the hosts.
    /// 
    /// ***Required privileges:*** Certificate.Manage
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// the hosts on which the certificates need to be refreshed
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    #[inline]
    pub fn cert_mgr_refresh_certificates_task(&self, host: &[crate::types::structs::ManagedObjectReference]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::certificate_manager::CertMgrRefreshCertificatesRequestType {host, };
        let bytes = self.client.invoke("", "CertificateManager", &self.mo_id, "CertMgrRefreshCertificates_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Revokes the certificates of some hosts.
    /// 
    /// ***Required privileges:*** Certificate.Manage
    ///
    /// ## Parameters:
    ///
    /// ### host
    /// the hosts on which the certificates need to be revoked
    /// 
    /// Refers instances of *HostSystem*.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    #[inline]
    pub fn cert_mgr_revoke_certificates_task(&self, host: &[crate::types::structs::ManagedObjectReference]) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::certificate_manager::CertMgrRevokeCertificatesRequestType {host, };
        let bytes = self.client.invoke("", "CertificateManager", &self.mo_id, "CertMgrRevokeCertificates_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
}
