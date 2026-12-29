use crate::blocking::Client;
use crate::core::client::Result;
/// The *HostActiveDirectoryAuthentication* managed object
/// indicates domain membership status and provides methods
/// for adding a host to and removing a host from a domain.
#[derive(Clone)]
pub struct HostActiveDirectoryAuthentication {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl HostActiveDirectoryAuthentication {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Deprecated as of vSphere API 8.0U3, and there is no replacement for it.
    /// 
    /// Disables console authentication using a local smart card and reader.
    /// 
    /// ***Required privileges:*** Host.Config.AuthenticationStore
    ///
    /// ## Errors:
    ///
    /// ***ActiveDirectoryFault***: if the active directory client could not
    /// be reconfigured.
    /// 
    /// ***HostConfigFault***: if the host configuration prevents smart card
    /// authentication from being disabled.
    #[inline]
    pub fn disable_smart_card_authentication(&self) -> Result<()> {
        self.client.invoke_void("", "HostActiveDirectoryAuthentication", &self.mo_id, "DisableSmartCardAuthentication", None)
    }
    /// Deprecated as of vSphere API 8.0U3, and there is no replacement for it.
    /// 
    /// Enables console authentication using a local smart card and reader.
    /// 
    /// To take effect this feature requires an active domain membership to a
    /// domain with users configured to authenticate using smart cards.
    /// 
    /// ***Required privileges:*** Host.Config.AuthenticationStore
    ///
    /// ## Errors:
    ///
    /// ***ActiveDirectoryFault***: if the active directory client could not
    /// be reconfigured.
    /// 
    /// ***HostConfigFault***: if the host configuration prevents smart card
    /// authentication from being enabled.
    #[inline]
    pub fn enable_smart_card_authentication(&self) -> Result<()> {
        self.client.invoke_void("", "HostActiveDirectoryAuthentication", &self.mo_id, "EnableSmartCardAuthentication", None)
    }
    /// Import the CAM server's certificate to the local store of vmwauth.
    /// 
    /// The certificate should have already been uploaded to ESXi file system.
    /// 
    /// ***Required privileges:*** Host.Config.AuthenticationStore
    ///
    /// ## Parameters:
    ///
    /// ### cert_path
    /// full path of the certificate on ESXi
    ///
    /// ### cam_server
    /// IP of server providing the CAM service.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***FileNotFound***: if the certificate file does not exist
    /// 
    /// ***InvalidCAMServer***: if camServer is not a valid IP address
    /// 
    /// ***ActiveDirectoryFault***: for any problem that is not handled with a more specific fault.
    #[inline]
    pub fn import_certificate_for_cam_task(&self, cert_path: &str, cam_server: &str) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_active_directory_authentication::ImportCertificateForCamRequestType {cert_path, cam_server, };
        let bytes = self.client.invoke("", "HostActiveDirectoryAuthentication", &self.mo_id, "ImportCertificateForCAM_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Deprecated as of vSphere API 8.0U3, and there is no replacement for it.
    /// 
    /// Install a trust anchor certificate for smart card authentication.
    /// 
    /// ***Required privileges:*** Host.Config.AuthenticationStore
    ///
    /// ## Parameters:
    ///
    /// ### cert
    /// SSL certificate in PEM format
    ///
    /// ## Errors:
    ///
    /// ***HostConfigFault***: if the host configuration prevents the
    /// certificate from being installed.
    #[inline]
    pub fn install_smart_card_trust_anchor(&self, cert: &str) -> Result<()> {
        let input = crate::mo::host_active_directory_authentication::InstallSmartCardTrustAnchorRequestType {cert, };
        self.client.invoke_void("", "HostActiveDirectoryAuthentication", &self.mo_id, "InstallSmartCardTrustAnchor", Some(&input))
    }
    /// Adds the host to an Active Directory domain.
    /// 
    /// If the *HostAuthenticationStoreInfo*.*HostAuthenticationStoreInfo.enabled*
    /// property is <code>True</code> (accessed through the <code>info</code> property),
    /// the host has joined a domain.
    /// The vSphere API will throw the <code>InvalidState</code> fault if you try
    /// to add a host to a domain when the host has already joined a domain.
    /// 
    /// ***Required privileges:*** Host.Config.AuthenticationStore
    ///
    /// ## Parameters:
    ///
    /// ### domain_name
    /// Name of the domain to be joined.
    ///
    /// ### user_name
    /// Name for an Active Directory account
    /// that has the authority to add hosts to the domain.
    ///
    /// ### password
    /// Password for the <code>userName</code> account.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: if the host has already joined a domain.
    /// 
    /// ***BlockedByFirewall***: if ports needed by the join operation are
    /// blocked by the firewall.
    /// 
    /// ***HostConfigFault***: if the host configuration prevents the join operation
    /// from succeeding.
    /// 
    /// ***InvalidLogin***: if <code>userName</code> and <code>password</code>
    /// are not valid user credentials.
    /// 
    /// ***DomainNotFound***: if the domain controller for <code>domainName</code>
    /// cannot be reached.
    /// 
    /// ***NoPermissionOnAD***: if <code>userName</code> has no right to add hosts to the domain.
    /// 
    /// ***InvalidHostName***: if the domain part of the host's FQDN doesn't match
    /// the domain being joined.
    /// 
    /// ***ClockSkew***: if the clocks of the host and the domain controller
    /// differ by more than the allowed amount of time.
    /// 
    /// ***ActiveDirectoryFault***: for any problem that is not handled with a more specific fault.
    /// 
    /// ***TaskInProgress***: if the *HostActiveDirectoryAuthentication* object is busy.
    #[inline]
    pub fn join_domain_task(&self, domain_name: &str, user_name: &str, password: &str) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_active_directory_authentication::JoinDomainRequestType {domain_name, user_name, password, };
        let bytes = self.client.invoke("", "HostActiveDirectoryAuthentication", &self.mo_id, "JoinDomain_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Adds the host to an Active Directory domain through CAM service.
    /// 
    /// If the *HostAuthenticationStoreInfo*.*HostAuthenticationStoreInfo.enabled*
    /// property is <code>True</code> (accessed through the <code>info</code> property),
    /// the host has joined a domain.
    /// The vSphere API will throw the <code>InvalidState</code> fault if you try
    /// to add a host to a domain when the host has already joined a domain.
    /// 
    /// ***Required privileges:*** Host.Config.AuthenticationStore
    ///
    /// ## Parameters:
    ///
    /// ### domain_name
    /// Name of the domain to be joined.
    ///
    /// ### cam_server
    /// Name of server providing the CAM service.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: if the host has already joined a domain.
    /// 
    /// ***BlockedByFirewall***: if ports needed by the join operation are
    /// blocked by the firewall.
    /// 
    /// ***HostConfigFault***: if the host configuration prevents the join operation
    /// from succeeding.
    /// 
    /// ***DomainNotFound***: if the domain controller for <code>domainName</code>
    /// cannot be reached.
    /// 
    /// ***InvalidHostName***: if the domain part of the host's FQDN doesn't match
    /// the domain being joined.
    /// 
    /// ***ClockSkew***: if the clocks of the host and the domain controller
    /// differ by more than the allowed amount of time.
    /// 
    /// ***InvalidCAMServer***: if camServer is not a valid IP address, or
    /// if camServer is not accessible.
    /// 
    /// ***InvalidCAMCertificate***: if the certificate of the given CAM server
    /// cannot be verified.
    /// 
    /// ***CAMServerRefusedConnection***: if the specified CAM server is not
    /// reachable, or
    /// if the server denied access.
    /// 
    /// ***ActiveDirectoryFault***: for any problem that is not handled with a more specific fault.
    /// 
    /// ***TaskInProgress***: if the *HostActiveDirectoryAuthentication* object is busy.
    #[inline]
    pub fn join_domain_with_cam_task(&self, domain_name: &str, cam_server: &str) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_active_directory_authentication::JoinDomainWithCamRequestType {domain_name, cam_server, };
        let bytes = self.client.invoke("", "HostActiveDirectoryAuthentication", &self.mo_id, "JoinDomainWithCAM_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Removes the host from the Active Directory domain to which it belongs.
    /// 
    /// ***Required privileges:*** Host.Config.AuthenticationStore
    ///
    /// ## Parameters:
    ///
    /// ### force
    /// If <code>True</code>, any existing permissions on managed entities for
    /// Active Directory users will be deleted. If <code>False</code> and such
    /// permissions exist, the operation will fail.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: if the host is not in a domain or there are active
    /// permissions for Active Directory users.
    /// 
    /// ***NonADUserRequired***: only non Active Directory users can initiate
    /// the leave domain operation.
    /// 
    /// ***AuthMinimumAdminPermission***: if this change would leave the system with
    /// no Administrator permission on the root node.
    /// 
    /// ***ActiveDirectoryFault***: for any problem that is not handled with a specific fault.
    /// 
    /// ***TaskInProgress***: if the ActiveDirectoryAuthentication object is busy.
    #[inline]
    pub fn leave_current_domain_task(&self, force: bool) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::host_active_directory_authentication::LeaveCurrentDomainRequestType {force, };
        let bytes = self.client.invoke("", "HostActiveDirectoryAuthentication", &self.mo_id, "LeaveCurrentDomain_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Deprecated as of vSphere API 8.0U3, and there is no replacement for it.
    /// 
    /// Lists installed trust anchor certificates for smart card authentication.
    /// 
    /// ***Required privileges:*** Host.Config.AuthenticationStore
    ///
    /// ## Returns:
    ///
    /// SSL certificates of trusted CAs in PEM format.
    ///
    /// ## Errors:
    ///
    /// ***HostConfigFault***: if the host configuration prevents the
    /// certificates from being listed.
    #[inline]
    pub fn list_smart_card_trust_anchors(&self) -> Result<Option<Vec<String>>> {
        let bytes_opt = self.client.invoke_optional("", "HostActiveDirectoryAuthentication", &self.mo_id, "ListSmartCardTrustAnchors", None)?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Deprecated please remove by fingerprint/digest instead.
    /// 
    /// Remove a smart card trust anchor certificate from the system.
    /// 
    /// ***Required privileges:*** Host.Config.AuthenticationStore
    ///
    /// ## Parameters:
    ///
    /// ### issuer
    /// Certificate issuer
    ///
    /// ### serial
    /// Certificate serial number (decimal integer)
    ///
    /// ## Errors:
    ///
    /// ***HostConfigFault***: if the host configuration prevents the
    /// certificate from being removed.
    #[inline]
    pub fn remove_smart_card_trust_anchor(&self, issuer: &str, serial: &str) -> Result<()> {
        let input = crate::mo::host_active_directory_authentication::RemoveSmartCardTrustAnchorRequestType {issuer, serial, };
        self.client.invoke_void("", "HostActiveDirectoryAuthentication", &self.mo_id, "RemoveSmartCardTrustAnchor", Some(&input))
    }
    /// Deprecated as of vSphere API 8.0U3, and there is no replacement for it.
    /// 
    /// Remove a smart card trust anchor certificate from the system by
    /// fingerprint.
    /// 
    /// ***Required privileges:*** Host.Config.AuthenticationStore
    ///
    /// ## Parameters:
    ///
    /// ### fingerprint
    /// Certificate fingerprint
    ///
    /// ### digest
    /// Digest function used to compute fingerprint. One of
    /// *HostActiveDirectoryAuthenticationCertificateDigest_enum*.
    ///
    /// ## Errors:
    ///
    /// ***HostConfigFault***: if the host configuration prevents the
    /// certificate from being removed.
    #[inline]
    pub fn remove_smart_card_trust_anchor_by_fingerprint(&self, fingerprint: &str, digest: &str) -> Result<()> {
        let input = crate::mo::host_active_directory_authentication::RemoveSmartCardTrustAnchorByFingerprintRequestType {fingerprint, digest, };
        self.client.invoke_void("", "HostActiveDirectoryAuthentication", &self.mo_id, "RemoveSmartCardTrustAnchorByFingerprint", Some(&input))
    }
    /// Remove a smart card trust anchor certificate from the system
    /// 
    /// ***Since:*** vSphere API Release 9.0.0.0
    /// 
    /// ***Required privileges:*** Host.Config.AuthenticationStore
    ///
    /// ## Parameters:
    ///
    /// ### certificate
    /// PEM encoded certificate to remove
    ///
    /// ## Errors:
    ///
    /// ***HostConfigFault***: if the host configuration prevents the
    /// certificate from being removed.
    #[inline]
    pub fn remove_smart_card_trust_anchor_certificate(&self, certificate: &str) -> Result<()> {
        let input = crate::mo::host_active_directory_authentication::RemoveSmartCardTrustAnchorCertificateRequestType {certificate, };
        self.client.invoke_void("", "HostActiveDirectoryAuthentication", &self.mo_id, "RemoveSmartCardTrustAnchorCertificate", Some(&input))
    }
    /// Deprecated as of vSphere API 8.0U3, and there is no replacement for it.
    /// 
    /// Replace the trust anchor certificates for smart card authentication.
    /// 
    /// ***Required privileges:*** Host.Config.AuthenticationStore
    ///
    /// ## Parameters:
    ///
    /// ### certs
    /// List of trusted CA certificates in PEM format. If empty
    /// then all existing trust anchors are removed.
    #[inline]
    pub fn replace_smart_card_trust_anchors(&self, certs: Option<&[String]>) -> Result<()> {
        let input = crate::mo::host_active_directory_authentication::ReplaceSmartCardTrustAnchorsRequestType {certs, };
        self.client.invoke_void("", "HostActiveDirectoryAuthentication", &self.mo_id, "ReplaceSmartCardTrustAnchors", Some(&input))
    }
    /// Information about the authentication store.
    #[inline]
    pub fn info(&self) -> Result<Box<dyn crate::types::traits::HostAuthenticationStoreInfoTrait>> {
        let pv_opt = self.client.fetch_property_raw("", "HostActiveDirectoryAuthentication", &self.mo_id, "info")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property info was empty".to_string()))?;
        let result: Box<dyn crate::types::traits::HostAuthenticationStoreInfoTrait> = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
}
