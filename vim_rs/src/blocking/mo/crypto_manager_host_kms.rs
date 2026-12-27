use crate::blocking::Client;
use crate::core::client::Result;
#[derive(Clone)]
pub struct CryptoManagerHostKms {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl CryptoManagerHostKms {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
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
        let input = crate::mo::crypto_manager_host_kms::AddKeyRequestType {key, };
        self.client.invoke_void("", "CryptoManagerHostKMS", &self.mo_id, "AddKey", Some(&input))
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
        let input = crate::mo::crypto_manager_host_kms::AddKeysRequestType {keys, };
        let bytes_opt = self.client.invoke_optional("", "CryptoManagerHostKMS", &self.mo_id, "AddKeys", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Change the key used for core dump encryption
    /// Note: *CryptoManagerHost.CryptoManagerHostEnable* must be called first
    /// If successful, a "best effort" will be made to "in place" shallow recrypt
    /// any core dumps found in /var/core to use the new key.
    /// 
    /// ***Required privileges:*** Cryptographer.RegisterHost
    ///
    /// ## Parameters:
    ///
    /// ### new_key
    /// The key that replaces the existing core dump encryption key
    ///
    /// ## Returns:
    ///
    /// Refers instance of *Task*.
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: if the host is not in
    /// *safe* state
    #[inline]
    pub fn change_key_task(&self, new_key: &crate::types::structs::CryptoKeyPlain) -> Result<crate::types::structs::ManagedObjectReference> {
        let input = crate::mo::crypto_manager_host_kms::ChangeKeyRequestType {new_key, };
        let bytes = self.client.invoke("", "CryptoManagerHostKMS", &self.mo_id, "ChangeKey_Task", Some(&input))?;
        let result: crate::types::structs::ManagedObjectReference = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Disable encryption on host, if host was in crypto safe mode, put it in
    /// pendingIncapable state and host will be crypto incapable after a reboot
    /// Note: A reboot is expected from user after successfully invoking this API
    /// Note: Do not call this API if the host is in vSAN encrypted cluster
    /// 
    /// ***Required privileges:*** Cryptographer.RegisterHost
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: if the host is already crypto disabled.
    #[inline]
    pub fn crypto_manager_host_disable(&self) -> Result<()> {
        self.client.invoke_void("", "CryptoManagerHostKMS", &self.mo_id, "CryptoManagerHostDisable", None)
    }
    /// Begin core dump encryption by specifying the encryption key and put
    /// the host in *safe* state
    /// Note: *CryptoManagerHost.CryptoManagerHostPrepare* must be called first
    /// 
    /// ***Required privileges:*** Cryptographer.RegisterHost
    ///
    /// ## Parameters:
    ///
    /// ### initial_key
    /// The key to be used for core dump encryption
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: if the host is in
    /// *incapable* state
    /// 
    /// ***AlreadyExists***: if the host is in
    /// *safe* state and initialKey differs
    /// from the existing core dump
    /// encryption key
    #[inline]
    pub fn crypto_manager_host_enable(&self, initial_key: &crate::types::structs::CryptoKeyPlain) -> Result<()> {
        let input = crate::mo::crypto_manager_host_kms::CryptoManagerHostEnableRequestType {initial_key, };
        self.client.invoke_void("", "CryptoManagerHostKMS", &self.mo_id, "CryptoManagerHostEnable", Some(&input))
    }
    /// Get the key status on the host.
    /// 
    /// ***Since:*** vSphere API Release 8.0.1.0
    /// 
    /// ***Required privileges:*** Cryptographer.ManageKeys
    ///
    /// ## Parameters:
    ///
    /// ### keys
    /// \[in\] Cryptographic keys to query status.
    ///
    /// ## Returns:
    ///
    /// the key status.
    #[inline]
    pub fn get_crypto_key_status(&self, keys: Option<&[crate::types::structs::CryptoKeyId]>) -> Result<Option<Vec<crate::types::structs::CryptoManagerHostKeyStatus>>> {
        let input = crate::mo::crypto_manager_host_kms::GetCryptoKeyStatusRequestType {keys, };
        let bytes_opt = self.client.invoke_optional("", "CryptoManagerHostKMS", &self.mo_id, "GetCryptoKeyStatus", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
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
        let input = crate::mo::crypto_manager_host_kms::ListKeysRequestType {limit, };
        let bytes_opt = self.client.invoke_optional("", "CryptoManagerHostKMS", &self.mo_id, "ListKeys", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Prime the host to receive sensitive information and put the host
    /// in *prepared* state
    /// 
    /// ***Required privileges:*** Cryptographer.RegisterHost
    ///
    /// ## Errors:
    ///
    /// ***InvalidState***: if the host is not in
    /// *incapable* state
    #[inline]
    pub fn crypto_manager_host_prepare(&self) -> Result<()> {
        self.client.invoke_void("", "CryptoManagerHostKMS", &self.mo_id, "CryptoManagerHostPrepare", None)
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
        let input = crate::mo::crypto_manager_host_kms::RemoveKeyRequestType {key, force, };
        self.client.invoke_void("", "CryptoManagerHostKMS", &self.mo_id, "RemoveKey", Some(&input))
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
        let input = crate::mo::crypto_manager_host_kms::RemoveKeysRequestType {keys, force, };
        let bytes_opt = self.client.invoke_optional("", "CryptoManagerHostKMS", &self.mo_id, "RemoveKeys", Some(&input))?;
        match bytes_opt {
            Some(ref b) => Ok(Some(crate::core::client::unmarshal_array(self.client.transport(), b)?)),
            None => Ok(None),
        }
    }
    /// Indicate if the encryption feature is enabled.
    #[inline]
    pub fn enabled(&self) -> Result<bool> {
        let pv_opt = self.client.fetch_property_raw("", "CryptoManagerHostKMS", &self.mo_id, "enabled")?;
        let pv = pv_opt.ok_or_else(|| crate::core::client::VimError::ParseError("property enabled was empty".to_string()))?;
        let result: bool = crate::core::client::extract_property(pv)?;
        Ok(result)
    }
}
