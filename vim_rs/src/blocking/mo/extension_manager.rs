use crate::blocking::Client;
use crate::core::client::Result;
/// This managed object type provides directory and basic management
/// services for all registered extensions.
/// 
/// Clients use the ExtensionManager, available in
/// *ServiceInstance*,
/// to access extension objects.
/// 
/// While several authentication methods are available for extension
/// servers to use (see *SessionManager*), only one
/// authentication method is valid for an extension at any given
/// time.
#[derive(Clone)]
pub struct ExtensionManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl ExtensionManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Returns extension with the given key, if any.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### extension_key
    /// Key to search for.
    ///
    /// ## Returns:
    ///
    /// Extension that matches given key, if any.
    #[inline]
    pub fn find_extension(&self, extension_key: &str) -> Result<Option<crate::types::structs::Extension>> {
        let input = crate::mo::extension_manager::FindExtensionRequestType {extension_key, };
        let bytes_opt = self.client.invoke_optional("", "ExtensionManager", &self.mo_id, "FindExtension", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Deprecated as of VI 4.0, use trusted certificates and
    /// *SessionManager.LoginExtensionBySubjectName* or
    /// *ExtensionManager.SetExtensionCertificate* and
    /// *SessionManager.LoginExtensionByCertificate*.
    /// 
    /// Returns VirtualCenter Server public key.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Returns:
    ///
    /// Public key of VirtualCenter Server, encoded
    /// in PEM (privacy-enhanced mail) format.
    #[inline]
    pub fn get_public_key(&self) -> Result<String> {
        let bytes = self.client.invoke("", "ExtensionManager", &self.mo_id, "GetPublicKey", None)?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Query statistics about IP allocation usage, either system wide or for
    /// specified extensions.
    /// 
    /// Refer to *IpPoolManager* for details.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### extension_keys
    /// List of extensions whose IP allocation is being queried.
    /// If no extension keys are specified then allocation data
    /// for all registered extensions are returned.
    ///
    /// ## Returns:
    ///
    /// List of IP allocation usage.
    #[inline]
    pub fn query_extension_ip_allocation_usage(&self, extension_keys: Option<&[String]>) -> Result<Option<Vec<crate::types::structs::ExtensionManagerIpAllocationUsage>>> {
        let input = crate::mo::extension_manager::QueryExtensionIpAllocationUsageRequestType {extension_keys, };
        let bytes_opt = self.client.invoke_optional("", "ExtensionManager", &self.mo_id, "QueryExtensionIpAllocationUsage", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Find entities managed by an extension.
    /// 
    /// These can be either virtual machines
    /// or vApps.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### extension_key
    /// Key of the extension to find managed entities for.
    ///
    /// ## Returns:
    ///
    /// List of entities managed by the extension.
    /// 
    /// Refers instances of *ManagedEntity*.
    #[inline]
    pub fn query_managed_by(&self, extension_key: &str) -> Result<Option<Vec<crate::types::structs::ManagedObjectReference>>> {
        let input = crate::mo::extension_manager::QueryManagedByRequestType {extension_key, };
        let bytes_opt = self.client.invoke_optional("", "ExtensionManager", &self.mo_id, "QueryManagedBy", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Registers extension.
    /// 
    /// ***Required privileges:*** Extension.Register
    ///
    /// ## Parameters:
    ///
    /// ### extension
    /// Extension description to register.
    #[inline]
    pub fn register_extension(&self, extension: &crate::types::structs::Extension) -> Result<()> {
        let input = crate::mo::extension_manager::RegisterExtensionRequestType {extension, };
        self.client.invoke_void("", "ExtensionManager", &self.mo_id, "RegisterExtension", Some(&input))
    }
    /// Update the stored authentication certificate for a specified extension.
    /// 
    /// Updates the registration of the specified extension with the
    /// thumbprint of the X.509 client certificate provided over SSL handshake,
    /// or by the &quot;certificatePem&quot;argument. The thumbprint
    /// will be used to authenticate the extension during invocations of
    /// *SessionManager.LoginExtensionByCertificate*.
    /// 
    /// NOTE: No verification is performed on the received certificate, such as
    /// expiry or revocation.
    /// 
    /// This method will unset any public key or subject name
    /// associated with the extension.
    /// 
    /// To clear (unset) the certificate and thumbprint stored for the
    /// extension, pass the reserved string &quot;UNSET&quot;
    /// (case-insensitive) as the &quot;certificatePem&quot; argument.
    /// 
    /// ***Required privileges:*** Extension.Update
    ///
    /// ## Parameters:
    ///
    /// ### extension_key
    /// Key of extension to update.
    ///
    /// ### certificate_pem
    /// PEM encoded certificate. If not specified, the
    /// certificate passed over SSL handshake is used.
    /// If set to the reserved string
    /// &quot;UNSET&quot; (case-insensitive), the
    /// stored certificate and thumbprint are cleared.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if the certificate described by
    /// &quot;certificatePem&quot; is not in PEM
    /// format, or could not be decoded to an X.509 certificate.
    /// 
    /// ***NoClientCertificate***: if certificatePem is not specified, and
    /// no certificate was passed over SSL handshake.
    /// 
    /// ***NotFound***: if an extension specified by &quot;extensionKey&quot;
    /// is not registered.
    #[inline]
    pub fn set_extension_certificate(&self, extension_key: &str, certificate_pem: Option<&str>) -> Result<()> {
        let input = crate::mo::extension_manager::SetExtensionCertificateRequestType {extension_key, certificate_pem, };
        self.client.invoke_void("", "ExtensionManager", &self.mo_id, "SetExtensionCertificate", Some(&input))
    }
    /// Deprecated as of VI 4.0, use trusted certificates and
    /// *SessionManager.LoginExtensionBySubjectName* or
    /// *ExtensionManager.SetExtensionCertificate* and
    /// *SessionManager.LoginExtensionByCertificate*.
    /// 
    /// Sets extension's public key.
    /// 
    /// This method will unset any subject name or
    /// certificate associated with the extension.
    /// 
    /// ***Required privileges:*** Extension.Update
    ///
    /// ## Parameters:
    ///
    /// ### extension_key
    /// Key of extension to update.
    ///
    /// ### public_key
    /// Public key of extension, encoded
    /// in PEM (privacy-enhanced mail) format.
    #[inline]
    pub fn set_public_key(&self, extension_key: &str, public_key: &str) -> Result<()> {
        let input = crate::mo::extension_manager::SetPublicKeyRequestType {extension_key, public_key, };
        self.client.invoke_void("", "ExtensionManager", &self.mo_id, "SetPublicKey", Some(&input))
    }
    /// Update the stored authentication service account for the specified extension.
    /// 
    /// Updates the registration of the specified extension with the
    /// service account passed in the &quot;serviceAccount&quot;parameter.
    /// The service account will be used to authenticate the extension
    /// by invoking vCenter Server Login APIs and the user session can be
    /// used to update an Extension's data.
    /// 
    /// This method will unset the previous service account name
    /// associated with the extension.
    /// 
    /// The account name must be passed in with same case as the created
    /// account name.
    /// The account name must be suffixed with the vCenter machine id.
    /// The account name passed in must be qualified by the SSO domain
    /// for the vCenter server using the same format as userName for
    /// *SessionManager.Login*
    /// 
    /// NOTE: Account lifetime is managed by the extension owning the account.
    /// 
    /// ***Since:*** vSphere API Release 8.0.2.0
    /// 
    /// ***Required privileges:*** Extension.Update
    ///
    /// ## Parameters:
    ///
    /// ### extension_key
    /// Key of extension to update.
    ///
    /// ### service_account
    /// account name qualified with SSO domain.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: if the account name described by
    /// &quot;serviceAccount&quot; is not present.
    /// 
    /// ***NotFound***: if an extension specified by &quot;extensionKey&quot;
    /// is not registered or the service account is not found.
    #[inline]
    pub fn set_service_account(&self, extension_key: &str, service_account: &str) -> Result<()> {
        let input = crate::mo::extension_manager::SetServiceAccountRequestType {extension_key, service_account, };
        self.client.invoke_void("", "ExtensionManager", &self.mo_id, "SetServiceAccount", Some(&input))
    }
    /// Unregisters the specified extension if it exists.
    /// 
    /// ***Required privileges:*** Extension.Unregister
    ///
    /// ## Parameters:
    ///
    /// ### extension_key
    /// Unique name of extension to unregister.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified extension
    /// is not registered.
    #[inline]
    pub fn unregister_extension(&self, extension_key: &str) -> Result<()> {
        let input = crate::mo::extension_manager::UnregisterExtensionRequestType {extension_key, };
        self.client.invoke_void("", "ExtensionManager", &self.mo_id, "UnregisterExtension", Some(&input))
    }
    /// If the key specified in the extension exists,
    /// the existing record is updated.
    /// 
    /// If the &quot;subjectName&quot; property of the Extension
    /// object has a value, and it is different from the existing
    /// value, this method will unset any public key or
    /// certificate associated with the extension.
    /// 
    /// ***Required privileges:*** Extension.Update
    ///
    /// ## Parameters:
    ///
    /// ### extension
    /// Updated extension description.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: if the specified extension key is not registered.
    /// 
    /// ***InvalidArgument***: if the Extension description is incomplete or invalid, or
    /// if the extension is an OVF extension and its section types overlap with other
    /// registered OVF extensions.
    #[inline]
    pub fn update_extension(&self, extension: &crate::types::structs::Extension) -> Result<()> {
        let input = crate::mo::extension_manager::UpdateExtensionRequestType {extension, };
        self.client.invoke_void("", "ExtensionManager", &self.mo_id, "UpdateExtension", Some(&input))
    }
    /// The list of currently registered extensions.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn extension_list(&self) -> Result<Option<Vec<crate::types::structs::Extension>>> {
        let pv_opt = self.client.fetch_property_raw("", "ExtensionManager", &self.mo_id, "extensionList")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
