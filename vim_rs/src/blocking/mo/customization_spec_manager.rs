use crate::blocking::Client;
use crate::core::client::Result;
/// The CustomizationSpecManager managed object is used to manage
/// customization specifications stored on the VirtualCenter server.
#[derive(Clone)]
pub struct CustomizationSpecManager {
    pub(crate) client: Client,
    pub(crate) mo_id: String,
}
impl CustomizationSpecManager {
    pub fn new(client: &Client, mo_id: &str) -> Self {
        Self {
            client: client.clone(),
            mo_id: mo_id.to_string(),
        }
    }
    /// Deprecated as of vSphere 9.0, and there is no replacement for it.
    /// 
    /// Validate that required resources are available on the server to customize a
    /// particular guest operating system.
    /// 
    /// These would include sysprep for Windows
    /// and the debugfs and changefs volume editors for Linux guests.
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### guest_os
    /// Short name from the guest OS descriptor list describing the OS
    /// we intend to customize.
    ///
    /// ## Errors:
    ///
    /// ***MissingLinuxCustResources***: 
    /// 
    /// ***MissingWindowsCustResources***: 
    /// 
    /// ***UncustomizableGuest***:
    #[inline]
    pub fn check_customization_resources(&self, guest_os: &str) -> Result<()> {
        let input = crate::mo::customization_spec_manager::CheckCustomizationResourcesRequestType {guest_os, };
        self.client.invoke_void("", "CustomizationSpecManager", &self.mo_id, "CheckCustomizationResources", Some(&input))
    }
    /// Creates a new specification.
    /// 
    /// ***Required privileges:*** VirtualMachine.Provisioning.ModifyCustSpecs
    ///
    /// ## Parameters:
    ///
    /// ### item
    /// -
    ///
    /// ## Errors:
    ///
    /// ***AlreadyExists***: 
    /// 
    /// ***CannotDecryptPasswords***:
    #[inline]
    pub fn create_customization_spec(&self, item: &crate::types::structs::CustomizationSpecItem) -> Result<()> {
        let input = crate::mo::customization_spec_manager::CreateCustomizationSpecRequestType {item, };
        self.client.invoke_void("", "CustomizationSpecManager", &self.mo_id, "CreateCustomizationSpec", Some(&input))
    }
    /// Deletes a specification.
    /// 
    /// ***Required privileges:*** VirtualMachine.Provisioning.ModifyCustSpecs
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***:
    #[inline]
    pub fn delete_customization_spec(&self, name: &str) -> Result<()> {
        let input = crate::mo::customization_spec_manager::DeleteCustomizationSpecRequestType {name, };
        self.client.invoke_void("", "CustomizationSpecManager", &self.mo_id, "DeleteCustomizationSpec", Some(&input))
    }
    /// Duplicates a specification.
    /// 
    /// ***Required privileges:*** VirtualMachine.Provisioning.ModifyCustSpecs
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// -
    ///
    /// ### new_name
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: 
    /// 
    /// ***AlreadyExists***:
    #[inline]
    pub fn duplicate_customization_spec(&self, name: &str, new_name: &str) -> Result<()> {
        let input = crate::mo::customization_spec_manager::DuplicateCustomizationSpecRequestType {name, new_name, };
        self.client.invoke_void("", "CustomizationSpecManager", &self.mo_id, "DuplicateCustomizationSpec", Some(&input))
    }
    /// Whether or not a specification exists.
    /// 
    /// ***Required privileges:*** VirtualMachine.Provisioning.ReadCustSpecs
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// -
    #[inline]
    pub fn does_customization_spec_exist(&self, name: &str) -> Result<bool> {
        let input = crate::mo::customization_spec_manager::DoesCustomizationSpecExistRequestType {name, };
        let bytes = self.client.invoke("", "CustomizationSpecManager", &self.mo_id, "DoesCustomizationSpecExist", Some(&input))?;
        let result: bool = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Obtains a specification for the given name.
    /// 
    /// ***Required privileges:*** VirtualMachine.Provisioning.ReadCustSpecs
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// Unique name identifying the requested customization specification.
    ///
    /// ## Errors:
    ///
    /// ***NotFound***:
    #[inline]
    pub fn get_customization_spec(&self, name: &str) -> Result<crate::types::structs::CustomizationSpecItem> {
        let input = crate::mo::customization_spec_manager::GetCustomizationSpecRequestType {name, };
        let bytes = self.client.invoke("", "CustomizationSpecManager", &self.mo_id, "GetCustomizationSpec", Some(&input))?;
        let result: crate::types::structs::CustomizationSpecItem = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Whether or not the guest OS is customizable.
    /// 
    /// ***Since:*** vSphere API Release 9.0.0.0
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### guest_id
    /// Short name from the guest OS descriptor list describing the
    /// OS we intend to check.
    #[inline]
    pub fn is_guest_os_customizable(&self, guest_id: &str) -> Result<bool> {
        let input = crate::mo::customization_spec_manager::IsGuestOsCustomizableRequestType {guest_id, };
        let bytes = self.client.invoke("", "CustomizationSpecManager", &self.mo_id, "IsGuestOsCustomizable", Some(&input))?;
        let result: bool = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Overwrites an existing specification, possibly after retrieving
    /// (by using 'get') and editing it.
    /// 
    /// If, based on the item's changeVersion
    /// value, the overwrite process detects that the specification has changed
    /// since its retrieval, then the API uses the SpecModified exception to
    /// warn clients that they might overwrite another client's change.
    /// 
    /// ***Required privileges:*** VirtualMachine.Provisioning.ModifyCustSpecs
    ///
    /// ## Parameters:
    ///
    /// ### item
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: 
    /// 
    /// ***ConcurrentAccess***: 
    /// 
    /// ***CannotDecryptPasswords***:
    #[inline]
    pub fn overwrite_customization_spec(&self, item: &crate::types::structs::CustomizationSpecItem) -> Result<()> {
        let input = crate::mo::customization_spec_manager::OverwriteCustomizationSpecRequestType {item, };
        self.client.invoke_void("", "CustomizationSpecManager", &self.mo_id, "OverwriteCustomizationSpec", Some(&input))
    }
    /// Renames a specification.
    /// 
    /// ***Required privileges:*** VirtualMachine.Provisioning.ModifyCustSpecs
    ///
    /// ## Parameters:
    ///
    /// ### name
    /// -
    ///
    /// ### new_name
    /// -
    ///
    /// ## Errors:
    ///
    /// ***NotFound***: 
    /// 
    /// ***AlreadyExists***:
    #[inline]
    pub fn rename_customization_spec(&self, name: &str, new_name: &str) -> Result<()> {
        let input = crate::mo::customization_spec_manager::RenameCustomizationSpecRequestType {name, new_name, };
        self.client.invoke_void("", "CustomizationSpecManager", &self.mo_id, "RenameCustomizationSpec", Some(&input))
    }
    /// Converts a specification item to XML text
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### item
    /// -
    #[inline]
    pub fn customization_spec_item_to_xml(&self, item: &crate::types::structs::CustomizationSpecItem) -> Result<String> {
        let input = crate::mo::customization_spec_manager::CustomizationSpecItemToXmlRequestType {item, };
        let bytes = self.client.invoke("", "CustomizationSpecManager", &self.mo_id, "CustomizationSpecItemToXml", Some(&input))?;
        let result: String = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Converts an XML string to a specification item
    /// 
    /// ***Required privileges:*** System.View
    ///
    /// ## Parameters:
    ///
    /// ### spec_item_xml
    /// -
    ///
    /// ## Errors:
    ///
    /// Failure
    #[inline]
    pub fn xml_to_customization_spec_item(&self, spec_item_xml: &str) -> Result<crate::types::structs::CustomizationSpecItem> {
        let input = crate::mo::customization_spec_manager::XmlToCustomizationSpecItemRequestType {spec_item_xml, };
        let bytes = self.client.invoke("", "CustomizationSpecManager", &self.mo_id, "XmlToCustomizationSpecItem", Some(&input))?;
        let result: crate::types::structs::CustomizationSpecItem = crate::core::client::unmarshal(self.client.transport(), &bytes)?;
        Ok(result)
    }
    /// Gets a binary public encryption key that can be used to encrypt
    /// passwords in stored specifications.
    /// 
    /// ***Required privileges:*** System.View
    #[inline]
    pub fn encryption_key(&self) -> Result<Option<Vec<i8>>> {
        let pv_opt = self.client.fetch_property_raw("", "CustomizationSpecManager", &self.mo_id, "encryptionKey")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
    /// Gets a list of information on available specifications.
    /// 
    /// ***Required privileges:*** VirtualMachine.Provisioning.ReadCustSpecs
    #[inline]
    pub fn info(&self) -> Result<Option<Vec<crate::types::structs::CustomizationSpecInfo>>> {
        let pv_opt = self.client.fetch_property_raw("", "CustomizationSpecManager", &self.mo_id, "info")?;
        match pv_opt {
            Some(pv) => Ok(Some(crate::core::client::extract_property(pv)?)),
            None => Ok(None),
        }
    }
}
