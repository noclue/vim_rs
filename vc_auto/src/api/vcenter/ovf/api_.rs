// Auto-generated API structs

/// The Vcenter.Ovf.ExportFlag resource provides operations for retrieving information about the export flags supported by the server. Export flags can be specified in a *Vcenter.Ovf.LibraryItem.CreateSpec* to customize an OVF export.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ExportFlag<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ExportFlag<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about the supported export flags by the server. 
    ///
    ///  The supported flags are: 
    ///    PRESERVE_MAC:
    /// ```text
    ///      Include MAC addresses for network adapters.
    /// ```
    ///    EXTRA_CONFIG:
    /// ```text
    ///      Include extra configuration in OVF export.
    /// ```
    ///
    ///
    ///  Future server versions might support additional flags.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/vcenter/ovf/export-flag`
    ///
    /// Operation ID: `Vcenter.Ovf.ExportFlag_list`
    ///
    /// ## Returns:
    ///
    /// A list of supported export flags.
    pub fn list(&self) -> C::Output<Vec<crate::api::vcenter::ovf::export_flag::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/ovf/export-flag")
                .json(),
        )
    }
}

/// The Vcenter.Ovf.ImportFlag resource provides operations for retrieving information about the import flags supported by the deployment platform. Import flags can be specified in a *Vcenter.Ovf.LibraryItem.ResourcePoolDeploymentSpec* to customize an OVF deployment.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct ImportFlag<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> ImportFlag<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns information about the import flags supported by the deployment platform. 
    ///
    ///  The supported flags are: 
    ///    LAX:
    /// ```text
    ///      Lax mode parsing of the OVF descriptor.
    /// ```
    ///
    ///
    ///  Future server versions might support additional flags.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `ResourcePool` referenced by the parameter rp requires `System.Read`.
    ///
    /// `GET /api/vcenter/ovf/import-flag`
    ///
    /// Operation ID: `Vcenter.Ovf.ImportFlag_list`
    ///
    /// ## Parameters:
    ///
    /// ### resource_pool
    /// The identifier of resource pool target for retrieving the import flag(s).
    ///
    /// The parameter must be an identifier for the resource type: `ResourcePool`.
    ///
    ///
    /// ## Returns:
    ///
    /// A list of supported import flags.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the resource pool associated with rp does not exist.
    pub fn list(&self, resource_pool: &str) -> C::Output<Vec<crate::api::vcenter::ovf::import_flag::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/vcenter/ovf/import-flag")
                .query("resource_pool", &resource_pool)
                .json(),
        )
    }
}

/// The Vcenter.Ovf.LibraryItem resource provides operations to deploy virtual machines and virtual appliances from library items containing Open Virtualization Format (OVF) packages in content library, as well as operations to create library items in content library from virtual machines and virtual appliances. 
///
///  To deploy a virtual machine or a virtual appliance from a library item: 
///    1.  Create a *Vcenter.Ovf.LibraryItem.DeploymentTarget* to specify the target deployment type and target deployment designation. 
///    2.  Create a *Vcenter.Ovf.LibraryItem.ResourcePoolDeploymentSpec* to specify the parameters for the target deployment. 
///    3.  Use the deploy operation with the created target and parameter specifications, along with the identifier of the specified source content library item. See *POST /vcenter/ovf/library-item/{ovfLibraryItemId}?action=deploy*. 
///
///
///
///
///  To create a library item in content library from a virtual machine or virtual appliance: 
///    1.  Create a *Vcenter.Ovf.LibraryItem.DeployableIdentity* to specify the source virtual machine or virtual appliance to be used as the OVF template source. 
///    2.  Create a *Vcenter.Ovf.LibraryItem.CreateTarget* to specify the target library and library item. 
///    3.  Create a *Vcenter.Ovf.LibraryItem.CreateSpec* to specify the settings for the OVF package to be created.
///    4.  Use the create operation with the created target and parameter specifications, along with the specified source entity. See *POST /vcenter/ovf/library-item*. 
///
///
///
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LibraryItem<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LibraryItem<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a library item in content library from a virtual machine or virtual appliance. 
    ///
    ///  This operation creates a library item in content library whose content is an OVF package derived from a source virtual machine or virtual appliance, using the supplied create specification. The OVF package may be stored as in a newly created library item or in an in an existing library item. For an existing library item whose content is updated by this operation, the original content is overwritten. Meta data such as name and description is not updated for the exisitng library item. 
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `VirtualMachine` or `VirtualApp` referenced by the property *Vcenter.Ovf.LibraryItem.DeployableIdentity.id* requires `VApp.Export`. 
    ///   -  The resource `com.vmware.content.Library` referenced by the property *Vcenter.Ovf.LibraryItem.CreateTarget.library_id* requires `ContentLibrary.AddLibraryItem`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the property *Vcenter.Ovf.LibraryItem.CreateTarget.library_item_id* requires `System.Read`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the property *Vcenter.Ovf.LibraryItem.CreateSpec.library_item_source_id* requires `System.Read`.
    ///
    /// `POST /api/vcenter/ovf/library-item`
    ///
    /// Operation ID: `Vcenter.Ovf.LibraryItem_create`
    ///
    /// ## Parameters:
    ///
    /// ### source
    /// The Vcenter.Ovf.LibraryItem.DeployableIdentity schema describes the resource created by a deployment, or the source resource from which library item can be created, by specifying its resource type and resource identifier.
    ///
    /// ### target
    /// The Vcenter.Ovf.LibraryItem.CreateTarget schema specifies the target library item when capturing a virtual machine or virtual appliance as an OVF package in a library item in a content library. The target can be an existing library item, which will be updated, creating a new version, or it can be a newly created library item in a specified library. See *POST /vcenter/ovf/library-item*.
    ///
    /// ### create_spec
    /// The Vcenter.Ovf.LibraryItem.CreateSpec schema defines the information used to create or update a library item containing an OVF package.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the success or failure of the operation, along with the details of the result or failure.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// -  if createSpec contains invalid arguments.
    /// -  if source describes an unexpected resource type.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the operation cannot be performed because of the specified virtual machine or virtual appliance's current state. For example, if the virtual machine configuration information is not available, or if the virtual appliance is running.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the virtual machine or virtual appliance specified by source does not exist.
    ///
    ///  if the library or library item specified by target does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceInaccessible***  if there was an error accessing a file from the source virtual machine or virtual appliance.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy***  if the specified virtual machine or virtual appliance is busy.
    pub fn create(
        &self,
        source: &crate::api::vcenter::ovf::library_item::DeployableIdentity,
        target: &crate::api::vcenter::ovf::library_item::CreateTarget,
        create_spec: &crate::api::vcenter::ovf::library_item::CreateSpec,
        options: &crate::api::vcenter::ovf::library_item::CreateOptions,
    ) -> C::Output<crate::api::vcenter::ovf::library_item::CreateResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/ovf/library-item")
                .field("source", &source)
                .field("target", &target)
                .field("create_spec", &create_spec)
                .header("Client-Token", &options.client_token)
                .json(),
        )
    }

    /// Deploys an OVF package stored in content library to a newly created virtual machine or virtual appliance. 
    ///
    ///  This operation deploys an OVF package which is stored in the library item specified by ovfLibraryItemId. It uses the deployment specification in deploymentSpec to deploy the OVF package to the location specified by target. 
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the parameter ovfLibraryItemId requires `System.Read`. 
    ///   -  The resource `HostSystem` referenced by the property *Vcenter.Ovf.LibraryItem.DeploymentTarget.host_id* requires `System.Read`. 
    ///   -  The resource `Network` referenced by the map value of property *Vcenter.Ovf.LibraryItem.ResourcePoolDeploymentSpec.network_mappings* requires `System.Read`. 
    ///   -  The resource `Folder` referenced by the map value of property *Vcenter.Ovf.LibraryItem.ResourcePoolDeploymentSpec.subnet_mappings* requires `System.Read`. 
    ///   -  The resource `StorageProfile` referenced by the property *Vcenter.Ovf.LibraryItem.ResourcePoolDeploymentSpec.storage_profile_id* requires `System.Read`. 
    ///   -  The resource `Datastore` referenced by the property *Vcenter.Ovf.LibraryItem.ResourcePoolDeploymentSpec.default_datastore_id* requires `System.Read`. 
    ///   -  The resource `ResourcePool` referenced by the property *Vcenter.Ovf.LibraryItem.DeploymentTarget.resource_pool_id* requires `VApp.Import`. 
    ///   -  The resource `Folder` referenced by the property *Vcenter.Ovf.LibraryItem.DeploymentTarget.folder_id* requires `VApp.Import`.
    ///
    /// `POST /api/vcenter/ovf/library-item/{ovfLibraryItemId}?action=deploy`
    ///
    /// Operation ID: `Vcenter.Ovf.LibraryItem_deploy`
    ///
    /// ## Parameters:
    ///
    /// ### ovf_library_item_id
    /// Identifier of the content library item containing the OVF package to be deployed.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### target
    /// The Vcenter.Ovf.LibraryItem.DeploymentTarget schema describes the location (target) where a virtual machine or virtual appliance should be deployed. It is used in the deploy and filter operations. See *POST /vcenter/ovf/library-item/{ovfLibraryItemId}?action=deploy* and *POST /vcenter/ovf/library-item/{ovfLibraryItemId}?action=filter*.
    ///
    /// ### deployment_spec
    /// The Vcenter.Ovf.LibraryItem.ResourcePoolDeploymentSpec schema defines the deployment parameters that can be specified for the deploy operation where the deployment target is a resource pool. See *POST /vcenter/ovf/library-item/{ovfLibraryItemId}?action=deploy*.
    ///
    ///
    /// ## Returns:
    ///
    /// Information about the success or failure of the operation, along with the details of the result or failure.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if target contains invalid arguments.
    ///
    ///  if deploymentSpec contains invalid arguments or has properties that are inconsistent with target.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: if you do not have all of the privileges described as follows : 
    ///    - Operation execution requires VirtualMachine.Config.AddNewDisk if the OVF descriptor has a disk drive (type 17) section. 
    ///    - Operation execution requires VirtualMachine.Config.AdvancedConfig if the OVF descriptor has an ExtraConfig section. 
    ///    - Operation execution requires Extension.Register for specified resource group if the OVF descriptor has a vServiceDependency section. 
    ///    - Operation execution requires Network.Assign for target network if specified. 
    ///    - Operation execution requires Datastore.AllocateSpace for target datastore if specified.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item specified by ovfLibraryItemId does not exist.
    ///
    ///  if any resource specified by a property of the *Vcenter.Ovf.LibraryItem.DeploymentTarget* schema, specified by target, does not exist.
    ///
    /// ***500 Vapi.Std.Errors.ResourceInaccessible***: if there was an error accessing the OVF package stored in the library item specified by ovfLibraryItemId.
    pub fn deploy(
        &self,
        ovf_library_item_id: &str,
        target: &crate::api::vcenter::ovf::library_item::DeploymentTarget,
        deployment_spec: &crate::api::vcenter::ovf::library_item::ResourcePoolDeploymentSpec,
        options: &crate::api::vcenter::ovf::library_item::DeployOptions,
    ) -> C::Output<crate::api::vcenter::ovf::library_item::DeploymentResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/ovf/library-item/{ovfLibraryItemId}?action=deploy")
                .path(&ovf_library_item_id)
                .field("target", &target)
                .field("deployment_spec", &deployment_spec)
                .header("Client-Token", &options.client_token)
                .json(),
        )
    }

    /// Queries an OVF package stored in content library to retrieve information to use when deploying the package. See *POST /vcenter/ovf/library-item/{ovfLibraryItemId}?action=deploy*. 
    ///
    ///  This operation retrieves information from the descriptor of the OVF package stored in the library item specified by ovfLibraryItemId. The information returned by the operation can be used to populate the deployment specification (see *Vcenter.Ovf.LibraryItem.ResourcePoolDeploymentSpec* when deploying the OVF package to the deployment target specified by target. 
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`. 
    ///   -  The resource `com.vmware.content.library.Item` referenced by the parameter ovfLibraryItemId requires `System.Read`. 
    ///   -  The resource `ResourcePool` referenced by the property *Vcenter.Ovf.LibraryItem.DeploymentTarget.resource_pool_id* requires `System.Read`. 
    ///   -  The resource `HostSystem` referenced by the property *Vcenter.Ovf.LibraryItem.DeploymentTarget.host_id* requires `System.Read`. 
    ///   -  The resource `Folder` referenced by the property *Vcenter.Ovf.LibraryItem.DeploymentTarget.folder_id* requires `System.Read`.
    ///
    /// `POST /api/vcenter/ovf/library-item/{ovfLibraryItemId}?action=filter`
    ///
    /// Operation ID: `Vcenter.Ovf.LibraryItem_filter`
    ///
    /// ## Parameters:
    ///
    /// ### ovf_library_item_id
    /// Identifier of the content library item containing the OVF package to query.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.library.Item`.
    ///
    /// ### target
    /// The Vcenter.Ovf.LibraryItem.DeploymentTarget schema describes the location (target) where a virtual machine or virtual appliance should be deployed. It is used in the deploy and filter operations. See *POST /vcenter/ovf/library-item/{ovfLibraryItemId}?action=deploy* and *POST /vcenter/ovf/library-item/{ovfLibraryItemId}?action=filter*.
    ///
    ///
    /// ## Returns:
    ///
    /// Information that can be used to populate the deployment specification (see *Vcenter.Ovf.LibraryItem.ResourcePoolDeploymentSpec*) when deploying the OVF package to the deployment target specified by target.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if target contains invalid arguments.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library item specified by ovfLibraryItemId does not exist.
    ///
    ///  if any resource specified by a property of the *Vcenter.Ovf.LibraryItem.DeploymentTarget* schema, specified by target, does not exist.
    ///
    /// ***500 Vapi.Std.Errors.ResourceInaccessible***: if there was an error accessing the OVF package at the specified ovfLibraryItemId.
    pub fn filter(
        &self,
        ovf_library_item_id: &str,
        target: &crate::api::vcenter::ovf::library_item::DeploymentTarget,
    ) -> C::Output<crate::api::vcenter::ovf::library_item::OvfSummary> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/vcenter/ovf/library-item/{ovfLibraryItemId}?action=filter")
                .path(&ovf_library_item_id)
                .field("target", &target)
                .json(),
        )
    }
}

