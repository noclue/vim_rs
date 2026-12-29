// Auto-generated API structs

/// The Content.Configuration resource provides operations to configure the global settings of the Content Library Service. 
///
///  The configuration settings are used by the Content Library Service to control the behavior of various operations.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Configuration<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Configuration<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Retrieves the current configuration values.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `ContentLibrary.GetConfiguration`.
    ///
    /// `GET /api/content/configuration`
    ///
    /// Operation ID: `Content.Configuration_get`
    ///
    /// ## Returns:
    ///
    /// The *Content.ConfigurationModel* instance representing the configuration of the Content Library Service.
    pub fn get(&self) -> C::Output<crate::api::content::ConfigurationModel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/configuration")
                .json(),
        )
    }

    /// Updates the configuration. The update is incremental. Any property in the *Content.ConfigurationModel* schema that is missing or `null` will not be modified. Note that this update operation doesn't guarantee an atomic change of all the properties. In the case of a system crash or failure, some of the properties could be left unchanged while others may be updated.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `ContentLibrary.UpdateConfiguration`.
    ///
    /// `PATCH /api/content/configuration`
    ///
    /// Operation ID: `Content.Configuration_update`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// The *Content.ConfigurationModel* specifying the settings to update.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if one of the configuration properties is not within the proper range.
    pub fn update(
        &self,
        body: &crate::api::content::ConfigurationModel,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/content/configuration")
                .body(&body)
                .empty(),
        )
    }
}

/// The Content.Library resource manages general library functionalities. 
///
///  The Content.Library resource provides support for generic functionality which can be applied equally to all types of libraries. The functionality provided by this resource will not affect the properties specific to the type of library. See also *Content.LocalLibrary* and *Content.SubscribedLibrary*.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Library<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Library<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Converts the library to a different type of library. 
    ///
    ///  The currently supported conversion is ConversionType#TO_PUBLISHED_LIBRARY, which is for conversion from *Content.SubscribedLibrary* to *Content.LocalLibrary* with PublishInfo#published set to `true`. 
    ///
    ///  The ConversionType#TO_PUBLISHED_LIBRARY involves transitioning the subscribed content library that subscribes to a remote published content library into a published local content library that is capable of distributing content externally. 
    ///
    ///  The ConversionType#TO_PUBLISHED_LIBRARY is supported only for subscribed library where the items are fully synchronized with the remote published content library items. This operation is not supported in the following cases and will raise a NotAllowedInCurrentState error with an appropriate message. 
    ///    -  When the library item(s) in the library contains VM templates 
    ///    -  When *Content.SubscribedLibrary* is on-demand and the content is not synchronized 
    ///    -  When the *Content.SubscribedLibrary* item(s) are not synchronized 
    ///    -  When the library is put to *Content.LibraryModel.state_info* in MAINTENANCE and currently undergoing library migration 
    ///    -  When the published library of the given library is put to *Content.LibraryModel.state_info* in MAINTENANCE and currently undergoing library migration 
    ///   A successful converted library will inherit properties such as authentication settings and library metadata persistence in converted library's datastore. It retains all existing metadata defined in PublishInfo with the exception of the PublishInfo#publishUrl, with PublishInfo#published set to `true`. It also ensures that identifier of the library item(s) of the given library will not change. 
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.ConvertLibrary`.
    ///
    /// `POST /api/content/library/{libraryId}?action=convert`
    ///
    /// Operation ID: `Content.Library_convert`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// The unique identifier of the library to be converted.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    /// ### body
    /// The conversion specification containing the target library type.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***  If the library specified by libraryId is not valid for the conversion.
    ///
    /// ***Vapi.Std.Errors.InvalidElementType***  If the library specified by libraryId is not a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  If the library specified by libraryId has conditions that do not allow the conversion.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the library specified by libraryId does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If any other error occurs during the execution of the operation.
    pub fn convert(
        &self,
        library_id: &str,
        body: &crate::api::content::library::ConversionSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/{libraryId}?action=convert")
                .path(&library_id)
                .body(&body)
                .empty(),
        )
    }

    /// Deletes the specified library. 
    ///
    ///  The delete operation applies to all library types. Deleting a library will remove the entry immediately and begin an asynchronous task to remove all cached content for the library. If the asynchronous task fails, file content may remain on the storage backing. This content will require manual removal.   
    ///
    ///  Since vSphere 9.1, deletion of a content library will trigger a usage check to determine whether any resource(s) have declared usage on the library via *POST /content/library/{library}/usages*. If one or more resources are using the library, the library deletion will be blocked by default to prevent accidental disruption of dependent workflows. If the deletion request is issued with *POST /content/library/{libraryId}?action=force-delete*, the usage check will be skipped and the library will be deleted regardless of its usage.  
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.DeleteLibrary`.
    ///
    /// `DELETE /api/content/library/{libraryId}`
    ///
    /// Operation ID: `Content.Library_delete`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the library to delete.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the library contains a library item that cannot be deleted in its current state. For example, the library item contains a virtual machine template and a virtual machine is checked out of the library item.  If the library is currently used by other resource(s).
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library specified by libraryId does not exist.
    pub fn delete(&self, library_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/content/library/{libraryId}")
                .path(&library_id)
                .empty(),
        )
    }

    /// Transitions the specified *Content.Library* *Content.Library.StateInfo.state* to *Content.Library.StateInfo.State.MAINTENANCE*. 
    ///
    ///  The *Content.Library.StateInfo.State.MAINTENANCE* state is a controlled state of a *Content.Library* during which certain content library operations are restricted as described in *Content.Library.StateInfo.State.MAINTENANCE*. If any of the restricted operations is already running, the library will raise a NotAllowedInCurrentState error with appropriate message indicating that it cannot enter *Content.Library.StateInfo.State.MAINTENANCE* at this time. Otherwise, the library will change *Content.Library.StateInfo.state* from *Content.Library.StateInfo.State.ACTIVE* to *Content.Library.StateInfo.State.MAINTENANCE*. 
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.LibraryMaintenance`.
    ///
    /// `POST /api/content/library/{libraryId}?action=enter-maintenance`
    ///
    /// Operation ID: `Content.Library_enterMaintenance`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// The unique identifier of the library.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: If the library specified by libraryId has conditions that do not allow the library to enter maintenance state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the library specified by libraryId does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the system reports an error while responding to the request.
    pub fn enter_maintenance(&self, library_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/{libraryId}?action=enter-maintenance")
                .path(&library_id)
                .empty(),
        )
    }

    /// Transitions the specified *Content.Library* *Content.Library.StateInfo.state* to *Content.Library.StateInfo.State.ACTIVE*. 
    ///
    ///  Once the *Content.Library.StateInfo.state* of the library is changed from *Content.Library.StateInfo.State.MAINTENANCE* to *Content.Library.StateInfo.State.ACTIVE*, all operations are permitted. 
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.LibraryMaintenance`.
    ///
    /// `POST /api/content/library/{libraryId}?action=exit-maintenance`
    ///
    /// Operation ID: `Content.Library_exitMaintenance`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// The unique identifier of the library.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: If the library specified by libraryId has conditions that do not allow the library to enter maintenance state.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the library specified by libraryId does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the system reports an error while responding to the request.
    pub fn exit_maintenance(&self, library_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/{libraryId}?action=exit-maintenance")
                .path(&library_id)
                .empty(),
        )
    }

    /// Returns a list of all the visible (as determined by authorization policy) libraries matching the requested *Content.Library.FindSpec*.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `POST /api/content/library?action=find`
    ///
    /// Operation ID: `Content.Library_find`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification describing what properties to filter on.
    ///
    ///
    /// ## Returns:
    ///
    /// The list of identifiers of all the visible libraries matching the given spec.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if no properties are specified in the spec.
    pub fn find(&self, body: &crate::api::content::library::FindSpec) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library?action=find")
                .body(&body)
                .json(),
        )
    }

    /// Force deletes the specified library by skipping the usage check. 
    ///
    ///  This force delete operation applies to all library types. Force deleting a library will remove the entry immediately and begin an asynchronous task to remove all cached content for the library. If the asynchronous task fails, file content may remain on the storage backing. This content will require manual removal. 
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.DeleteLibrary`.
    ///
    /// `POST /api/content/library/{libraryId}?action=force-delete`
    ///
    /// Operation ID: `Content.Library_forceDelete`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the local library to delete.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.NotAllowedInCurrentState***: if the library contains a library item that cannot be deleted in its current state. For example, the library item contains a virtual machine template and a virtual machine is checked out of the library item.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the library specified by libraryId does not exist.
    pub fn force_delete(&self, library_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/{libraryId}?action=force-delete")
                .path(&library_id)
                .empty(),
        )
    }

    /// Returns a given *Content.LibraryModel*.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `System.Read`.
    ///
    /// `GET /api/content/library/{libraryId}`
    ///
    /// Operation ID: `Content.Library_get`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the library to return.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Content.LibraryModel* instance with the specified libraryId.
    ///
    ///
    /// ## Errors:
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the specified library does not exist.
    pub fn get(&self, library_id: &str) -> C::Output<crate::api::content::LibraryModel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library/{libraryId}")
                .path(&library_id)
                .json(),
        )
    }

    /// Returns the identifiers of all libraries of any type in the Content Library.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/content/library`
    ///
    /// Operation ID: `Content.Library_list`
    ///
    /// ## Returns:
    ///
    /// The list of all identifiers of all libraries in the Content Library.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.content.Library`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/library")
                .json(),
        )
    }

    /// Migrates the library content from current storage backing to specified storage backing. 
    ///
    ///  The only supported storage backing type is DATASTORE for both source and target storage backing. Migrating Virtual machine template items is not supported. 
    ///
    ///  This will trigger a migration task which goes through phases of migration. 
    ///    -  1. Migration Pre-checks 
    ///    -  2. Content Migration 
    ///    -  3. Post Migration 
    ///
    ///
    ///  There will be set of pre-checks before starting content migration that prepares the library for migration, any failures in pre-checks phase will stop the task, failure will be returned. 
    ///
    ///  On successful pre-checks, Library would be put in to MAINTENANCE state and actual content migration phase starts. Content migration involve copying contents from source datastore to target datastore. During the content migration phase, library content will be inaccessible and any operations that alter the Library content or its use are restricted to avoid conflicts. On successfully copying contents to target datastore, library metadata in the database will be updated to repoint to the target datastore. 
    ///
    ///  Post migration, Library is transitioned back to ACTIVE state. Any failures in Migration will be reported. Cleanup of library content on datastore happens in this phase. This would be source datastore on successful migration, target datastore on failure case. 
    ///
    ///  In case of published library with PublishInfo#persistJsonEnabled flag, publisher metadata json files will also be migrated to target datastore. 
    ///
    ///
    ///
    ///  Since VCF 9.1, Migration of library specified by libraryId with *Content.Library.StorageBacking.Type* STORAGEPOLICY as storage backing type will be restricted to migrate to compatible datastore provided by *POST /vcenter/storage/policies/{policy}?action=check-compatibility* and specified by StoragePolicy#getUsedDatastores().  
    ///
    ///  A library with *Content.Library.StorageBacking.Type.DATASTORE* backing type shall be migrated to *Content.Library.StorageBacking.Type* STORAGEPOLICY backing.  
    ///
    ///  Migration of library with *Content.Library.StorageBacking.Type* STORAGEPOLICY as storage backing type to a different storage policy or {StorageBacking.Type#DATASTORE} is not supported.  
    ///
    /// This operation was added in __vSphere API 9.0.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.MigrateLibrary`.
    ///
    /// `POST /api/content/library/{libraryId}?action=migrate`
    ///
    /// Operation ID: `Content.Library_migrate`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the local, published or subscribed content library.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    /// ### body
    /// Specification containing storage backing to migrate this library to.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***  If one or more *Content.Library.MigrateSpec.storage_backings* specified in migrateSpec is not valid.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  If the library specified by libraryId already being migrated or blocked by condition that do not allow start of migration.
    ///
    /// ***Vapi.Std.Errors.AlreadyInDesiredState***  If the storage backing of library specified by libraryId is same as specified in migrateSpec target storage backing.
    ///
    /// ***Vapi.Std.Errors.Unsupported***  If the storage backing type of library specified by libraryId or storage backing type of *Content.Library.MigrateSpec.storage_backings* specified in migrateSpec are not supported for migration.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the library specified by libraryId does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the system reports an error while responding to the request.
    pub fn migrate(
        &self,
        library_id: &str,
        body: &crate::api::content::library::MigrateSpec,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/library/{libraryId}?action=migrate")
                .path(&library_id)
                .body(&body)
                .empty(),
        )
    }

    /// Updates the properties of a library. 
    ///
    ///  This is an incremental update to the library. Any property in the *Content.LibraryModel* schema that is missing or `null` will not be modified. 
    ///
    ///  This operation will only update the common properties for all library types. This will not, for example, update the *Content.LibraryModel.publish_info* of a local library, nor the *Content.LibraryModel.subscription_info* of a subscribed library. Specific properties are updated in *PATCH /content/local-library/{libraryId}* and *PATCH /content/subscribed-library/{libraryId}*.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.UpdateLibrary`.
    ///
    /// `PATCH /api/content/library/{libraryId}`
    ///
    /// Operation ID: `Content.Library_update`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the library to update.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    /// ### body
    /// Specification of the new property values to set on the library.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidArgument***: if the updateSpec is not valid.
    ///
    ///  if the *Content.LibraryModel.version* of updateSpec is not equal to the current version of the library.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library associated with libraryId does not exist.
    pub fn update(
        &self,
        library_id: &str,
        body: &crate::api::content::LibraryModel,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/content/library/{libraryId}")
                .path(&library_id)
                .body(&body)
                .empty(),
        )
    }
}

/// The Content.LocalLibrary resource manages local libraries. 
///
///  The Content.LocalLibrary resource provides support for creating and maintaining local library instances. A local library may also use the *Content.Library* resource to manage general library functionality.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct LocalLibrary<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> LocalLibrary<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a new local library.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `ContentLibrary.CreateLocalLibrary`. 
    ///   -  The resource `Datastore` referenced by the property *Content.Library.StorageBacking.datastore_id* requires `Datastore.AllocateSpace`.
    ///
    /// `POST /api/content/local-library`
    ///
    /// Operation ID: `Content.LocalLibrary_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for the new local library.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the newly created *Content.LibraryModel*.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// -  if the createSpec is not valid.
    /// -  if the clientToken does not conform to the UUID format.
    ///
    /// ***Vapi.Std.Errors.Unsupported***  if using multiple storage backings.
    pub fn create(
        &self,
        body: &crate::api::content::LibraryModel,
        options: &crate::api::content::local_library::CreateOptions,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/local-library")
                .body(&body)
                .header("Client-Token", &options.client_token)
                .json(),
        )
    }

    /// Deletes the specified local library. 
    ///
    ///  Deleting a local library will remove the entry immediately and begin an asynchronous task to remove all cached content for the library. If the asynchronous task fails, file content may remain on the storage backing. This content will require manual removal.   
    ///
    ///  Since vSphere 9.1, deletion of a local content library will trigger a usage check to determine whether any resource(s) have declared usage on the library via *POST /content/library/{library}/usages*. If one or more resources are using the library, the local library deletion will be blocked by default to prevent accidental disruption of dependent workflows. If the deletion request is issued with *POST /content/local-library/{libraryId}?action=force-delete*, the usage check will be skipped and the library will be deleted regardless of its usage.  
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.DeleteLocalLibrary`.
    ///
    /// `DELETE /api/content/local-library/{libraryId}`
    ///
    /// Operation ID: `Content.LocalLibrary_delete`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the local library to delete.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidElementType***  if the library specified by libraryId is not a local library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the library contains a library item that cannot be deleted in its current state. For example, the library item contains a virtual machine template and a virtual machine is checked out of the library item.  If library deletion is blocked due to library usage by other resource(s).
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library specified by libraryId does not exist.
    pub fn delete(&self, library_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/content/local-library/{libraryId}")
                .path(&library_id)
                .empty(),
        )
    }

    /// Force deletes the specified local library by skipping the usage check. 
    ///
    ///  Force deleting a local library will remove the entry immediately and begin an asynchronous task to remove all cached content for the library. If the asynchronous task fails, file content may remain on the storage backing. This content will require manual removal. 
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.DeleteLocalLibrary`.
    ///
    /// `POST /api/content/local-library/{libraryId}?action=force-delete`
    ///
    /// Operation ID: `Content.LocalLibrary_forceDelete`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the local library to delete.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidElementType***  If the library specified by libraryId is not a local library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the library contains a library item that cannot be deleted in its current state. For example, the library item contains a virtual machine template and a virtual machine is checked out of the library item.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the library specified by libraryId does not exist.
    pub fn force_delete(&self, library_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/local-library/{libraryId}?action=force-delete")
                .path(&library_id)
                .empty(),
        )
    }

    /// Returns a given local library.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `System.Read`.
    ///
    /// `GET /api/content/local-library/{libraryId}`
    ///
    /// Operation ID: `Content.LocalLibrary_get`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the local library to return.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Content.LibraryModel* instance associated with libraryId.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidElementType***: if the library specified by libraryId is not a local library.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library specified by libraryId does not exist.
    pub fn get(&self, library_id: &str) -> C::Output<crate::api::content::LibraryModel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/local-library/{libraryId}")
                .path(&library_id)
                .json(),
        )
    }

    /// Returns the identifiers of all local libraries in the Content Library.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/content/local-library`
    ///
    /// Operation ID: `Content.LocalLibrary_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers of all local libraries in the Content Library.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.content.Library`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/local-library")
                .json(),
        )
    }

    /// Publishes the library to specified subscriptions. If no subscriptions are specified, then publishes the library to all its subscriptions.
    ///
    /// This operation was added in __vSphere API 6.7.2__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.PublishLibrary`.
    ///
    /// `POST /api/content/local-library/{libraryId}?action=publish`
    ///
    /// Operation ID: `Content.LocalLibrary_publish`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the published library.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***  If one or more subscriptions is not valid.
    ///
    /// ***Vapi.Std.Errors.InvalidElementType***  If the library specified by libraryId is a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  If the library specified by libraryId is not a published library.
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: If the user that requested the operation cannot be authenticated.
    ///
    /// ***403 Vapi.Std.Errors.Unauthorized***: If the user that requested the operation is not authorized to perform the operation.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the library specified by libraryId does not exist.
    ///
    /// ***500 Vapi.Std.Errors.Error***: If the system reports an error while responding to the request.
    pub fn publish(
        &self,
        library_id: &str,
        options: &crate::api::content::local_library::PublishOptions,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/local-library/{libraryId}?action=publish")
                .path(&library_id)
                .field("subscriptions", &options.subscriptions)
                .empty(),
        )
    }

    /// Updates the properties of a local library. 
    ///
    ///  This is an incremental update to the local library. Properties that are missing or `null` in the update specification will be left unchanged.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.UpdateLocalLibrary`.
    ///
    /// `PATCH /api/content/local-library/{libraryId}`
    ///
    /// Operation ID: `Content.LocalLibrary_update`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the local library to update.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    /// ### body
    /// Specification of the new property values to set on the local library.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the library specified by libraryId is a published library with JSON persistence enabled (see *Content.Library.PublishInfo.persist_json_enabled*) and the content of the library has been deleted from the storage backings (see *Content.LibraryModel.storage_backings*) associated with it.
    ///
    /// ***Vapi.Std.Errors.InvalidElementType***  if the library specified by libraryId is not a local library.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***:
    /// -  if the updateSpec is not valid.
    /// -  if the *Content.Library.PublishInfo.current_password* in the updateSpec does not match the existing password of the published library.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library specified by libraryId does not exist.
    ///
    /// ***409 Vapi.Std.Errors.ConcurrentChange***: if the *Content.LibraryModel.version* of updateSpec is not equal to the current version of the library.
    ///
    /// ***500 Vapi.Std.Errors.ResourceBusy***: if the *Content.LibraryModel.version* of updateSpec is missing or `null` and the library is being concurrently updated by another user.
    pub fn update(
        &self,
        library_id: &str,
        body: &crate::api::content::LibraryModel,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/content/local-library/{libraryId}")
                .path(&library_id)
                .body(&body)
                .empty(),
        )
    }
}

/// The Content.SecurityPolicies resource provides operations to manage security policies. A policy can be applied to a content library.
///
/// This resource was added in __vSphere API 7.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SecurityPolicies<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SecurityPolicies<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns the list of security policies.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/content/security-policies`
    ///
    /// Operation ID: `Content.SecurityPolicies_list`
    ///
    /// ## Returns:
    ///
    /// List of security policies.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self) -> C::Output<Vec<crate::api::content::security_policies::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/security-policies")
                .json(),
        )
    }
}

/// The Content.SubscribedLibrary resource manages subscribed library entities. 
///
///  The Content.SubscribedLibrary resource provides support for creating and maintaining subscribed library instances. A subscribed library may also use the *Content.Library* resource to manage general library functionality. 
///
///  Some subscription functionality can be applied to a library item which exists within a subscribed library. Functionality unique to those items can be utilized through the SubscribedItem resource.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct SubscribedLibrary<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> SubscribedLibrary<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Creates a new subscribed library. 
    ///
    ///  Once created, the subscribed library will be empty. If the *Content.LibraryModel.subscription_info* property is set, the Content Library Service will attempt to synchronize to the remote source. This is an asynchronous operation so the content of the published library may not immediately appear.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `ContentLibrary.CreateSubscribedLibrary`. 
    ///   -  The resource `Datastore` referenced by the property *Content.Library.StorageBacking.datastore_id* requires `Datastore.AllocateSpace`.
    ///
    /// `POST /api/content/subscribed-library`
    ///
    /// Operation ID: `Content.SubscribedLibrary_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for the new subscribed library.
    ///
    ///
    /// ## Returns:
    ///
    /// Identifier of the newly created subscribed library.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidArgument***:
    /// -  if the createSpec is not valid.
    /// -  if the clientToken does not conform to the UUID format.
    ///
    /// ***Vapi.Std.Errors.Unsupported***  if using multiple storage backings.
    ///
    /// ***500 Vapi.Std.Errors.ResourceInaccessible***: if subscribing to a published library which cannot be accessed.
    pub fn create(
        &self,
        body: &crate::api::content::LibraryModel,
        options: &crate::api::content::subscribed_library::CreateOptions,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/subscribed-library")
                .body(&body)
                .header("Client-Token", &options.client_token)
                .json(),
        )
    }

    /// Deletes the specified subscribed library. 
    ///
    ///  Deleting a subscribed library will remove the entry immediately and begin an asynchronous task to remove all cached content for the library. If the asynchronous task fails, file content may remain on the storage backing. This content will require manual removal.   
    ///
    ///  Since vSphere 9.1, deletion of a subscribed content library will trigger a usage check to determine whether any resource(s) have declared usage on the library via *POST /content/library/{library}/usages*. If one or more resources are using the library, the subscribed library deletion will be blocked by default to prevent accidental disruption of dependent workflows. If the deletion request is issued with *POST /content/subscribed-library/{libraryId}?action=force-delete*, the usage check will be skipped and the library will be deleted regardless of its usage.  
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.DeleteSubscribedLibrary`.
    ///
    /// `DELETE /api/content/subscribed-library/{libraryId}`
    ///
    /// Operation ID: `Content.SubscribedLibrary_delete`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the subscribed library to delete.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidElementType***  if the library referenced by libraryId is not a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***   If library deletion is blocked due to library usage by other resource(s).
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library referenced by libraryId does not exist.
    pub fn delete(&self, library_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/content/subscribed-library/{libraryId}")
                .path(&library_id)
                .empty(),
        )
    }

    /// Evicts the cached content of an on-demand subscribed library. 
    ///
    ///  This operation allows the cached content of a subscribed library to be removed to free up storage capacity. This operation will only work when a subscribed library is synchronized on-demand.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.EvictSubscribedLibrary`.
    ///
    /// `POST /api/content/subscribed-library/{libraryId}?action=evict`
    ///
    /// Operation ID: `Content.SubscribedLibrary_evict`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the subscribed library whose content should be evicted.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidElementType***  if the library specified by libraryId is not a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the library specified by libraryId does not synchronize on-demand, or if the content of the library specified by libraryId has been deleted from the storage backings (see *Content.LibraryModel.storage_backings*) associated with it. 
    ///
    ///  For instance, this {@term error) is reported on evicting an on-demand subscribed library that was restored from backup, and the library was deleted after the backup was taken, thus resulting in its content being deleted from the associated storage backings. In this scenario, the metadata of the library is present on a restore, while its content has been deleted.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library specified by libraryId does not exist.
    pub fn evict(&self, library_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/subscribed-library/{libraryId}?action=evict")
                .path(&library_id)
                .empty(),
        )
    }

    /// Force deletes the specified subscribed library by skipping the usage check. 
    ///
    ///  Force deleting a subscribed library will remove the entry immediately and begin an asynchronous task to remove all cached content for the library. If the asynchronous task fails, file content may remain on the storage backing. This content will require manual removal. 
    ///
    /// This operation was added in __vSphere API 9.1.0.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.DeleteSubscribedLibrary`.
    ///
    /// `POST /api/content/subscribed-library/{libraryId}?action=force-delete`
    ///
    /// Operation ID: `Content.SubscribedLibrary_forceDelete`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the local library to delete.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidElementType***: If the library specified by libraryId is not a local library.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: If the library specified by libraryId does not exist.
    pub fn force_delete(&self, library_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/subscribed-library/{libraryId}?action=force-delete")
                .path(&library_id)
                .empty(),
        )
    }

    /// Returns a given subscribed library.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `System.Read`.
    ///
    /// `GET /api/content/subscribed-library/{libraryId}`
    ///
    /// Operation ID: `Content.SubscribedLibrary_get`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the subscribed library to return.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Returns:
    ///
    /// The *Content.LibraryModel* instance that corresponds to libraryId.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.InvalidElementType***: if the library associated with libraryId is not a subscribed library.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library associated with libraryId does not exist.
    pub fn get(&self, library_id: &str) -> C::Output<crate::api::content::LibraryModel> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/subscribed-library/{libraryId}")
                .path(&library_id)
                .json(),
        )
    }

    /// Returns the identifiers of all subscribed libraries in the Content Library.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/content/subscribed-library`
    ///
    /// Operation ID: `Content.SubscribedLibrary_list`
    ///
    /// ## Returns:
    ///
    /// The list of identifiers of all subscribed libraries in the Content Library.
    ///
    /// The response will contain identifiers for the resource type: `com.vmware.content.Library`.
    pub fn list(&self) -> C::Output<Vec<String>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/subscribed-library")
                .json(),
        )
    }

    /// Probes remote library subscription information, including URL, SSL certificate and password. The resulting *Content.SubscribedLibrary.ProbeResult* schema describes whether or not the subscription configuration is successful.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `ContentLibrary.ProbeSubscription`.
    ///
    /// `POST /api/content/subscribed-library?action=probe`
    ///
    /// Operation ID: `Content.SubscribedLibrary_probe`
    ///
    /// ## Parameters:
    ///
    /// ### subscription_info
    /// The Content.Library.SubscriptionInfo schema defines the subscription behavior for a subscribed library.
    ///
    ///
    /// ## Returns:
    ///
    /// The subscription info probe result.
    pub fn probe(
        &self,
        subscription_info: &crate::api::content::library::SubscriptionInfo,
    ) -> C::Output<crate::api::content::subscribed_library::ProbeResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/subscribed-library?action=probe")
                .field("subscription_info", &subscription_info)
                .json(),
        )
    }

    /// Forces the synchronization of the subscribed library. 
    ///
    ///  Synchronizing a subscribed library forcefully with this operation will perform the same synchronization behavior as would run periodically for the library. The *Content.Library.SubscriptionInfo.on_demand* setting is respected. Calling this operation on a library that is already in the process of synchronizing will have no effect.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.SyncLibrary`.
    ///
    /// `POST /api/content/subscribed-library/{libraryId}?action=sync`
    ///
    /// Operation ID: `Content.SubscribedLibrary_sync`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the subscribed library to synchronize.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.InvalidElementType***  if the library specified by libraryId is not a subscribed library.
    ///
    /// ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the content of the library specified by libraryId has been deleted from the storage backings (see *Content.LibraryModel.storage_backings*) associated with it. 
    ///
    ///  For instance, this {@term error) is reported on synchronizing a subscribed library that was restored from backup, and the library was deleted after the backup was taken, thus resulting in its content being deleted from the associated storage backings. In this scenario, the metadata of the library is present on a restore, while its content has been deleted.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***  if some parameter in the subscribed library subscription info is invalid.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library specified by libraryId does not exist.
    ///
    /// ***500 Vapi.Std.Errors.ResourceInaccessible***: if the published library cannot be contacted or found.
    pub fn sync(&self, library_id: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/subscribed-library/{libraryId}?action=sync")
                .path(&library_id)
                .empty(),
        )
    }

    /// Updates the properties of a subscribed library. 
    ///
    ///  This is an incremental update to the subscribed library. Properties that are missing or `null` in the update specification will be left unchanged.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.Library` referenced by the parameter libraryId requires `ContentLibrary.UpdateSubscribedLibrary`.
    ///
    /// `PATCH /api/content/subscribed-library/{libraryId}`
    ///
    /// Operation ID: `Content.SubscribedLibrary_update`
    ///
    /// ## Parameters:
    ///
    /// ### library_id
    /// Identifier of the subscribed library to update.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.Library`.
    ///
    /// ### body
    /// Specification of the new property values to set on the subscribed library.
    ///
    ///
    /// ## Errors:
    ///
    /// ***400 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.NotAllowedInCurrentState***  if the updateSpec updates the subscription URL (see *Content.Library.SubscriptionInfo.subscription_url*) and the content of the library specified by libraryId has been deleted from the storage backings (see *Content.LibraryModel.storage_backings*) associated with it.
    ///
    /// ***Vapi.Std.Errors.InvalidElementType***  if the library specified by libraryId is not a subscribed library.
    ///
    /// ***Vapi.Std.Errors.InvalidArgument***  if the updateSpec is not valid.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the library specified by libraryId does not exist.
    ///
    /// ***409 Vapi.Std.Errors.ConcurrentChange***: if the *Content.LibraryModel.version* of updateSpec is not equal to the current version of the library.
    ///
    /// ***500 Vapi.Std.Errors.Error***: ***Vapi.Std.Errors.ResourceInaccessible***  if the subscription info is being updated but the published library cannot be contacted or found.
    ///
    /// ***Vapi.Std.Errors.ResourceBusy***  if the *Content.LibraryModel.version* of updateSpec is missing or `null` and the library is being concurrently updated by another user.
    pub fn update(
        &self,
        library_id: &str,
        body: &crate::api::content::LibraryModel,
    ) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Patch, "/content/subscribed-library/{libraryId}")
                .path(&library_id)
                .body(&body)
                .empty(),
        )
    }
}

/// The Content.TrustedCertificates resource provides operations to create, modify, delete and read trusted certificates.
///
/// This resource was added in __vSphere API 7.0.3.0__.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct TrustedCertificates<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> TrustedCertificates<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Adds a certificate to content library trust store. 
    ///
    ///  This API has to be invoked separately for each certificate block - (BEGIN_CERTIFICATE ... END_CERTIFICATE)
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `ContentLibrary.AddCertToTrustStore`.
    ///
    /// `POST /api/content/trusted-certificates`
    ///
    /// Operation ID: `Content.TrustedCertificates_create`
    ///
    /// ## Parameters:
    ///
    /// ### body
    /// Specification for the certificate to be added to content library trust store.
    ///
    ///
    /// ## Returns:
    ///
    /// ID of the certificates added. The certificate ID will be unique for each certificate. If the certificate already exists, existing ID is returned.
    ///
    /// The response will be an identifier for the resource type: `com.vmware.content.TrustedCertificate`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn create(
        &self,
        body: &crate::api::content::trusted_certificates::CreateSpec,
    ) -> C::Output<String> {
        self.client.execute(
            crate::core::op(crate::core::Method::Post, "/content/trusted-certificates")
                .body(&body)
                .json(),
        )
    }

    /// Deletes the trusted certificate from content library's trust store for a given identifier.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.TrustedCertificate` referenced by the parameter certificate requires `ContentLibrary.DeleteCertFromTrustStore`.
    ///
    /// `DELETE /api/content/trusted-certificates/{certificate}`
    ///
    /// Operation ID: `Content.TrustedCertificates_delete`
    ///
    /// ## Parameters:
    ///
    /// ### certificate
    /// id of the trusted certificate.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.TrustedCertificate`.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if the trusted certificate specified by certificate could not be found.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn delete(&self, certificate: &str) -> C::Output<()> {
        self.client.execute(
            crate::core::op(crate::core::Method::Delete, "/content/trusted-certificates/{certificate}")
                .path(&certificate)
                .empty(),
        )
    }

    /// Retrieves a trusted certificate for a given certificate id.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  The resource `com.vmware.content.TrustedCertificate` referenced by the parameter certificate requires `System.Read`.
    ///
    /// `GET /api/content/trusted-certificates/{certificate}`
    ///
    /// Operation ID: `Content.TrustedCertificates_get`
    ///
    /// ## Parameters:
    ///
    /// ### certificate
    /// id of the trusted certificate.
    ///
    /// The parameter must be an identifier for the resource type: `com.vmware.content.TrustedCertificate`.
    ///
    ///
    /// ## Returns:
    ///
    /// *Content.TrustedCertificates.Info* instance that corresponds to the certificate.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***404 Vapi.Std.Errors.NotFound***: if a trusted certificate does not exist for given id.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn get(&self, certificate: &str) -> C::Output<crate::api::content::trusted_certificates::Info> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/trusted-certificates/{certificate}")
                .path(&certificate)
                .json(),
        )
    }

    /// Returns Content.TrustedCertificates.ListResult schema. All content library's trusted certificates.
    ///
    /// This operation was added in __vSphere API 7.0.3.0__.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `System.Read`.
    ///
    /// `GET /api/content/trusted-certificates`
    ///
    /// Operation ID: `Content.TrustedCertificates_list`
    ///
    /// ## Returns:
    ///
    /// Content.TrustedCertificates.ListResult containing trusted certificates.
    ///
    ///
    /// ## Errors:
    ///
    /// ***401 Vapi.Std.Errors.Unauthenticated***: if the user can not be authenticated.
    ///
    /// ***500 Vapi.Std.Errors.Error***: if the system reports an error while responding to the request.
    pub fn list(&self) -> C::Output<crate::api::content::trusted_certificates::ListResult> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/trusted-certificates")
                .json(),
        )
    }
}

/// The Content.Type resource exposes the *Content.Library.ItemModel* types that this Content Library Service supports. 
///
///  A library item has an optional type which can be specified with the *Content.Library.ItemModel.type* property. For items with a type that is supported by a plugin, the Content Library Service may understand the files which are part of the library item and can produce metadata for the item. 
///
///  In other cases, uploads may require a process in which one upload implies subsequent uploads. For example, an Open Virtualization Format (OVF) package is composed of an OVF descriptor file and the associated virtual disk files. Uploading an OVF descriptor can enable the Content Library Service to understand that the complete OVF package requires additional disk files, and it can set up the transfers for the disks automatically by adding the file entries for the disks when the OVF descriptor is uploaded. 
///
///  When a type is not supported by a plugin, or the type is not specified, the Content Library Service can handle a library item in a default way, without adding metadata to the item or guiding the upload process.
///
/// Methods return `C::Output<T>`: a future for the default [`Client`](crate::Client).
#[derive(Clone, Debug)]
pub struct Type<C = crate::core::Client> { client: C }

impl<C: crate::core::Execute> Type<C> {
    pub fn new(client: &C) -> Self { Self { client: client.clone() } }

    /// Returns a list of *Content.Type.Info* instances which describe the type support plugins in a Content Library.
    ///
    /// Returns an authorization error if you do not have all of the privileges described as follows: 
    ///    -  Operation execution requires `ContentLibrary.TypeIntrospection`.
    ///
    /// `GET /api/content/type`
    ///
    /// Operation ID: `Content.Type_list`
    ///
    /// ## Returns:
    ///
    /// The list of *Content.Type.Info* instances which describe the type support plugins in a Content Library.
    pub fn list(&self) -> C::Output<Vec<crate::api::content::type_::Info>> {
        self.client.execute(
            crate::core::op(crate::core::Method::Get, "/content/type")
                .json(),
        )
    }
}

