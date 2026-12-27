use crate::blocking::Client;
use crate::core::client::Result;
/// Singleton Managed Object used to manage cryptographic keys.
#[derive(Clone)]
pub struct CryptoManagerKmip {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl CryptoManagerKmip {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Check whether an active KMS exists in cluster.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// \[in\] KMIP cluster.
    /// Will use default cluster if omitted.
    ///
    /// ## Returns:
    ///
    /// true if active KMS exists in cluster, false otherwise.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: in case the cluster is not found.
    #[inline]
    pub fn is_kms_cluster_active(&self, cluster: Option<&crate::types::structs::KeyProviderId>) -> Result<bool> {
        let input = crate::mo::crypto_manager_kmip::IsKmsClusterActiveRequestType {cluster, };
        let bytes = self.client.invoke("", "CryptoManagerKmip", &self.mo_id, "IsKmsClusterActive", Some(&input))?;
        let result: bool = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Add an existing key.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeys
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// \[in\] The cryptographic key to add.
    ///
    /// ## Errors:
    ///
    /// ***AlreadyExists***: in case the key is already in the key cache
    /// 
    /// ***InvalidState***: in case the host is not Crypto Safe
    /// 
    /// ***InvalidArgument***: in case the keyID is duplicated or key properties
    /// are incorrect.
    #[inline]
    pub fn add_key(&self, key: &crate::types::structs::CryptoKeyPlain) -> Result<()> {
        let input = crate::mo::crypto_manager_kmip::AddKeyRequestType {key, };
        self.client.invoke_void("", "CryptoManagerKmip", &self.mo_id, "AddKey", Some(&input))
    }
    /// Add multiple existing keys.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeys
    ///
    /// ## Parameters:
    ///
    /// ### keys
    /// \[in\] List of cryptographic keys to add.
    ///
    /// ## Returns:
    ///
    /// the result for each key operation.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: in case the host is not Crypto Safe
    #[inline]
    pub fn add_keys(&self, keys: Option<&[crate::types::structs::CryptoKeyPlain]>) -> Result<Option<Vec<crate::types::structs::CryptoKeyResult>>> {
        let input = crate::mo::crypto_manager_kmip::AddKeysRequestType {keys, };
        let bytes_opt = self.client.invoke_optional("", "CryptoManagerKmip", &self.mo_id, "AddKeys", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Generate a certificate signing request with its private key.
    /// 
    /// This generates a CSR request as well as its private key. The private key
    /// will not be returned to caller for security protection. If this method
    /// is called again, the CSR and private key generated in the new invocation
    /// will overwrite the old ones.
    /// After the CSR is signed by KMS into a certificate, it should be updated
    /// by calling *CryptoManagerKmip.UpdateKmsSignedCsrClientCert*. The generated CSR
    /// can be later retrieved by calling *CryptoManagerKmip.RetrieveClientCsr*.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// \[in\] KMIP cluster.
    ///
    /// ### request
    /// \[in\] Certificate sign request.
    /// 
    /// ***Since:*** vSphere API Release 8.0.1.0
    ///
    /// ## Returns:
    ///
    /// A newly generated CSR.
    #[inline]
    pub fn generate_client_csr(&self, cluster: &crate::types::structs::KeyProviderId, request: Option<&crate::types::structs::CryptoManagerKmipCertSignRequest>) -> Result<String> {
        let input = crate::mo::crypto_manager_kmip::GenerateClientCsrRequestType {cluster, request, };
        let bytes = self.client.invoke("", "CryptoManagerKmip", &self.mo_id, "GenerateClientCsr", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Generate new encryption key.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeys
    ///
    /// ## Parameters:
    ///
    /// ### key_provider
    /// \[in\] Which provider will generate the key.
    /// If omitted, will use the default key provider.
    ///
    /// ### spec
    /// \[in\] The spec that contains custom attributes key/value pairs.
    /// 
    /// ***Since:*** vSphere API Release 8.0.1.0
    ///
    /// ### key_spec
    /// \[in\] The keySpec that contains key generation options.
    /// If unset, key will be generated with default settings
    /// of the key provider.
    /// 
    /// ***Since:*** vSphere API Release 9.0.0.0
    ///
    /// ## Returns:
    ///
    /// the generated key.
    #[inline]
    pub fn generate_key(&self, key_provider: Option<&crate::types::structs::KeyProviderId>, spec: Option<&crate::types::structs::CryptoManagerKmipCustomAttributeSpec>, key_spec: Option<&crate::types::structs::CryptoManagerKmipGenerateKeySpec>) -> Result<crate::types::structs::CryptoKeyResult> {
        let input = crate::mo::crypto_manager_kmip::GenerateKeyRequestType {key_provider, spec, key_spec, };
        let bytes = self.client.invoke("", "CryptoManagerKmip", &self.mo_id, "GenerateKey", Some(&input))?;
        let result: crate::types::structs::CryptoKeyResult = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Generate a self-signed client certificate with its private key.
    /// 
    /// This generates a self signed certificate as well as its private key.
    /// The private key will not be returned to caller for security protection.
    /// If this method is called again, the certificate and private key
    /// generated in the new invocation will overwrite the old ones.
    /// The generated certificate will not replace current working certificate
    /// until *CryptoManagerKmip.UpdateSelfSignedClientCert* is called. The generated self
    /// signed certificate can be later retrieved by calling
    /// *CryptoManagerKmip.RetrieveSelfSignedClientCert*.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// \[in\] KMIP cluster.
    ///
    /// ### request
    /// \[in\] Certificate sign request.
    /// 
    /// ***Since:*** vSphere API Release 8.0.1.0
    ///
    /// ## Returns:
    ///
    /// A new self-signed client certificate.
    #[inline]
    pub fn generate_self_signed_client_cert(&self, cluster: &crate::types::structs::KeyProviderId, request: Option<&crate::types::structs::CryptoManagerKmipCertSignRequest>) -> Result<String> {
        let input = crate::mo::crypto_manager_kmip::GenerateSelfSignedClientCertRequestType {cluster, request, };
        let bytes = self.client.invoke("", "CryptoManagerKmip", &self.mo_id, "GenerateSelfSignedClientCert", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Get the default KMS cluster of the specified managed entity.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### entity
    /// \[in\] The entity where the default KMS cluster to get.
    /// If omitted, then return global default KMS cluster.
    /// 
    /// Refers instance of *ManagedEntity*.
    ///
    /// ### defaults_to_parent
    /// \[in\] (Optional, default = false) If set to true,
    /// then get the default kms cluster follow the
    /// entity hierarchy. That means if the entity has
    /// no default kms cluster, then try to get from
    /// its parent.
    ///
    /// ## Returns:
    ///
    /// The default kms cluster of the entity, if any.
    #[inline]
    pub fn get_default_kms_cluster(&self, entity: Option<&crate::types::structs::ManagedObjectReference>, defaults_to_parent: Option<bool>) -> Result<Option<crate::types::structs::KeyProviderId>> {
        let input = crate::mo::crypto_manager_kmip::GetDefaultKmsClusterRequestType {entity, defaults_to_parent, };
        let bytes_opt = self.client.invoke_optional("", "CryptoManagerKmip", &self.mo_id, "GetDefaultKmsCluster", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// List keys.
    /// 
    /// \* When executed against the host, lists all the keys
    /// added to the host's key cache by *CryptoManager.AddKey*/*CryptoManager.AddKeys*.
    /// \* When executed against the VC, lists all the keys used by
    /// the correctly registered VMs, and the host key.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeys
    ///
    /// ## Parameters:
    ///
    /// ### limit
    /// \[in\] maximum keys to return.
    ///
    /// ## Returns:
    ///
    /// List of known keys.
    #[inline]
    pub fn list_keys(&self, limit: Option<i32>) -> Result<Option<Vec<crate::types::structs::CryptoKeyId>>> {
        let input = crate::mo::crypto_manager_kmip::ListKeysRequestType {limit, };
        let bytes_opt = self.client.invoke_optional("", "CryptoManagerKmip", &self.mo_id, "ListKeys", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// List the registered KMIP servers.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### limit
    /// \[in\] maximum clusters to return.
    ///
    /// ## Returns:
    ///
    /// List of known KMIP servers grouped in clusters.
    #[inline]
    pub fn list_kmip_servers(&self, limit: Option<i32>) -> Result<Option<Vec<crate::types::structs::KmipClusterInfo>>> {
        let input = crate::mo::crypto_manager_kmip::ListKmipServersRequestType {limit, };
        let bytes_opt = self.client.invoke_optional("", "CryptoManagerKmip", &self.mo_id, "ListKmipServers", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// List the KMS clusters information.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### include_kms_servers
    /// \[in\] Whether to list KMS servers information
    /// in the cluster.
    /// By default will not include the KMS servers
    /// information.
    ///
    /// ### management_type_filter
    /// \[in\] The KMS cluster management type filter.
    /// Bit map values:
    /// 0x01 - Return VC managed Key Providers
    /// registered in the CryptoManager.
    /// 0x02 - Return Trusted Key Providers
    /// registered in the CryptoManager.
    /// 0x04 - Return Trusted Key Providers which are
    /// not registered with the CryptoManager.
    /// 0x08 - Return Native Key Providers.
    /// others - reserved, will be ignored
    /// If omitted or -1, then all kinds of Key Providers
    /// will be returned.
    ///
    /// ### status_filter
    /// \[in\] The Key Provider status filter.
    /// Bit map values:
    /// 0x01 - Return active Key Providers.
    /// 0x02 - Return inactive Key Providers.
    /// others - reserved, will be ignored
    /// If omitted or -1, then all status of Key Providers
    /// will be returned.
    ///
    /// ## Returns:
    ///
    /// List of Key Providers.
    #[inline]
    pub fn list_kms_clusters(&self, include_kms_servers: Option<bool>, management_type_filter: Option<i32>, status_filter: Option<i32>) -> Result<Option<Vec<crate::types::structs::KmipClusterInfo>>> {
        let input = crate::mo::crypto_manager_kmip::ListKmsClustersRequestType {include_kms_servers, management_type_filter, status_filter, };
        let bytes_opt = self.client.invoke_optional("", "CryptoManagerKmip", &self.mo_id, "ListKmsClusters", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Set the default KMIP cluster.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### cluster_id
    /// \[in\] KMIP cluster ID to become default.
    #[inline]
    pub fn mark_default(&self, cluster_id: &crate::types::structs::KeyProviderId) -> Result<()> {
        let input = crate::mo::crypto_manager_kmip::MarkDefaultRequestType {cluster_id, };
        self.client.invoke_void("", "CryptoManagerKmip", &self.mo_id, "MarkDefault", Some(&input))
    }
    /// Check CryptoKey status, such as if VC can access the key, if the key is
    /// used by some VMs or as host key.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeys
    ///
    /// ## Parameters:
    ///
    /// ### key_ids
    /// \[in\] The Crypto Key Ids to query.
    ///
    /// ### check_key_bit_map
    /// \[in\] The key state to check. Supported value:
    /// 0x01. check if key data is available to VC.
    /// 0x02. check the VMs which use that key.
    /// 0x04. check the hosts using this key as host key.
    /// 0x08. Check 3rd party program which use that key.
    /// Other bits - reserved and will be ignored.
    ///
    /// ## Returns:
    ///
    /// The structure combined with key status. If bit in parameter
    /// is not set when invoke, the returned data in related
    /// CryptoKeyStatus will be unknown.
    #[inline]
    pub fn query_crypto_key_status(&self, key_ids: Option<&[crate::types::structs::CryptoKeyId]>, check_key_bit_map: i32) -> Result<Option<Vec<crate::types::structs::CryptoManagerKmipCryptoKeyStatus>>> {
        let input = crate::mo::crypto_manager_kmip::QueryCryptoKeyStatusRequestType {key_ids, check_key_bit_map, };
        let bytes_opt = self.client.invoke_optional("", "CryptoManagerKmip", &self.mo_id, "QueryCryptoKeyStatus", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Register a KMIP server.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### server
    /// \[in\] KMIP server connection information.
    /// When register a new KMIP server to the key provider,
    /// the *KmipServerSpec.defaultKeyType* and
    /// *KmipServerSpecWrappingKeyIdKeySpec* must match
    /// existing servers.
    #[inline]
    pub fn register_kmip_server(&self, server: &crate::types::structs::KmipServerSpec) -> Result<()> {
        let input = crate::mo::crypto_manager_kmip::RegisterKmipServerRequestType {server, };
        self.client.invoke_void("", "CryptoManagerKmip", &self.mo_id, "RegisterKmipServer", Some(&input))
    }
    /// Register the specified KMS cluster to the CryptoManager.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### cluster_id
    /// \[in\] KMS cluster ID to register.
    ///
    /// ### management_type
    /// \[in\] Key provider management type
    /// See *KmipClusterInfoKmsManagementType_enum*
    /// for valid values.
    /// By default trustAuthority.
    #[inline]
    pub fn register_kms_cluster(&self, cluster_id: &crate::types::structs::KeyProviderId, management_type: Option<&str>) -> Result<()> {
        let input = crate::mo::crypto_manager_kmip::RegisterKmsClusterRequestType {cluster_id, management_type, };
        self.client.invoke_void("", "CryptoManagerKmip", &self.mo_id, "RegisterKmsCluster", Some(&input))
    }
    /// Remove a key (only the UUID is needed to remove).
    /// 
    /// If "force" is set, removal will happen even if the key is in use.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeys
    ///
    /// ## Parameters:
    ///
    /// ### key
    /// \[in\] The key to remove.
    ///
    /// ### force
    /// \[in\] Remove the key even if in use or not existent.
    ///
    /// ## Errors:
    ///
    /// ***InvalidArgument***: in case the keyID is not found
    /// and "force" is false.
    /// 
    /// ***ResourceInUse***: if the key is used to encrypt any object
    /// and "force" is false.
    #[inline]
    pub fn remove_key(&self, key: &crate::types::structs::CryptoKeyId, force: bool) -> Result<()> {
        let input = crate::mo::crypto_manager_kmip::RemoveKeyRequestType {key, force, };
        self.client.invoke_void("", "CryptoManagerKmip", &self.mo_id, "RemoveKey", Some(&input))
    }
    /// Remove multiple keys (only the UUID is needed to remove).
    /// 
    /// If "force" is set, removal will happen even if they are in use.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeys
    ///
    /// ## Parameters:
    ///
    /// ### keys
    /// \[in\] List of keys to remove.
    ///
    /// ### force
    /// \[in\] Remove the key even if in use. Always successful.
    #[inline]
    pub fn remove_keys(&self, keys: Option<&[crate::types::structs::CryptoKeyId]>, force: bool) -> Result<Option<Vec<crate::types::structs::CryptoKeyResult>>> {
        let input = crate::mo::crypto_manager_kmip::RemoveKeysRequestType {keys, force, };
        let bytes_opt = self.client.invoke_optional("", "CryptoManagerKmip", &self.mo_id, "RemoveKeys", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Remove a KMIP server, even if in use.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### cluster_id
    /// \[in\] KMIP cluster ID.
    ///
    /// ### server_name
    /// \[in\] KMIP server name.
    #[inline]
    pub fn remove_kmip_server(&self, cluster_id: &crate::types::structs::KeyProviderId, server_name: &str) -> Result<()> {
        let input = crate::mo::crypto_manager_kmip::RemoveKmipServerRequestType {cluster_id, server_name, };
        self.client.invoke_void("", "CryptoManagerKmip", &self.mo_id, "RemoveKmipServer", Some(&input))
    }
    /// Get the client certificate of the KMIP cluster.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// \[in\] KMIP cluster.
    ///
    /// ## Returns:
    ///
    /// The client certificate.
    #[inline]
    pub fn retrieve_client_cert(&self, cluster: &crate::types::structs::KeyProviderId) -> Result<String> {
        let input = crate::mo::crypto_manager_kmip::RetrieveClientCertRequestType {cluster, };
        let bytes = self.client.invoke("", "CryptoManagerKmip", &self.mo_id, "RetrieveClientCert", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Get the generated client certificate signing request.
    /// 
    /// If *CryptoManagerKmip.GenerateClientCsr* is called previously, this will return
    /// the generated certificate signing request; otherwise return empty string.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// \[in\] KMIP cluster.
    ///
    /// ## Returns:
    ///
    /// The CSR generated previously, if any.
    #[inline]
    pub fn retrieve_client_csr(&self, cluster: &crate::types::structs::KeyProviderId) -> Result<String> {
        let input = crate::mo::crypto_manager_kmip::RetrieveClientCsrRequestType {cluster, };
        let bytes = self.client.invoke("", "CryptoManagerKmip", &self.mo_id, "RetrieveClientCsr", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Get the server certificate.
    /// 
    /// In the case of error, an empty
    /// certificate string is returned.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### key_provider
    /// \[in\] KMIP cluster in which the server is placed
    /// or will be created.
    ///
    /// ### server
    /// \[in\] KMIP server.
    ///
    /// ## Returns:
    ///
    /// Information about the server certificate.
    #[inline]
    pub fn retrieve_kmip_server_cert(&self, key_provider: &crate::types::structs::KeyProviderId, server: &crate::types::structs::KmipServerInfo) -> Result<crate::types::structs::CryptoManagerKmipServerCertInfo> {
        let input = crate::mo::crypto_manager_kmip::RetrieveKmipServerCertRequestType {key_provider, server, };
        let bytes = self.client.invoke("", "CryptoManagerKmip", &self.mo_id, "RetrieveKmipServerCert", Some(&input))?;
        let result: crate::types::structs::CryptoManagerKmipServerCertInfo = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Get the status of the KMIP servers.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### clusters
    /// \[in\] KMIP clusters and their servers.
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    #[inline]
    pub fn retrieve_kmip_servers_status_task(&self, clusters: Option<&[crate::types::structs::KmipClusterInfo]>) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::crypto_manager_kmip::RetrieveKmipServersStatusRequestType {clusters, };
        let bytes = self.client.invoke("", "CryptoManagerKmip", &self.mo_id, "RetrieveKmipServersStatus_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Get the generated self signed client certificate.
    /// 
    /// If *CryptoManagerKmip.GenerateSelfSignedClientCert* is called previously, this
    /// will return the generated certificate; otherwise return empty string.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// \[in\] KMIP cluster.
    ///
    /// ## Returns:
    ///
    /// The self signed certificate generated previously, if any.
    #[inline]
    pub fn retrieve_self_signed_client_cert(&self, cluster: &crate::types::structs::KeyProviderId) -> Result<String> {
        let input = crate::mo::crypto_manager_kmip::RetrieveSelfSignedClientCertRequestType {cluster, };
        let bytes = self.client.invoke("", "CryptoManagerKmip", &self.mo_id, "RetrieveSelfSignedClientCert", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Set the default KMS cluster for the specified managed entity.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### entity
    /// \[in\] The managed entity where the default KMS cluster to be
    /// set. Currently the valid managed entity could be
    /// cluster or host folder.
    /// If omitted, then will set global default KMS cluster.
    /// 
    /// Refers instance of *ManagedEntity*.
    ///
    /// ### cluster_id
    /// \[in\] KMS cluster ID to become default.
    /// If omitted, then will clear the default KMS cluster
    /// setting.
    #[inline]
    pub fn set_default_kms_cluster(&self, entity: Option<&crate::types::structs::ManagedObjectReference>, cluster_id: Option<&crate::types::structs::KeyProviderId>) -> Result<()> {
        let input = crate::mo::crypto_manager_kmip::SetDefaultKmsClusterRequestType {entity, cluster_id, };
        self.client.invoke_void("", "CryptoManagerKmip", &self.mo_id, "SetDefaultKmsCluster", Some(&input))
    }
    /// Set crypto key's custom attributes.
    /// 
    /// ***Since:*** vSphere API Release 8.0.1.0
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeys
    ///
    /// ## Parameters:
    ///
    /// ### key_id
    /// \[in\] The crypto Key Id.
    ///
    /// ### spec
    /// \[in\] The spec that contains custom attributes key/value pairs.
    ///
    /// ## Returns:
    ///
    /// The structure combined with status and fail reason.
    #[inline]
    pub fn set_key_custom_attributes(&self, key_id: &crate::types::structs::CryptoKeyId, spec: &crate::types::structs::CryptoManagerKmipCustomAttributeSpec) -> Result<crate::types::structs::CryptoKeyResult> {
        let input = crate::mo::crypto_manager_kmip::SetKeyCustomAttributesRequestType {key_id, spec, };
        let bytes = self.client.invoke("", "CryptoManagerKmip", &self.mo_id, "SetKeyCustomAttributes", Some(&input))?;
        let result: crate::types::structs::CryptoKeyResult = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Unregister the specified KMS cluster from the CryptoManager.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### cluster_id
    /// \[in\] KMS cluster ID to unregister.
    #[inline]
    pub fn unregister_kms_cluster(&self, cluster_id: &crate::types::structs::KeyProviderId) -> Result<()> {
        let input = crate::mo::crypto_manager_kmip::UnregisterKmsClusterRequestType {cluster_id, };
        self.client.invoke_void("", "CryptoManagerKmip", &self.mo_id, "UnregisterKmsCluster", Some(&input))
    }
    /// Update a KMIP server.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### server
    /// \[in\] KMIP server connection information.
    /// When update a KMIP server settings, changes to
    /// *KmipServerSpec.defaultKeyType* and
    /// *KmipServerSpecWrappingKeyIdKeySpec*
    /// will apply to all servers.
    #[inline]
    pub fn update_kmip_server(&self, server: &crate::types::structs::KmipServerSpec) -> Result<()> {
        let input = crate::mo::crypto_manager_kmip::UpdateKmipServerRequestType {server, };
        self.client.invoke_void("", "CryptoManagerKmip", &self.mo_id, "UpdateKmipServer", Some(&input))
    }
    /// Set KMS server signed certificate as KMIP client certificate for the KMS
    /// cluster.
    /// 
    /// This method should be called to update the certificate signed by KMS
    /// server from a CSR that is generated by calling *CryptoManagerKmip.GenerateClientCsr*.
    /// If *CryptoManagerKmip.GenerateClientCsr* is called more than once, the CSR that is
    /// generated last time should be used; otherwise the certificate will be
    /// rejected because the private key from last time won't match the public
    /// key in the certificate.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// \[in\] KMIP cluster.
    ///
    /// ### certificate
    /// \[in\] Client certificate.
    #[inline]
    pub fn update_kms_signed_csr_client_cert(&self, cluster: &crate::types::structs::KeyProviderId, certificate: &str) -> Result<()> {
        let input = crate::mo::crypto_manager_kmip::UpdateKmsSignedCsrClientCertRequestType {cluster, certificate, };
        self.client.invoke_void("", "CryptoManagerKmip", &self.mo_id, "UpdateKmsSignedCsrClientCert", Some(&input))
    }
    /// Set a self-signed certificate as KMIP client certificate for the KMS
    /// cluster.
    /// 
    /// This method should be called to update the certificate which is generated
    /// by calling *CryptoManagerKmip.GenerateSelfSignedClientCert*. If
    /// *CryptoManagerKmip.GenerateSelfSignedClientCert* is called more than once, the self
    /// signed certificate that is generated last time should be used; otherwise
    /// the certificate will be rejected because the private key from last time
    /// won't match the public key in the certificate.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// \[in\] KMIP cluster.
    ///
    /// ### certificate
    /// \[in\] Client certificate.
    #[inline]
    pub fn update_self_signed_client_cert(&self, cluster: &crate::types::structs::KeyProviderId, certificate: &str) -> Result<()> {
        let input = crate::mo::crypto_manager_kmip::UpdateSelfSignedClientCertRequestType {cluster, certificate, };
        self.client.invoke_void("", "CryptoManagerKmip", &self.mo_id, "UpdateSelfSignedClientCert", Some(&input))
    }
    /// Set a client certificate with private key for the KMIP cluster.
    /// 
    /// The certificate and private key can be assigned by a KMS server and the
    /// certificate might be already trusted by the KMS server.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// \[in\] KMIP cluster.
    ///
    /// ### certificate
    /// \[in\] Client certificate.
    ///
    /// ### private_key
    /// \[in\] Private key.
    #[inline]
    pub fn upload_client_cert(&self, cluster: &crate::types::structs::KeyProviderId, certificate: &str, private_key: &str) -> Result<()> {
        let input = crate::mo::crypto_manager_kmip::UploadClientCertRequestType {cluster, certificate, private_key, };
        self.client.invoke_void("", "CryptoManagerKmip", &self.mo_id, "UploadClientCert", Some(&input))
    }
    /// Upload a server certificate.
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeyServers
    ///
    /// ## Parameters:
    ///
    /// ### cluster
    /// \[in\] KMIP cluster.
    ///
    /// ### certificate
    /// \[in\] Server certificate in PEM encoding.
    #[inline]
    pub fn upload_kmip_server_cert(&self, cluster: &crate::types::structs::KeyProviderId, certificate: &str) -> Result<()> {
        let input = crate::mo::crypto_manager_kmip::UploadKmipServerCertRequestType {cluster, certificate, };
        self.client.invoke_void("", "CryptoManagerKmip", &self.mo_id, "UploadKmipServerCert", Some(&input))
    }
    /// Indicate if the encryption feature is enabled.
    #[inline]
    pub fn enabled(&self) -> Result<bool> {
        let pv_opt = self.client.fetch_property_raw("", "CryptoManagerKmip", &self.mo_id, "enabled")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property enabled was empty".to_string()))?;
        let result: bool = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
    /// A list of registered KMIP servers, grouped by clusters.
    #[inline]
    pub fn kmip_servers(&self) -> Result<Option<Vec<crate::types::structs::KmipClusterInfo>>> {
        let pv_opt = self.client.fetch_property_raw("", "CryptoManagerKmip", &self.mo_id, "kmipServers")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
